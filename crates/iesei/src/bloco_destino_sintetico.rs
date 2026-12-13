//! WIP privado para `crates/iesei/src/bloco_destino_sintetico.rs`.
//! #876: mutador da bancada (não é GREEN do cliente IES).
//! Depende do DDL fixture-cadastro-sintetico.sql; não instalado em produto.
use crate::{bloco_detalhe, blocos, instalacao::Instalacao};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const ORIGEM: &str = "https://sei.test/sei";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Destino {
    pub id: String,
    pub nome: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cadastro {
    pub descricao: String,
    pub grupo: String,
    pub destinos: Vec<Destino>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confirmacao {
    Acrescentado,
    CadastroIndisponivel,
    EstadoNaoGerado,
    FormularioObsoleto,
    DestinoInvalido,
}

fn origem_sintetica(banco: &Connection, instalacao: &Instalacao) -> rusqlite::Result<bool> {
    let fk: i64 = banco.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    Ok(fk == 1 && instalacao.url_base() == ORIGEM)
}

/// Leitura compartilhada por GET e POST. A view é só estrutural; os
/// leitores de produto existentes recusam a forma semântica inválida.
/// Chamar em uma transação para obter uma fotografia consistente.
///
/// # Errors
/// Propaga erros do SQLite na leitura, nas consultas e na conversão dos campos.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<Option<Cadastro>> {
    if !origem_sintetica(banco, instalacao)? || cenario.is_empty() {
        return Ok(None);
    }
    let tipo = blocos::Tipo::Assinatura;
    if blocos::ler(banco, instalacao, cenario, tipo)?.is_none()
        || bloco_detalhe::ler(banco, instalacao, cenario, tipo, numero)?.is_none()
    {
        return Ok(None);
    }
    let meta: Option<(String, String)> = banco
        .query_row(
            "SELECT descricao,grupo FROM sim_bloco_cadastro_completo_sintetico
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((descricao, grupo)) = meta else {
        return Ok(None);
    };
    let mut stmt = banco.prepare(
        "SELECT id,nome FROM sim_bloco_destino_sintetico
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 ORDER BY posicao",
    )?;
    let destinos = stmt
        .query_map(
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
            |r| {
                Ok(Destino {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(Cadastro {
        descricao,
        grupo,
        destinos,
    }))
}

fn normalizar_textarea(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

fn par_valido(d: &Destino) -> bool {
    [&d.id, &d.nome]
        .into_iter()
        .all(|s| !s.is_empty() && !s.contains(['¥', '±']))
}

/// O corpo já foi decodificado pela rota, com campos únicos, identidade
/// da action validada e candidato vindo do autocomplete sintético.
/// Não substituir lista inteira, nem alterar descrição/grupo/membros.
/// A recusa de prefixo obsoleto é distinta de erro SQLite.
///
/// # Errors
/// Propaga erros do SQLite ao iniciar a transação, ler, inserir ou confirmar
/// a alteração, inclusive se a próxima posição não puder ser representada.
pub fn confirmar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    enviado: &Cadastro,
    candidato: &Destino,
) -> rusqlite::Result<Confirmacao> {
    confirmar_interno(
        banco,
        instalacao,
        cenario,
        numero,
        enviado,
        Some(candidato),
        false,
    )
}

/// Atualiza descrição e/ou acrescenta destino no cadastro sintético.
///
/// # Errors
/// Propaga erros do SQLite ao iniciar a transação, ler, atualizar ou confirmar.
pub fn confirmar_alteracao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    enviado: &Cadastro,
    candidato: Option<&Destino>,
) -> rusqlite::Result<Confirmacao> {
    confirmar_interno(banco, instalacao, cenario, numero, enviado, candidato, true)
}

fn confirmar_interno(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    enviado: &Cadastro,
    candidato: Option<&Destino>,
    permitir_descricao: bool,
) -> rusqlite::Result<Confirmacao> {
    if !origem_sintetica(banco, instalacao)? {
        return Ok(Confirmacao::CadastroIndisponivel);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(atual) = ler(&tx, instalacao, cenario, numero)? else {
        return Ok(Confirmacao::CadastroIndisponivel);
    };
    // A leitura continua disponível nos outros estados; somente a escrita
    // exige a identidade lexical em Gerado, na mesma transação Immediate.
    let gerado: bool = tx.query_row(
        "SELECT count(*)=1 AND count(CASE WHEN estado='Gerado' THEN 1 END)=1
         FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![
            instalacao.url_base(),
            cenario,
            blocos::Tipo::Assinatura.nome(),
            numero
        ],
        |r| r.get(0),
    )?;
    if !gerado {
        return Ok(Confirmacao::EstadoNaoGerado);
    }
    let desc_enviada = normalizar_textarea(&enviado.descricao);
    let desc_atual = normalizar_textarea(&atual.descricao);
    let mudou_descricao = desc_enviada != desc_atual;
    if atual.grupo != enviado.grupo || (mudou_descricao && !permitir_descricao) {
        return Ok(Confirmacao::FormularioObsoleto);
    }
    if let Some(candidato) = candidato {
        let Some(resto) = enviado.destinos.strip_prefix(atual.destinos.as_slice()) else {
            return Ok(Confirmacao::FormularioObsoleto);
        };
        let [novo] = resto else {
            return Ok(Confirmacao::FormularioObsoleto);
        };
        if novo != candidato || !par_valido(novo) || atual.destinos.iter().any(|d| d.id == novo.id)
        {
            return Ok(Confirmacao::DestinoInvalido);
        }
        inserir(&tx, instalacao, cenario, numero, novo)?;
    } else if enviado.destinos != atual.destinos || !mudou_descricao {
        return Ok(Confirmacao::FormularioObsoleto);
    }
    if mudou_descricao {
        if desc_enviada.trim().is_empty() {
            return Ok(Confirmacao::FormularioObsoleto);
        }
        tx.execute(
            "UPDATE sim_bloco_linha SET descricao=?5
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
            params![
                instalacao.url_base(),
                cenario,
                blocos::Tipo::Assinatura.nome(),
                numero,
                desc_enviada
            ],
        )?;
    }
    tx.commit()?;
    Ok(Confirmacao::Acrescentado)
}

fn inserir(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    novo: &Destino,
) -> rusqlite::Result<()> {
    let tipo = blocos::Tipo::Assinatura.nome();
    let maior: Option<i64> = tx.query_row(
        "SELECT MAX(posicao) FROM sim_bloco_destino_sintetico
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![instalacao.url_base(), cenario, tipo, numero],
        |r| r.get(0),
    )?;
    let posicao = match maior {
        None => 0,
        Some(p) => p.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)?,
    };
    tx.execute(
        "INSERT INTO sim_bloco_destino_sintetico(origem,cenario,tipo,numero,posicao,id,nome)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            instalacao.url_base(),
            cenario,
            tipo,
            numero,
            posicao,
            novo.id,
            novo.nome
        ],
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "bloco_destino_sintetico_tests.rs"]
mod tests;
