//! Resultados publicados por período e modo, sem cálculo a partir da caixa.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

#[derive(Clone, Copy)]
pub struct Periodo<'a> {
    pub de: &'a str,
    pub ate: &'a str,
    pub concluidos: bool,
}

impl Periodo<'_> {
    #[must_use]
    pub fn valido(self) -> bool {
        data(self.de)
            .zip(data(self.ate))
            .is_some_and(|(de, ate)| de <= ate)
    }
}

fn data(valor: &str) -> Option<(u16, u8, u8)> {
    let [dia, mes, ano] = valor.split('/').collect::<Vec<_>>().try_into().ok()?;
    if !valor.bytes().all(|b| b.is_ascii_digit() || b == b'/')
        || [dia.len(), mes.len(), ano.len()] != [2, 2, 4]
    {
        return None;
    }
    let (ano, mes, dia): (u16, u8, u8) = (ano.parse().ok()?, mes.parse().ok()?, dia.parse().ok()?);
    let dias = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if ano.is_multiple_of(4) && (!ano.is_multiple_of(100) || ano.is_multiple_of(400)) => 29,
        2 => 28,
        _ => return None,
    };
    (ano > 0 && (1..=dias).contains(&dia)).then_some((ano, mes, dia))
}

pub struct Item {
    pub tipo: String,
    pub quantidade: u32,
    pub tempo_medio: String,
}

/// Registra o resultado completo na ordem publicada.
///
/// # Errors
/// Propaga falhas SQLite e recusa critérios ou linhas inválidos.
pub fn registrar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    periodo: Periodo<'_>,
    itens: &[Item],
) -> rusqlite::Result<()> {
    if !periodo.valido()
        || itens
            .iter()
            .any(|item| item.tipo.trim().is_empty() || item.tempo_medio.trim().is_empty())
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = banco.transaction()?;
    let origem = instalacao.url_base();
    let chave = params![
        origem,
        cenario,
        unidade,
        periodo.de,
        periodo.ate,
        periodo.concluidos
    ];
    tx.execute(
        "INSERT OR IGNORE INTO sim_desempenho_observado VALUES (?1,?2,?3,?4,?5,?6)",
        chave,
    )?;
    tx.execute(
        "DELETE FROM sim_desempenho_tipo WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6",
        chave,
    )?;
    for (posicao, item) in itens.iter().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_desempenho_tipo VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                origem,
                cenario,
                unidade,
                periodo.de,
                periodo.ate,
                periodo.concluidos,
                posicao,
                item.tipo,
                item.quantidade,
                item.tempo_medio
            ],
        )?;
    }
    tx.commit()
}

/// Identifica onde o menu pode ser servido.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn disponivel(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_desempenho_observado WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![instalacao.url_base(), cenario, unidade],
        |linha| linha.get(0),
    )
}

/// Distingue um resultado conhecido vazio da ausência de observação.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    periodo: Periodo<'_>,
) -> rusqlite::Result<Option<Vec<Item>>> {
    let chave = params![
        instalacao.url_base(),
        cenario,
        unidade,
        periodo.de,
        periodo.ate,
        periodo.concluidos
    ];
    let conhecido: bool = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_desempenho_observado WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6)",
        chave,
        |linha| linha.get(0),
    )?;
    if !conhecido {
        return Ok(None);
    }
    let mut consulta = banco.prepare(
        "SELECT tipo, quantidade, tempo_medio FROM sim_desempenho_tipo WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6 ORDER BY posicao",
    )?;
    let itens = consulta.query_map(chave, |linha| {
        Ok(Item {
            tipo: linha.get(0)?,
            quantidade: linha.get(1)?,
            tempo_medio: linha.get(2)?,
        })
    })?;
    itens.collect::<rusqlite::Result<Vec<_>>>().map(Some)
}
