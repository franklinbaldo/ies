//! Estado de sobrestamento do processo, separado da unidade de tramitação.
//! Hipótese testável no anti-IES, não transcrição de uma resposta live.
use crate::{instalacao::Instalacao, processos};
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sobrestamento {
    pub unidade: String,
    pub motivo: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VinculoSobrestado {
    pub id_destino: String,
    pub nup_destino: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinhaSobrestado {
    pub id: String,
    pub numero: String,
    pub unidade: String,
    pub motivo: String,
    pub vinculo: Option<VinculoSobrestado>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroSobrestamentos {
    Sqlite(#[from] rusqlite::Error),
    Processo(#[from] processos::ErroProcessos),
    ProcessoNaoEncontrado,
    UnidadeNaoAberta,
    JaSobrestado,
    NaoSobrestado,
    OutraUnidade,
    DadoInvalido,
}
fn identidade_valida(id: &str, unidade: &str) -> bool {
    !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit()) && !unidade.is_empty()
}
/// Consulta a unidade e o motivo persistidos, sem confundir ausência com outra unidade.
///
/// # Errors
/// Preserva a causa SQLite.
pub fn consultar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<Sobrestamento>> {
    banco
        .query_row(
            "SELECT unidade, motivo FROM sim_sobrestamento
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
            params![origem.url_base(), cenario, id],
            |linha| {
                Ok(Sobrestamento {
                    unidade: linha.get(0)?,
                    motivo: linha.get(1)?,
                })
            },
        )
        .optional()
}
/// Consulta o vínculo de destino associado ao sobrestamento, quando houver.
///
/// # Errors
/// Preserva a causa SQLite.
pub fn consultar_vinculo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<VinculoSobrestado>> {
    banco
        .query_row(
            "SELECT id_destino, nup_destino FROM sim_sobrestamento_vinculo
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
            params![origem.url_base(), cenario, id],
            |linha| {
                Ok(VinculoSobrestado {
                    id_destino: linha.get(0)?,
                    nup_destino: linha.get(1)?,
                })
            },
        )
        .optional()
}
/// Lista os processos sobrestados na unidade ativa do cenário sintético.
///
/// # Errors
/// Preserva a causa SQLite.
pub fn listar_unidade(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Vec<LinhaSobrestado>> {
    let mut stmt = banco.prepare(
        "SELECT s.id_procedimento, p.nup, s.unidade, s.motivo, v.id_destino, v.nup_destino
         FROM sim_sobrestamento s
         JOIN sim_processo p
           ON p.origem = s.origem AND p.cenario = s.cenario AND p.id_procedimento = s.id_procedimento
         LEFT JOIN sim_sobrestamento_vinculo v
           ON v.origem = s.origem AND v.cenario = s.cenario AND v.id_procedimento = s.id_procedimento
         WHERE s.origem=?1 AND s.cenario=?2 AND s.unidade=?3
         ORDER BY s.id_procedimento",
    )?;
    stmt.query_map(params![origem.url_base(), cenario, unidade], |r| {
        let id_dest: Option<String> = r.get(4)?;
        let nup_dest: Option<String> = r.get(5)?;
        Ok(LinhaSobrestado {
            id: r.get(0)?,
            numero: r.get(1)?,
            unidade: r.get(2)?,
            motivo: r.get(3)?,
            vinculo: id_dest
                .zip(nup_dest)
                .map(|(id_destino, nup_destino)| VinculoSobrestado {
                    id_destino,
                    nup_destino,
                }),
        })
    })?
    .collect()
}
/// Uma confirmação sobrestá uma única vez; a abertura permanece registrada
/// para ser publicada novamente depois da retomada.
///
/// # Errors
/// Distingue processo inexistente, unidade fechada, estado já sobrestado
/// e erro SQLite.
pub fn sobrestar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    motivo: &str,
) -> Result<(), ErroSobrestamentos> {
    sobrestar_com_vinculo(banco, origem, cenario, id, unidade, motivo, None)
}

/// Sobrestamento vinculado a outro processo existente no cenário.
///
/// # Errors
/// Distingue destino ausente/igual, processo inexistente, unidade fechada e erro SQLite.
pub fn sobrestar_vinculado(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    motivo: &str,
    destino: &VinculoSobrestado,
) -> Result<(), ErroSobrestamentos> {
    if destino.id_destino == id || !identidade_valida(&destino.id_destino, &destino.nup_destino) {
        return Err(ErroSobrestamentos::DadoInvalido);
    }
    sobrestar_com_vinculo(
        banco,
        origem,
        cenario,
        id,
        unidade,
        motivo,
        Some((&destino.id_destino, &destino.nup_destino)),
    )
}

fn sobrestar_com_vinculo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    motivo: &str,
    vinculo: Option<(&str, &str)>,
) -> Result<(), ErroSobrestamentos> {
    if !identidade_valida(id, unidade) || motivo.trim().is_empty() {
        return Err(ErroSobrestamentos::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    let processo = processos::ler(&tx, origem, cenario, id)?
        .ok_or(ErroSobrestamentos::ProcessoNaoEncontrado)?;
    if consultar(&tx, origem, cenario, id)?.is_some() {
        return Err(ErroSobrestamentos::JaSobrestado);
    }
    if !processo.aberto_em.iter().any(|u| u == unidade) {
        return Err(ErroSobrestamentos::UnidadeNaoAberta);
    }
    if let Some((id_destino, nup_destino)) = vinculo {
        let dest = processos::ler(&tx, origem, cenario, id_destino)?
            .ok_or(ErroSobrestamentos::ProcessoNaoEncontrado)?;
        if dest.numero != nup_destino {
            return Err(ErroSobrestamentos::DadoInvalido);
        }
    }
    tx.execute(
        "INSERT INTO sim_sobrestamento
         (origem, cenario, id_procedimento, unidade, motivo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![origem.url_base(), cenario, id, unidade, motivo],
    )?;
    if let Some((id_destino, nup_destino)) = vinculo {
        tx.execute(
            "INSERT INTO sim_sobrestamento_vinculo
             (origem, cenario, id_procedimento, id_destino, nup_destino)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![origem.url_base(), cenario, id, id_destino, nup_destino],
        )?;
    }
    tx.commit()?;
    Ok(())
}
/// Uma confirmação retira o sobrestamento da unidade atual sem retry.
///
/// # Errors
/// Preserva processo, estado anterior e causa SQLite.
pub fn retomar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<(), ErroSobrestamentos> {
    if !identidade_valida(id, unidade) {
        return Err(ErroSobrestamentos::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    processos::ler(&tx, origem, cenario, id)?.ok_or(ErroSobrestamentos::ProcessoNaoEncontrado)?;
    let estado = consultar(&tx, origem, cenario, id)?.ok_or(ErroSobrestamentos::NaoSobrestado)?;
    if estado.unidade != unidade {
        return Err(ErroSobrestamentos::OutraUnidade);
    }
    tx.execute(
        "DELETE FROM sim_sobrestamento_vinculo
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        params![origem.url_base(), cenario, id],
    )?;
    tx.execute(
        "DELETE FROM sim_sobrestamento
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem.url_base(), cenario, id, unidade],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes;
    use crate::processos::ProcessoSimulado;

    #[test]
    fn uma_transicao_por_confirmacao_com_releitura_e_isolamento() {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.teste/sei").unwrap();
        let processo = ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        };
        processos::guardar(&mut banco, &origem, "c1", &processo).unwrap();
        assert_eq!(consultar(&banco, &origem, "c1", "10").unwrap(), None);
        sobrestar(&banco, &origem, "c1", "10", "TESTE", "Aguardando").unwrap();
        assert_eq!(
            consultar(&banco, &origem, "c1", "10").unwrap(),
            Some(Sobrestamento {
                unidade: "TESTE".into(),
                motivo: "Aguardando".into()
            })
        );
        assert!(matches!(
            sobrestar(&banco, &origem, "c1", "10", "TESTE", "Outra"),
            Err(ErroSobrestamentos::JaSobrestado)
        ));
        assert!(matches!(
            retomar(&banco, &origem, "c1", "10", "OUTRA"),
            Err(ErroSobrestamentos::OutraUnidade)
        ));
        assert_eq!(consultar(&banco, &origem, "c2", "10").unwrap(), None);
        retomar(&banco, &origem, "c1", "10", "TESTE").unwrap();
        assert_eq!(consultar(&banco, &origem, "c1", "10").unwrap(), None);
        assert!(matches!(
            retomar(&banco, &origem, "c1", "10", "TESTE"),
            Err(ErroSobrestamentos::NaoSobrestado)
        ));
        assert_eq!(
            processos::ler(&banco, &origem, "c1", "10")
                .unwrap()
                .unwrap()
                .aberto_em,
            vec!["TESTE"]
        );
    }
}
