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
        "SELECT EXISTS(
            SELECT 1 FROM sim_desempenho_observado WHERE origem=?1 AND cenario=?2 AND unidade=?3
            UNION ALL
            SELECT 1 FROM sim_desempenho_consulta WHERE origem=?1 AND cenario=?2 AND unidade=?3
        )",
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

pub struct Orgao {
    pub valor: String,
    pub sigla: String,
}

pub struct TipoCatalogo {
    pub id_tipo: String,
    pub descricao: String,
}

pub struct ItemComDetalhe {
    pub tipo: String,
    pub quantidade: u32,
    pub tempo_medio: String,
    pub id_estatisticas: Option<String>,
    pub id_tipo_procedimento: Option<String>,
}

pub struct LinhaDetalhe {
    pub processo: String,
    pub id_procedimento: String,
    pub abertura: String,
    pub conclusao: String,
    pub tempo: String,
}

/// Registra opções de órgão para `selOrgao` na consulta de desempenho.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn registrar_orgaos(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    orgaos: &[Orgao],
) -> rusqlite::Result<()> {
    let tx = banco.transaction()?;
    let origem = instalacao.url_base();
    tx.execute(
        "DELETE FROM sim_desempenho_orgao WHERE origem=?1 AND cenario=?2 AND unidade=?3",
        params![origem, cenario, unidade],
    )?;
    for (idx, orgao) in orgaos.iter().enumerate() {
        let pos = i64::try_from(idx).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_desempenho_orgao (origem, cenario, unidade, valor, sigla, posicao) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![origem, cenario, unidade, orgao.valor, orgao.sigla, pos],
        )?;
    }
    tx.commit()
}

/// Lê os órgãos registrados para a unidade.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler_orgaos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Vec<Orgao>> {
    let mut stmt = banco.prepare(
        "SELECT valor, sigla FROM sim_desempenho_orgao WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY posicao",
    )?;
    let linhas = stmt.query_map(params![instalacao.url_base(), cenario, unidade], |linha| {
        Ok(Orgao {
            valor: linha.get(0)?,
            sigla: linha.get(1)?,
        })
    })?;
    linhas.collect()
}

/// Registra catálogo de tipos de processo para o autocompletar de desempenho.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn registrar_tipos_catalogo(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipos: &[TipoCatalogo],
) -> rusqlite::Result<()> {
    let tx = banco.transaction()?;
    let origem = instalacao.url_base();
    tx.execute(
        "DELETE FROM sim_desempenho_tipo_catalogo WHERE origem=?1 AND cenario=?2",
        params![origem, cenario],
    )?;
    for tipo in tipos {
        tx.execute(
            "INSERT INTO sim_desempenho_tipo_catalogo (origem, cenario, id_tipo, descricao) VALUES (?1, ?2, ?3, ?4)",
            params![origem, cenario, tipo.id_tipo, tipo.descricao],
        )?;
    }
    tx.commit()
}

/// Busca tipos no catálogo de autocompletar de desempenho.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn buscar_tipos_catalogo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    termo: &str,
) -> rusqlite::Result<Vec<TipoCatalogo>> {
    let mut stmt = banco.prepare(
        "SELECT id_tipo, descricao FROM sim_desempenho_tipo_catalogo WHERE origem=?1 AND cenario=?2 ORDER BY id_tipo",
    )?;
    let padrao = termo.trim().to_lowercase();
    let linhas = stmt.query_map(params![instalacao.url_base(), cenario], |linha| {
        Ok(TipoCatalogo {
            id_tipo: linha.get(0)?,
            descricao: linha.get(1)?,
        })
    })?;
    let mut saida = Vec::new();
    for item in linhas {
        let item = item?;
        if padrao.is_empty()
            || item.id_tipo.eq_ignore_ascii_case(&padrao)
            || item.descricao.to_lowercase().contains(&padrao)
        {
            saida.push(item);
        }
    }
    Ok(saida)
}

