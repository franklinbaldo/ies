//! Oferta observada para um documento com um agendamento, ou após cancelá-lo.
use crate::{calendario::DataCivil, instalacao::Instalacao};
use rusqlite::{Connection, OptionalExtension, params};

pub mod relacionada;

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
        || DataCivil::ler(&item.data).is_none()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let sequencia = item
        .agendamento
        .as_deref()
        .map_or(Ok(0_i64), str::parse)
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
    banco.execute(
        "INSERT INTO sim_publicacao_documento
         (origem, cenario, processo, documento, numero, agendamento, ultima_sequencia,
          tipo, veiculo, data, motivo, resumo)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![
            instalacao.url_base(),
            cenario,
            processo,
            documento,
            item.numero,
            item.agendamento,
            sequencia,
            item.tipo,
            item.veiculo,
            item.data,
            item.motivo,
            item.resumo
        ],
    )?;
    Ok(())
}

/// Lê a identidade e o único agendamento publicado, quando observado.
///
/// # Errors
/// Recusa data inconsistente no registro e propaga falhas SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> rusqlite::Result<Option<Publicacao>> {
    let item = banco.query_row(
        "SELECT numero, agendamento, tipo, veiculo, data, motivo, resumo FROM sim_publicacao_documento WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4",
        params![instalacao.url_base(), cenario, processo, documento],
        |linha| Ok(Publicacao {
            numero: linha.get(0)?, agendamento: linha.get(1)?, tipo: linha.get(2)?,
            veiculo: linha.get(3)?, data: linha.get(4)?, motivo: linha.get(5)?, resumo: linha.get(6)?,
        }),
    ).optional()?;
    if let Some(item) = &item
        && DataCivil::ler(&item.data).is_none()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(item)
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

pub struct PedidoDeAgendamento<'a> {
    pub veiculo: &'a str,
    pub data: &'a str,
    pub motivo: &'a str,
    pub resumo: &'a str,
}

/// Agenda somente um documento com oferta conhecida e sem agendamento.
/// O próximo ID considera a sequência persistida dos documentos do cenário.
///
/// # Errors
/// Recusa data civil inválida e propaga falhas SQLite.
pub fn agendar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
    pedido: PedidoDeAgendamento<'_>,
) -> rusqlite::Result<Option<String>> {
    if DataCivil::ler(pedido.data).is_none() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    banco
        .query_row(
            "UPDATE sim_publicacao_documento
             SET (agendamento, ultima_sequencia, veiculo, data, motivo, resumo) = (
                SELECT CAST(proxima AS TEXT), proxima, ?5, ?6, ?7, ?8
                FROM (SELECT MAX(ultima_sequencia) + 1 AS proxima FROM sim_publicacao_documento
                      WHERE origem=?1 AND cenario=?2)
             )
             WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
               AND agendamento IS NULL AND id_serie_relacionada IS NULL
             RETURNING agendamento",
            params![
                instalacao.url_base(),
                cenario,
                processo,
                documento,
                pedido.veiculo,
                pedido.data,
                pedido.motivo,
                pedido.resumo
            ],
            |linha| linha.get(0),
        )
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agendamento_recusa_data_impossivel_sem_reservar_id() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let item = Publicacao {
            numero: "0000101".into(),
            agendamento: None,
            tipo: "Despacho".into(),
            veiculo: "Boletim".into(),
            data: "29/02/2024".into(),
            motivo: "Publicação".into(),
            resumo: "Observação legítima".into(),
        };
        registrar(&banco, &origem, "teste", "1", "10", &item).unwrap();
        assert_eq!(
            ler(&banco, &origem, "teste", "1", "10")
                .unwrap()
                .unwrap()
                .data,
            "29/02/2024"
        );

        let pedido = |data| PedidoDeAgendamento {
            veiculo: "Boletim",
            data,
            motivo: "Publicação",
            resumo: "Novo",
        };
        assert!(matches!(
            agendar(&banco, &origem, "teste", "1", "10", pedido("31/02/2027")),
            Err(rusqlite::Error::InvalidQuery)
        ));
        assert_eq!(
            ler(&banco, &origem, "teste", "1", "10")
                .unwrap()
                .unwrap()
                .agendamento,
            None
        );
        assert_eq!(
            agendar(&banco, &origem, "teste", "1", "10", pedido("01/03/2027"))
                .unwrap()
                .as_deref(),
            Some("1")
        );
        banco
            .execute(
                "UPDATE sim_publicacao_documento SET data='31/02/2027'
                 WHERE origem=?1 AND cenario='teste' AND processo='1' AND documento='10'",
                [origem.url_base()],
            )
            .unwrap();
        assert!(matches!(
            ler(&banco, &origem, "teste", "1", "10"),
            Err(rusqlite::Error::InvalidQuery)
        ));
    }

    #[test]
    fn agendamento_novo_preserva_a_sequencia_apos_cancelar() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let item = Publicacao {
            numero: "0000101".into(),
            agendamento: Some("007".into()),
            tipo: "Despacho".into(),
            veiculo: "Boletim".into(),
            data: "31/12/2026".into(),
            motivo: "Publicação".into(),
            resumo: "Primeiro".into(),
        };
        registrar(&banco, &origem, "teste", "1", "10", &item).unwrap();
        registrar(
            &banco,
            &origem,
            "teste",
            "1",
            "11",
            &Publicacao {
                numero: "0000102".into(),
                agendamento: Some("41".into()),
                ..item
            },
        )
        .unwrap();
        let agendar = || {
            super::agendar(
                &banco,
                &origem,
                "teste",
                "1",
                "10",
                PedidoDeAgendamento {
                    veiculo: "Boletim",
                    data: "01/01/2027",
                    motivo: "Publicação",
                    resumo: "Novo",
                },
            )
            .unwrap()
        };
        assert_eq!(agendar(), None);
        assert!(cancelar(&banco, &origem, "teste", "1", "10", "007").unwrap());
        assert_eq!(agendar().as_deref(), Some("42"));
        assert!(!cancelar(&banco, &origem, "teste", "1", "10", "007").unwrap());
        assert!(cancelar(&banco, &origem, "teste", "1", "10", "42").unwrap());
        assert_eq!(agendar().as_deref(), Some("43"));
        let atual = ler(&banco, &origem, "teste", "1", "10").unwrap().unwrap();
        assert_eq!(atual.resumo, "Novo");
        let vizinho = ler(&banco, &origem, "teste", "1", "11").unwrap().unwrap();
        assert_eq!(vizinho.agendamento.as_deref(), Some("41"));
    }
}
