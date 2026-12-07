//! Vínculos explícitos da bancada multiunidade; nunca deduzidos de nomes.
use super::{Tipo, ler, paginas_observadas, retirar_recebido, substituir_pagina};
use crate::{bloco_detalhe, instalacao::Instalacao};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const TIPO: Tipo = Tipo::Assinatura;
const ORIGEM: &str = "https://sei.test/sei";

fn receptores(
    tx: &Transaction<'_>,
    gerador: &str,
    numero: &str,
) -> rusqlite::Result<Vec<(String, bool)>> {
    let mut stmt = tx.prepare(
        "SELECT receptor,retornado FROM sim_bloco_vinculo_sintetico
         WHERE (origem,gerador,tipo,numero)=(?1,?2,'assinatura',?3)
         ORDER BY destino",
    )?;
    stmt.query_map(params![ORIGEM, gerador, numero], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?
    .collect()
}

fn cobertura(
    tx: &Transaction<'_>,
    gerador: &str,
    numero: &str,
    quantidade: usize,
) -> rusqlite::Result<bool> {
    let destinos: i64 = tx.query_row(
        "SELECT count(*) FROM sim_bloco_destino_sintetico
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
        params![ORIGEM, gerador, numero],
        |r| r.get(0),
    )?;
    Ok(usize::try_from(destinos).ok() == Some(quantidade))
}

fn integral(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<Option<super::Pagina>> {
    let Some(pagina) = ler(tx, instalacao, cenario, TIPO)? else {
        return Ok(None);
    };
    Ok((paginas_observadas(tx, instalacao, cenario, TIPO)? == [1]
        && pagina.total == pagina.linhas.len())
    .then_some(pagina))
}

// IDs persistidos continuam lexicais. A seleção CLI, porém, é numérica.
// Não usar CAST SQLite: INTEGER é i64 e satura acima de seu máximo.
fn numero_cli(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn colisao_receptora(
    tx: &Transaction<'_>,
    receptor: &str,
    numero: &str,
    pagina: &super::Pagina,
) -> rusqlite::Result<bool> {
    let Some(alvo) = numero_cli(numero) else {
        return Ok(true);
    };
    let invalido_ou_colide = |n: &str| numero_cli(n).is_none_or(|v| v == alvo);
    if pagina.linhas.iter().any(|l| invalido_ou_colide(&l.numero)) {
        return Ok(true);
    }
    let mut stmt = tx.prepare(
        "SELECT numero FROM sim_bloco_detalhe
         WHERE (origem,cenario,tipo)=(?1,?2,'assinatura')",
    )?;
    let numeros = stmt.query_map(params![ORIGEM, receptor], |r| r.get::<_, String>(0))?;
    for n in numeros {
        if invalido_ou_colide(&n?) {
            return Ok(true);
        }
    }
    Ok(false)
}

// Sem configuração explícita, conserva a bancada monounidade histórica.
// Vínculos já materializados continuam autoritativos para aquele bloco.
pub(crate) fn rotas_completas(
    banco: &Connection,
    gerador: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let (vinculos, rotas, destinos, cobertos, receptores): (i64, i64, i64, i64, i64) = banco
        .query_row(
            "SELECT
              (SELECT count(*) FROM sim_bloco_vinculo_sintetico
               WHERE (origem,gerador,tipo,numero)=(?1,?2,'assinatura',?3)),
              (SELECT count(*) FROM sim_bloco_rota_sintetica
               WHERE (origem,gerador)=(?1,?2)),
              count(d.id), count(COALESCE(v.receptor,r.receptor)),
              count(DISTINCT COALESCE(v.receptor,r.receptor))
             FROM sim_bloco_destino_sintetico d
             LEFT JOIN sim_bloco_vinculo_sintetico v
               ON (v.origem,v.gerador,v.tipo,v.numero,v.destino)=(d.origem,d.cenario,d.tipo,d.numero,d.id)
             LEFT JOIN sim_bloco_rota_sintetica r
               ON (r.origem,r.gerador,r.destino)=(d.origem,d.cenario,d.id)
             WHERE (d.origem,d.cenario,d.tipo,d.numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, gerador, numero],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
    Ok((vinculos == 0 && rotas == 0) || (destinos == cobertos && cobertos == receptores))
}

fn materializar_rotas(tx: &Transaction<'_>, gerador: &str, numero: &str) -> rusqlite::Result<bool> {
    if !rotas_completas(tx, gerador, numero)? {
        return Ok(false);
    }
    tx.execute(
        "INSERT INTO sim_bloco_vinculo_sintetico(origem,gerador,receptor,tipo,numero,destino)
         SELECT d.origem,d.cenario,r.receptor,d.tipo,d.numero,d.id
         FROM sim_bloco_destino_sintetico d
         JOIN sim_bloco_rota_sintetica r
           ON (r.origem,r.gerador,r.destino)=(d.origem,d.cenario,d.id)
         WHERE (d.origem,d.cenario,d.tipo,d.numero)=(?1,?2,'assinatura',?3)
           AND NOT EXISTS(SELECT 1 FROM sim_bloco_vinculo_sintetico v
             WHERE (v.origem,v.gerador,v.tipo,v.numero,v.destino)=(d.origem,d.cenario,d.tipo,d.numero,d.id))",
        params![ORIGEM, gerador, numero],
    )?;
    Ok(true)
}

// Sem vínculo configurado, mantém a antiga bancada de uma unidade.
// Com qualquer vínculo, exige cobertura de todos os destinos e uma
// lista integral de cada receptor. O chamador reverte false/erro.
pub(crate) fn projetar_destinos(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    gerador: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    if !materializar_rotas(tx, gerador, numero)? {
        return Ok(false);
    }
    let alvos = receptores(tx, gerador, numero)?;
    if alvos.is_empty() {
        return Ok(true);
    }
    if !cobertura(tx, gerador, numero, alvos.len())? {
        return Ok(false);
    }
    let Some(origem) = integral(tx, instalacao, gerador)? else {
        return Ok(false);
    };
    let Some(linha) = origem
        .linhas
        .into_iter()
        .find(|l| l.numero == numero && l.estado == "Disponibilizado")
    else {
        return Ok(false);
    };
    let Some(detalhe) = bloco_detalhe::ler(tx, instalacao, gerador, TIPO, numero)? else {
        return Ok(false);
    };
    if detalhe.total != detalhe.itens.len() {
        return Ok(false);
    }
    for (receptor, retornado) in alvos {
        let Some(mut pagina) = integral(tx, instalacao, &receptor)? else {
            return Ok(false);
        };
        if retornado || colisao_receptora(tx, &receptor, numero, &pagina)? {
            return Ok(false);
        }
        let mut recebida = linha.clone();
        "Recebido".clone_into(&mut recebida.estado);
        pagina.linhas.push(recebida);
        pagina.total = pagina.linhas.len();
        pagina.faixa = Some((1, pagina.total));
        substituir_pagina(tx, instalacao, &receptor, 1, &pagina)?;
        tx.execute(
            "INSERT INTO sim_bloco_detalhe(origem,cenario,tipo,numero,total,inicio,fim)
             SELECT origem,?4,tipo,numero,total,inicio,fim FROM sim_bloco_detalhe
             WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, gerador, numero, receptor],
        )?;
        tx.execute(
            "INSERT INTO sim_bloco_item(origem,cenario,tipo,numero,posicao,processo,documento,tipo_documento,anotacoes)
             SELECT origem,?4,tipo,numero,posicao,processo,documento,tipo_documento,anotacoes FROM sim_bloco_item
             WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, gerador, numero, receptor],
        )?;
        if bloco_detalhe::ler(tx, instalacao, &receptor, TIPO, numero)?.as_ref() != Some(&detalhe) {
            return Ok(false);
        }
    }
    Ok(true)
}

// A consulta de oferta não escreve. Confere também todas as receptoras.
pub(crate) fn cancelamento_oferecido(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    gerador: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let alvos = receptores(tx, gerador, numero)?;
    if alvos.is_empty() {
        return Ok(true);
    }
    if !cobertura(tx, gerador, numero, alvos.len())?
        || alvos.iter().any(|(_, retornado)| *retornado)
    {
        return Ok(false);
    }
    let Some(origem) = integral(tx, instalacao, gerador)? else {
        return Ok(false);
    };
    let Some(mut recebida) = origem
        .linhas
        .into_iter()
        .find(|l| l.numero == numero && l.estado == "Disponibilizado")
    else {
        return Ok(false);
    };
    "Recebido".clone_into(&mut recebida.estado);
    let Some(detalhe) = bloco_detalhe::ler(tx, instalacao, gerador, TIPO, numero)? else {
        return Ok(false);
    };
    if detalhe.total != detalhe.itens.len() {
        return Ok(false);
    }
    for (receptor, _) in alvos {
        let Some(pagina) = integral(tx, instalacao, &receptor)? else {
            return Ok(false);
        };
        if !pagina
            .linhas
            .iter()
            .filter(|l| l.numero == numero)
            .eq(std::iter::once(&recebida))
            || bloco_detalhe::ler(tx, instalacao, &receptor, TIPO, numero)?.as_ref()
                != Some(&detalhe)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

// Cancelamento sintético anterior a qualquer devolução individual.
// Conserva os vínculos configurados para permitir nova disponibilização.
pub(crate) fn recolher_destinos(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    gerador: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let alvos = receptores(tx, gerador, numero)?;
    if alvos.is_empty() {
        return Ok(true);
    }
    if !cobertura(tx, gerador, numero, alvos.len())?
        || alvos.iter().any(|(_, retornado)| *retornado)
    {
        return Ok(false);
    }
    let Some(detalhe) = bloco_detalhe::ler(tx, instalacao, gerador, TIPO, numero)? else {
        return Ok(false);
    };
    if detalhe.total != detalhe.itens.len() {
        return Ok(false);
    }
    for (receptor, _) in alvos {
        if bloco_detalhe::ler(tx, instalacao, &receptor, TIPO, numero)?.as_ref() != Some(&detalhe)
            || !retirar_recebido(tx, instalacao, &receptor, numero)?
        {
            return Ok(false);
        }
        tx.execute(
            "DELETE FROM sim_bloco_item
             WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, receptor, numero],
        )?;
        let removidos = tx.execute(
            "DELETE FROM sim_bloco_detalhe
             WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            params![ORIGEM, receptor, numero],
        )?;
        if removidos != 1 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Oferta de confirmação na bancada; não modifica a lista nem o vínculo.
/// # Errors
/// Propaga falhas de leitura SQLite.
pub fn devolucao_oferecida(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    receptor: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    if instalacao.url_base() != ORIGEM {
        return Ok(false);
    }
    let Some(pagina) = integral(tx, instalacao, receptor)? else {
        return Ok(false);
    };
    if !pagina
        .linhas
        .iter()
        .any(|l| l.numero == numero && l.estado == "Recebido")
    {
        return Ok(false);
    }
    tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_vinculo_sintetico
         WHERE (origem,receptor,tipo,numero,retornado)=(?1,?2,'assinatura',?3,0))",
        params![ORIGEM, receptor, numero],
        |r| r.get(0),
    )
}

/// Devolve exatamente o vínculo receptor; o último retorno altera a geradora.
/// Os destinos cadastrados e os detalhes da geradora permanecem intactos.
/// # Errors
/// Propaga falhas SQLite; false significa recusa e rollback integral.
pub fn devolver_vinculado(
    banco: &Connection,
    instalacao: &Instalacao,
    receptor: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let fk: i64 = banco.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    if fk != 1 || instalacao.url_base() != ORIGEM {
        return Ok(false);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let gerador: Option<String> = tx
        .query_row(
            "SELECT gerador FROM sim_bloco_vinculo_sintetico
             WHERE (origem,receptor,tipo,numero,retornado)=(?1,?2,'assinatura',?3,0)",
            params![ORIGEM, receptor, numero],
            |r| r.get(0),
        )
        .optional()?;
    let Some(gerador) = gerador else {
        return Ok(false);
    };
    let alvos = receptores(&tx, &gerador, numero)?;
    let Some(pagina) = integral(&tx, instalacao, &gerador)? else {
        return Ok(false);
    };
    if !cobertura(&tx, &gerador, numero, alvos.len())?
        || !pagina
            .linhas
            .iter()
            .any(|l| l.numero == numero && l.estado == "Disponibilizado")
    {
        return Ok(false);
    }
    let Some(detalhe) = bloco_detalhe::ler(&tx, instalacao, receptor, TIPO, numero)? else {
        return Ok(false);
    };
    if detalhe.total != detalhe.itens.len() || !retirar_recebido(&tx, instalacao, receptor, numero)?
    {
        return Ok(false);
    }
    tx.execute(
        "DELETE FROM sim_bloco_item
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
        params![ORIGEM, receptor, numero],
    )?;
    let retirados = tx.execute(
        "DELETE FROM sim_bloco_detalhe
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
        params![ORIGEM, receptor, numero],
    )?;
    let marcados = tx.execute(
        "UPDATE sim_bloco_vinculo_sintetico SET retornado=1
         WHERE (origem,gerador,receptor,tipo,numero,retornado)=(?1,?2,?3,'assinatura',?4,0)",
        params![ORIGEM, gerador, receptor, numero],
    )?;
    if retirados != 1 || marcados != 1 {
        return Ok(false);
    }
    if alvos
        .iter()
        .all(|(r, retornado)| *retornado || r == receptor)
    {
        let afetados = tx.execute(
            "UPDATE sim_bloco_linha SET estado='Retornado'
             WHERE (origem,cenario,tipo,pagina,numero,estado)=(?1,?2,'assinatura',1,?3,'Disponibilizado')",
            params![ORIGEM, gerador, numero],
        )?;
        if afetados != 1 {
            return Ok(false);
        }
    }
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests;