/// Registra consulta de desempenho com filtros (`selOrgao` e `hdnTiposProcedimento`) e referências de detalhe.
///
/// # Errors
/// Propaga falhas SQLite e critérios inválidos.
#[expect(
    clippy::too_many_arguments,
    reason = "Chave da consulta de desempenho inclui filtros de órgão e tipos"
)]
pub fn registrar_filtrado(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    periodo: Periodo<'_>,
    orgao: &str,
    tipos_hdn: &str,
    itens: &[ItemComDetalhe],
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
    tx.execute(
        "INSERT OR REPLACE INTO sim_desempenho_consulta (origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            origem,
            cenario,
            unidade,
            periodo.de,
            periodo.ate,
            periodo.concluidos,
            orgao,
            tipos_hdn,
        ],
    )?;
    tx.execute(
        "DELETE FROM sim_desempenho_consulta_item WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6 AND orgao=?7 AND tipos_hdn=?8",
        params![
            origem,
            cenario,
            unidade,
            periodo.de,
            periodo.ate,
            periodo.concluidos,
            orgao,
            tipos_hdn,
        ],
    )?;
    for (idx, item) in itens.iter().enumerate() {
        let pos = i64::try_from(idx).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_desempenho_consulta_item (origem, cenario, unidade, de, ate, concluidos, orgao, tipos_hdn, posicao, tipo, quantidade, tempo_medio, id_estatisticas, id_tipo_procedimento)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                origem,
                cenario,
                unidade,
                periodo.de,
                periodo.ate,
                periodo.concluidos,
                orgao,
                tipos_hdn,
                pos,
                item.tipo,
                item.quantidade,
                item.tempo_medio,
                item.id_estatisticas,
                item.id_tipo_procedimento,
            ],
        )?;
    }
    tx.commit()
}

/// Lê consulta de desempenho filtrada por órgão e tipos.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler_filtrado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    periodo: Periodo<'_>,
    orgao: &str,
    tipos_hdn: &str,
) -> rusqlite::Result<Option<Vec<ItemComDetalhe>>> {
    let chave = params![
        instalacao.url_base(),
        cenario,
        unidade,
        periodo.de,
        periodo.ate,
        periodo.concluidos,
        orgao,
        tipos_hdn,
    ];
    let conhecido: bool = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_desempenho_consulta WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6 AND orgao=?7 AND tipos_hdn=?8)",
        chave,
        |linha| linha.get(0),
    )?;
    if !conhecido {
        return Ok(None);
    }
    let mut stmt = banco.prepare(
        "SELECT tipo, quantidade, tempo_medio, id_estatisticas, id_tipo_procedimento
         FROM sim_desempenho_consulta_item
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5 AND concluidos=?6 AND orgao=?7 AND tipos_hdn=?8
         ORDER BY posicao",
    )?;
    let itens = stmt.query_map(chave, |linha| {
        Ok(ItemComDetalhe {
            tipo: linha.get(0)?,
            quantidade: linha.get(1)?,
            tempo_medio: linha.get(2)?,
            id_estatisticas: linha.get(3)?,
            id_tipo_procedimento: linha.get(4)?,
        })
    })?;
    itens.collect::<rusqlite::Result<Vec<_>>>().map(Some)
}

/// Registra as linhas do modal `estatisticas_detalhar_desempenho`.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn registrar_detalhes(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_estatisticas: &str,
    id_tipo_procedimento: &str,
    linhas: &[LinhaDetalhe],
) -> rusqlite::Result<()> {
    let tx = banco.transaction()?;
    let origem = instalacao.url_base();
    tx.execute(
        "DELETE FROM sim_desempenho_detalhe WHERE origem=?1 AND cenario=?2 AND id_estatisticas=?3 AND id_tipo_procedimento=?4",
        params![origem, cenario, id_estatisticas, id_tipo_procedimento],
    )?;
    for (idx, linha) in linhas.iter().enumerate() {
        let pos = i64::try_from(idx).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_desempenho_detalhe (origem, cenario, id_estatisticas, id_tipo_procedimento, posicao, processo, id_procedimento, abertura, conclusao, tempo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                origem,
                cenario,
                id_estatisticas,
                id_tipo_procedimento,
                pos,
                linha.processo,
                linha.id_procedimento,
                linha.abertura,
                linha.conclusao,
                linha.tempo,
            ],
        )?;
    }
    tx.commit()
}

