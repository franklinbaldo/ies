//! Oferta observada para um documento com um agendamento, ou após cancelá-lo.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

pub struct Publicacao {
    pub numero: String,
    pub agendamento: Option<String>,
    pub tipo: String,
    pub veiculo: String,
    pub data: String,
    pub motivo: String,
    pub resumo: String,
}

/// Instala a observação sintética de um documento.
///
/// # Errors
/// Recusa IDs fora da forma decimal e propaga falhas SQLite.
pub fn registrar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
    item: &Publicacao,
) -> rusqlite::Result<()> {
    let decimal = |id: &str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    if ![processo, documento, &item.numero].into_iter().all(decimal)
        || !item.agendamento.as_deref().is_none_or(decimal)
        || !data_publicada(&item.data)
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    banco.execute(
        "INSERT INTO sim_publicacao_documento VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            instalacao.url_base(),
            cenario,
            processo,
            documento,
            item.numero,
            item.agendamento,
            item.tipo,
            item.veiculo,
            item.data,
            item.motivo,
            item.resumo
        ],
    )?;
    Ok(())
}

fn data_publicada(data: &str) -> bool {
    let data = data.as_bytes();
    data.len() == 10
        && data[2] == b'/'
        && data[5] == b'/'
        && data
            .iter()
            .enumerate()
            .all(|(i, b)| i == 2 || i == 5 || b.is_ascii_digit())
}

/// Lê a identidade e o único agendamento publicado, quando observado.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> rusqlite::Result<Option<Publicacao>> {
    banco.query_row(
        "SELECT numero, agendamento, tipo, veiculo, data, motivo, resumo FROM sim_publicacao_documento WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4",
        params![instalacao.url_base(), cenario, processo, documento],
        |linha| Ok(Publicacao {
            numero: linha.get(0)?, agendamento: linha.get(1)?, tipo: linha.get(2)?,
            veiculo: linha.get(3)?, data: linha.get(4)?, motivo: linha.get(5)?, resumo: linha.get(6)?,
        }),
    ).optional()
}

/// Remove uma vez o ID lexical oferecido para o mesmo documento.
///
/// # Errors
/// Propaga falhas SQLite. Ausência ou divergência retorna falso.
pub fn cancelar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
    agendamento: &str,
) -> rusqlite::Result<bool> {
    let linhas = banco.execute(
        "UPDATE sim_publicacao_documento SET agendamento=NULL WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND agendamento=?5",
        params![instalacao.url_base(), cenario, processo, documento, agendamento],
    )?;
    Ok(linhas == 1)
}
