//! Observações da tela de pontos de controle no banco efêmero.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Debug, PartialEq, Eq)]
pub struct Ponto {
    pub id: String,
    pub rotulo: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Registro {
    pub data_hora: String,
    pub usuario: String,
    pub ponto_de_controle: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Observacao {
    pub ponto_atual: Option<String>,
    pub opcoes: Vec<Ponto>,
    pub historico: Option<Vec<Registro>>,
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn valida(foto: &Observacao) -> bool {
    !foto.opcoes.is_empty()
        && foto
            .ponto_atual
            .as_deref()
            .is_none_or(|id| foto.opcoes.iter().any(|p| p.id == id))
        && foto.opcoes.iter().enumerate().all(|(i, p)| {
            decimal(&p.id)
                && !p.rotulo.trim().is_empty()
                && !foto.opcoes[..i].iter().any(|outro| outro.id == p.id)
        })
        && foto.historico.iter().flatten().all(|r| {
            [&r.data_hora, &r.usuario, &r.ponto_de_controle]
                .iter()
                .all(|v| !v.trim().is_empty())
        })
}

/// Guarda a observação de um processo na unidade, preservando a ordem publicada.
///
/// # Errors
/// Recusa observações inválidas, processo ausente e falhas SQLite.
pub fn guardar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    foto: &Observacao,
) -> rusqlite::Result<()> {
    if cenario.is_empty() || unidade.trim().is_empty() || !decimal(id) || !valida(foto) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = banco.transaction()?;
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, id, unidade];
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM sim_processo WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)", params![origem, cenario, id], |r| r.get::<_, bool>(0))? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.execute(
        "INSERT INTO processo_pontos_de_controle VALUES (?1,?2,?3,?4,?5,?6)
         ON CONFLICT (origem,cenario,id_procedimento,unidade) DO UPDATE SET
         ponto_atual=excluded.ponto_atual, historico_publicado=excluded.historico_publicado",
        params![
            origem,
            cenario,
            id,
            unidade,
            foto.ponto_atual,
            foto.historico.is_some()
        ],
    )?;
    tx.execute("DELETE FROM processo_pontos_de_controle_opcao WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4", escopo)?;
    tx.execute("DELETE FROM processo_pontos_de_controle_historico WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4", escopo)?;
    for (posicao, ponto) in foto.opcoes.iter().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO processo_pontos_de_controle_opcao VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                origem,
                cenario,
                id,
                unidade,
                posicao,
                ponto.id,
                ponto.rotulo
            ],
        )?;
    }
    for (posicao, linha) in foto.historico.iter().flatten().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO processo_pontos_de_controle_historico VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                origem,
                cenario,
                id,
                unidade,
                posicao,
                linha.data_hora,
                linha.usuario,
                linha.ponto_de_controle
            ],
        )?;
    }
    tx.commit()
}

/// Lê a observação do processo e da unidade, quando publicada.
///
/// # Errors
/// Propaga falhas SQLite ou inconsistências na observação.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> rusqlite::Result<Option<Observacao>> {
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, id, unidade];
    let Some((ponto_atual, historico_publicado)) = banco
        .query_row(
            "SELECT ponto_atual,historico_publicado FROM processo_pontos_de_controle
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
            escopo,
            |r| Ok((r.get(0)?, r.get::<_, bool>(1)?)),
        )
        .optional()?
    else {
        return Ok(None);
    };
    let opcoes = banco
        .prepare(
            "SELECT id_ponto,rotulo FROM processo_pontos_de_controle_opcao
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4 ORDER BY posicao",
        )?
        .query_map(escopo, |r| {
            Ok(Ponto {
                id: r.get(0)?,
                rotulo: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let historico = if historico_publicado {
        Some(
            banco
                .prepare(
                    "SELECT data_hora,usuario,rotulo FROM processo_pontos_de_controle_historico
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4 ORDER BY posicao",
                )?
                .query_map(escopo, |r| {
                    Ok(Registro {
                        data_hora: r.get(0)?,
                        usuario: r.get(1)?,
                        ponto_de_controle: r.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?,
        )
    } else {
        None
    };
    let foto = Observacao {
        ponto_atual,
        opcoes,
        historico,
    };
    if !valida(&foto) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(Some(foto))
}