/// Lê linhas de detalhamento de uma combinação `id_estatisticas` / `id_tipo_procedimento`.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler_detalhes(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_estatisticas: &str,
    id_tipo_procedimento: &str,
) -> rusqlite::Result<Option<Vec<LinhaDetalhe>>> {
    let chave = params![
        instalacao.url_base(),
        cenario,
        id_estatisticas,
        id_tipo_procedimento
    ];
    let mut stmt = banco.prepare(
        "SELECT processo, id_procedimento, abertura, conclusao, tempo
         FROM sim_desempenho_detalhe
         WHERE origem=?1 AND cenario=?2 AND id_estatisticas=?3 AND id_tipo_procedimento=?4
         ORDER BY posicao",
    )?;
    let linhas = stmt.query_map(chave, |linha| {
        Ok(LinhaDetalhe {
            processo: linha.get(0)?,
            id_procedimento: linha.get(1)?,
            abertura: linha.get(2)?,
            conclusao: linha.get(3)?,
            tempo: linha.get(4)?,
        })
    })?;
    let vec: Vec<_> = linhas.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((!vec.is_empty()).then_some(vec))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(tipo: &str, quantidade: u32) -> Item {
        Item {
            tipo: tipo.into(),
            quantidade,
            tempo_medio: "1h".into(),
        }
    }

    #[test]
    fn substituir_observacao_preserva_vizinhos_e_ordem() {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://a.test/sei").unwrap();
        let outra = Instalacao::interpretar("https://b.test/sei").unwrap();
        let periodo = Periodo {
            de: "01/02/2024",
            ate: "29/02/2024",
            concluidos: false,
        };
        let vizinhos = [
            (&outra, "a", "007", periodo),
            (&origem, "b", "007", periodo),
            (&origem, "a", "7", periodo),
            (
                &origem,
                "a",
                "007",
                Periodo {
                    de: "02/02/2024",
                    ..periodo
                },
            ),
            (
                &origem,
                "a",
                "007",
                Periodo {
                    ate: "28/02/2024",
                    ..periodo
                },
            ),
            (
                &origem,
                "a",
                "007",
                Periodo {
                    concluidos: true,
                    ..periodo
                },
            ),
        ];
        assert!(ler(&banco, &origem, "a", "007", periodo).unwrap().is_none());
        registrar(
            &mut banco,
            &origem,
            "a",
            "007",
            periodo,
            &[item("Z", 10), item("A", 0)],
        )
        .unwrap();
        let linhas = ler(&banco, &origem, "a", "007", periodo).unwrap().unwrap();
        assert_eq!(linhas.len(), 2);
        assert_eq!((&*linhas[0].tipo, linhas[0].quantidade), ("Z", 10));
        assert_eq!((&*linhas[1].tipo, linhas[1].quantidade), ("A", 0));
        for (instalacao, cenario, unidade, criterio) in vizinhos {
            assert!(
                ler(&banco, instalacao, cenario, unidade, criterio)
                    .unwrap()
                    .is_none()
            );
            registrar(
                &mut banco,
                instalacao,
                cenario,
                unidade,
                criterio,
                &[item("Vizinho", 3)],
            )
            .unwrap();
        }

        registrar(&mut banco, &origem, "a", "007", periodo, &[]).unwrap();
        assert!(
            ler(&banco, &origem, "a", "007", periodo)
                .unwrap()
                .unwrap()
                .is_empty()
        );
        for (instalacao, cenario, unidade, criterio) in vizinhos {
            let linhas = ler(&banco, instalacao, cenario, unidade, criterio)
                .unwrap()
                .unwrap();
            assert_eq!(linhas.len(), 1);
            assert_eq!((&*linhas[0].tipo, linhas[0].quantidade), ("Vizinho", 3));
        }
    }

    #[test]
    fn falha_no_segundo_item_preserva_observacao_anterior() {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://a.test/sei").unwrap();
        let periodo = Periodo {
            de: "01/02/2024",
            ate: "29/02/2024",
            concluidos: false,
        };
        registrar(
            &mut banco,
            &origem,
            "a",
            "007",
            periodo,
            &[item("Antes", 1)],
        )
        .unwrap();
        banco
            .execute_batch(
                "CREATE TRIGGER falha BEFORE INSERT ON sim_desempenho_tipo
                 WHEN NEW.tipo='Falha' BEGIN SELECT RAISE(ABORT,'falha sintética'); END;",
            )
            .unwrap();
        assert!(
            registrar(
                &mut banco,
                &origem,
                "a",
                "007",
                periodo,
                &[item("Parcial", 2), item("Falha", 3)],
            )
            .is_err()
        );
        let linhas = ler(&banco, &origem, "a", "007", periodo).unwrap().unwrap();
        assert_eq!(linhas.len(), 1);
        assert_eq!((&*linhas[0].tipo, linhas[0].quantidade), ("Antes", 1));
    }
}
