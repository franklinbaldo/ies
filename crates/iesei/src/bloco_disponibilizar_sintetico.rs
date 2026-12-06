use crate::{
    banco_cassettes, bloco_destino_sintetico, bloco_detalhe, blocos, instalacao::Instalacao,
};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const ORIGEM: &str = "https://sei.test/sei";
const TIPO: blocos::Tipo = blocos::Tipo::Assinatura;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroDisponibilizar {
    Sqlite(#[from] rusqlite::Error),
    Controle(#[from] banco_cassettes::ErroBancoCassettes),
}

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    controle: banco_cassettes::ControleResumido,
    geradora: String,
    lista: blocos::Pagina,
    cadastro: bloco_destino_sintetico::Cadastro,
    detalhe: bloco_detalhe::Detalhe,
}

fn foto(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> Result<Option<Foto>, ErroDisponibilizar> {
    let fk: i64 = banco.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    if fk != 1 || instalacao.url_base() != ORIGEM || cenario.is_empty() {
        return Ok(None);
    }
    let Some(controle) = banco_cassettes::ler(banco, instalacao, cenario)? else {
        return Ok(None);
    };
    let geradora: Option<String> = banco
        .query_row(
            "SELECT unidade FROM sim_bloco_geradora_sintetica
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, cenario, numero],
            |r| r.get(0),
        )
        .optional()?;
    let Some(geradora) = geradora else {
        return Ok(None);
    };
    if geradora != controle.unidade.as_str() || geradora.contains('\0') {
        return Ok(None);
    }
    let Some(lista) = blocos::ler(banco, instalacao, cenario, TIPO)? else {
        return Ok(None);
    };
    let Some(cadastro) = bloco_destino_sintetico::ler(banco, instalacao, cenario, numero)? else {
        return Ok(None);
    };
    let Some(detalhe) = bloco_detalhe::ler(banco, instalacao, cenario, TIPO, numero)? else {
        return Ok(None);
    };
    if cadastro.destinos.is_empty() || detalhe.total == 0 || detalhe.itens.len() != detalhe.total {
        return Ok(None);
    }
    Ok(Some(Foto {
        controle,
        geradora,
        lista,
        cadastro,
        detalhe,
    }))
}

fn elegivel(banco: &Connection, cenario: &str, numero: &str) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_disponivel_sintetico
          WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3))",
        params![ORIGEM, cenario, numero],
        |r| r.get(0),
    )
}

/// Projeção compartilhada de autoridade, na transação de leitura do GET.
/// # Errors
/// Propaga falha SQL ou de leitura semântica do Controle.
pub fn geradora_disponivel(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> Result<Option<String>, ErroDisponibilizar> {
    let Some(foto) = foto(banco, instalacao, cenario, numero)? else {
        return Ok(None);
    };
    Ok(elegivel(banco, cenario, numero)?.then_some(foto.geradora))
}

fn total(banco: &Connection) -> rusqlite::Result<i64> {
    banco.query_row("SELECT total_changes()", [], |r| r.get(0))
}

/// Transição sintética única, com testemunha e foto pós-escrita.
/// false significa recusa; sem commit há rollback por RAII.
/// # Errors
/// Propaga erros SQL, leitura do Controle e falhas de commit.
pub fn confirmar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> Result<bool, ErroDisponibilizar> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(mut esperada) = foto(&tx, instalacao, cenario, numero)? else {
        return Ok(false);
    };
    if !elegivel(&tx, cenario, numero)? {
        return Ok(false);
    }
    let Some(linha) = esperada
        .lista
        .linhas
        .iter_mut()
        .find(|l| l.numero == numero)
    else {
        return Ok(false);
    };
    if linha.estado != "Gerado" {
        return Ok(false);
    }
    "Disponibilizado".clone_into(&mut linha.estado);
    let antes = total(&tx)?;
    let afetadas = tx.execute(
        "UPDATE sim_bloco_linha AS l SET estado='Disponibilizado'
         WHERE (l.origem,l.cenario,l.tipo,l.pagina,l.numero)=(?1,?2,'assinatura',1,?3)
         AND l.estado='Gerado'
         AND EXISTS(SELECT 1 FROM sim_bloco_disponivel_sintetico v
           WHERE (v.origem,v.cenario,v.tipo,v.numero)=(l.origem,l.cenario,l.tipo,l.numero))",
        params![ORIGEM, cenario, numero],
    )?;
    if afetadas != 1 || total(&tx)?.checked_sub(antes) != Some(1) {
        return Ok(false);
    }
    if foto(&tx, instalacao, cenario, numero)?.as_ref() != Some(&esperada) {
        return Ok(false);
    }
    if !blocos::projetar_destinos(&tx, instalacao, cenario, numero)? {
        return Ok(false);
    }
    tx.commit()?;
    Ok(true)
}
