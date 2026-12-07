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
