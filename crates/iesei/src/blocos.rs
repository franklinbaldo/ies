//! Estado de uma unica pagina de blocos no banco derivado do ensaio.
//! Nao armazenar href assinado, cookie, hash ou dados da sessao operacional.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tipo {
    Assinatura,
    Interno,
    Reuniao,
}
impl Tipo {
    #[must_use]
    pub const fn nome(self) -> &'static str {
        match self {
            Self::Assinatura => "assinatura",
            Self::Interno => "interno",
            Self::Reuniao => "reuniao",
        }
    }
    #[must_use]
    pub const fn acao(self) -> &'static str {
        match self {
            Self::Assinatura => "bloco_assinatura_listar",
            Self::Interno => "bloco_interno_listar",
            Self::Reuniao => "bloco_reuniao_listar",
        }
    }
    #[must_use]
    pub fn da_acao(acao: &str) -> Option<Self> {
        match acao {
            "bloco_assinatura_listar" => Some(Self::Assinatura),
            "bloco_interno_listar" => Some(Self::Interno),
            "bloco_reuniao_listar" => Some(Self::Reuniao),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Linha {
    pub numero: String,
    pub estado: String,
    pub descricao: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pagina {
    pub tipo: Tipo,
    pub total: usize,
    /// Ausente em lista comprovadamente vazia.
    pub faixa: Option<(usize, usize)>,
    pub linhas: Vec<Linha>,
}
fn valido(p: &Pagina) -> bool {
    let intervalo = match p.faixa {
        Some((inicio, fim)) => {
            inicio > 0 && fim >= inicio && fim <= p.total && fim - inicio + 1 == p.linhas.len()
        }
        None => p.total == 0 && p.linhas.is_empty(),
    };
    let mut vistos = HashSet::new();
    intervalo
        && p.linhas.iter().all(|l| {
            !l.numero.is_empty()
                && l.numero.bytes().all(|c| c.is_ascii_digit())
                && vistos.insert(&l.numero)
        })
}
/// Guarda somente estado de uma pagina; a fixture nao declara completude.
/// # Errors
/// Falha se a forma observada nao fecha ou se o SQLite recusar a gravacao.
pub fn guardar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    guardar_na_pagina(banco, instalacao, cenario, 1, pagina)
}

/// Persiste uma pagina observada sem apagar as demais.
/// # Errors
/// Recusa pagina zero, dados incoerentes e erros SQLite.
pub fn guardar_na_pagina(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero_pagina: usize,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    let transacao = banco.transaction()?;
    substituir_pagina(&transacao, instalacao, cenario, numero_pagina, pagina)?;
    transacao.commit()
}

fn substituir_pagina(
    transacao: &rusqlite::Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero_pagina: usize,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    if cenario.is_empty() || numero_pagina == 0 || !valido(pagina) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let numero_pagina = i64::try_from(numero_pagina).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let total = i64::try_from(pagina.total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let (inicio, fim) = pagina.faixa.map_or((None, None), |(i, f)| {
        (i64::try_from(i).ok(), i64::try_from(f).ok())
    });
    if pagina.faixa.is_some() && (inicio.is_none() || fim.is_none()) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    transacao.execute(
        "DELETE FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND pagina=?4",
        params![
            instalacao.url_base(),
            cenario,
            pagina.tipo.nome(),
            numero_pagina
        ],
    )?;
    transacao.execute(
        "INSERT INTO sim_bloco_pagina(origem,cenario,tipo,pagina,total,inicio,fim)
         VALUES(?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(origem,cenario,tipo,pagina) DO UPDATE SET
         total=excluded.total,inicio=excluded.inicio,fim=excluded.fim",
        params![
            instalacao.url_base(),
            cenario,
            pagina.tipo.nome(),
            numero_pagina,
            total,
            inicio,
            fim
        ],
    )?;
    for (posicao, linha) in pagina.linhas.iter().enumerate() {
        transacao.execute(
            "INSERT INTO sim_bloco_linha(origem,cenario,tipo,pagina,posicao,numero,estado,descricao)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                instalacao.url_base(),
                cenario,
                pagina.tipo.nome(),
                numero_pagina,
                i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?,
                linha.numero,
                linha.estado,
                linha.descricao
            ],
        )?;
    }
    Ok(())
}
/// Le uma pagina existente sem inferir paginas ou blocos ausentes.
/// # Errors
/// Propaga erro SQLite ou representacao numerica inconsistente.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
) -> rusqlite::Result<Option<Pagina>> {
    ler_pagina(banco, instalacao, cenario, tipo, 1)
}

/// Lê somente a pagina solicitada e observada; ausente nao significa vazia.
/// # Errors
/// Propaga erros SQLite e recusa indices nao representaveis.
pub fn ler_pagina(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero_pagina: usize,
) -> rusqlite::Result<Option<Pagina>> {
    if numero_pagina == 0 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let numero_pagina = i64::try_from(numero_pagina).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let linha: Option<(i64, Option<i64>, Option<i64>)> = banco
        .query_row(
            "SELECT total,inicio,fim FROM sim_bloco_pagina
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND pagina=?4",
            params![instalacao.url_base(), cenario, tipo.nome(), numero_pagina],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((total, inicio, fim)) = linha else {
        return Ok(None);
    };
    let total = usize::try_from(total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let faixa = match (inicio, fim) {
        (Some(i), Some(f)) => Some((
            usize::try_from(i).map_err(|_| rusqlite::Error::InvalidQuery)?,
            usize::try_from(f).map_err(|_| rusqlite::Error::InvalidQuery)?,
        )),
        (None, None) => None,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    let mut consulta = banco.prepare(
        "SELECT numero,estado,descricao FROM sim_bloco_linha
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND pagina=?4 ORDER BY posicao",
    )?;
    let linhas = consulta
        .query_map(
            params![instalacao.url_base(), cenario, tipo.nome(), numero_pagina],
            |r| {
                Ok(Linha {
                    numero: r.get(0)?,
                    estado: r.get(1)?,
                    descricao: r.get(2)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let pagina = Pagina {
        tipo,
        total,
        faixa,
        linhas,
    };
    if !valido(&pagina) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(Some(pagina))
}

/// Indices de paginas realmente registradas para este tipo/cenario.
/// # Errors
/// Propaga falhas SQLite.
pub fn paginas_observadas(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
) -> rusqlite::Result<Vec<usize>> {
    let mut consulta = banco.prepare(
        "SELECT pagina FROM sim_bloco_pagina WHERE origem=?1 AND cenario=?2 AND tipo=?3 ORDER BY pagina",
    )?;
    let registros =
        consulta.query_map(params![instalacao.url_base(), cenario, tipo.nome()], |r| {
            let n: i64 = r.get(0)?;
            usize::try_from(n).map_err(|_| rusqlite::Error::InvalidQuery)
        })?;
    registros.collect()
}

/// Cria identidade sintética somente no cadastro de assinatura de página única.
/// # Errors
/// Recusa cadastro ausente/parcial e propaga falha SQLite sem gravar parcialmente.
pub fn acrescentar_assinatura(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    descricao: &str,
) -> rusqlite::Result<String> {
    acrescentar(banco, instalacao, cenario, Tipo::Assinatura, descricao)
}

/// Cria identidade sintética no cadastro de bloco de página única para o tipo pedido.
/// # Errors
/// Recusa cadastro ausente/parcial e propaga falha SQLite sem gravar parcialmente.
pub fn acrescentar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    descricao: &str,
) -> rusqlite::Result<String> {
    acrescentar_com_opcoes(banco, instalacao, cenario, tipo, descricao, "null", &[])
}

/// Cria identidade sintética no cadastro de bloco de página única com grupo e destinos iniciais.
/// # Errors
/// Recusa cadastro ausente/parcial e propaga falha SQLite sem gravar parcialmente.
pub fn acrescentar_com_opcoes(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    descricao: &str,
    grupo: &str,
    destinos: &[crate::bloco_destino_sintetico::Destino],
) -> rusqlite::Result<String> {
    if descricao.trim().is_empty()
        || grupo.trim().is_empty()
        || (tipo == Tipo::Interno && !destinos.is_empty())
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut vistos = std::collections::HashSet::new();
    for d in destinos {
        if d.id.is_empty()
            || d.nome.is_empty()
            || d.id.contains(['¥', '±'])
            || d.nome.contains(['¥', '±'])
            || !vistos.insert(d.id.as_str())
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
    }
    let tx = rusqlite::Transaction::new_unchecked(banco, rusqlite::TransactionBehavior::Immediate)?;
    let foto = ler(&tx, instalacao, cenario, tipo)?.ok_or(rusqlite::Error::InvalidQuery)?;
    if paginas_observadas(&tx, instalacao, cenario, tipo)? != [1] || foto.total != foto.linhas.len()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut maior = devolucao::maior_reservado_tipo(&tx, instalacao, cenario, tipo)?;
    for linha in &foto.linhas {
        let numero = linha
            .numero
            .parse::<u64>()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        maior = maior.max(numero);
    }
    let id = maior
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?
        .to_string();
    let posicao = i64::try_from(foto.total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let total = posicao
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    tx.execute(
        "UPDATE sim_bloco_pagina SET total=?4,inicio=1,fim=?4
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND pagina=1",
        params![instalacao.url_base(), cenario, tipo.nome(), total],
    )?;
    tx.execute(
        "INSERT INTO sim_bloco_linha(origem,cenario,tipo,pagina,posicao,numero,estado,descricao)
         VALUES(?1,?2,?3,1,?4,?5,'Gerado',?6)",
        params![
            instalacao.url_base(),
            cenario,
            tipo.nome(),
            posicao,
            id,
            descricao
        ],
    )?;
    // A identidade acabou de ser criada nesta transação: não é uma
    // ausência histórica de observação, mas um bloco comprovadamente vazio.
    tx.execute(
        "INSERT INTO sim_bloco_detalhe(origem,cenario,tipo,numero,total,inicio,fim)
         VALUES(?1,?2,?3,?4,0,NULL,NULL)",
        params![instalacao.url_base(), cenario, tipo.nome(), id],
    )?;
    if grupo != "null" {
        tx.execute(
            "INSERT OR REPLACE INTO sim_bloco_linha_grupo(origem,cenario,tipo,numero,id_grupo)
             VALUES(?1,?2,?3,?4,?5)",
            params![instalacao.url_base(), cenario, tipo.nome(), id, grupo],
        )?;
    }
    // A criação não depende de um Controle resumido para existir.
    // A autoridade da geradora, ao contrário, depende de observação válida.
    if instalacao.url_base() == "https://sei.test/sei" {
        let fk: i64 = tx.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
        if fk == 1 {
            if tipo == Tipo::Assinatura {
                tx.execute(
                    "INSERT INTO sim_bloco_cadastro_sintetico(origem,cenario,tipo,numero,grupo)
                     VALUES(?1,?2,?3,?4,?5)",
                    params![instalacao.url_base(), cenario, tipo.nome(), id, grupo],
                )?;
                for (pos, d) in destinos.iter().enumerate() {
                    let pos = i64::try_from(pos).map_err(|_| rusqlite::Error::InvalidQuery)?;
                    tx.execute(
                        "INSERT INTO sim_bloco_destino_sintetico(origem,cenario,tipo,numero,posicao,id,nome)
                         VALUES(?1,?2,?3,?4,?5,?6,?7)",
                        params![instalacao.url_base(), cenario, tipo.nome(), id, pos, d.id, d.nome],
                    )?;
                }
                match crate::banco_cassettes::ler(&tx, instalacao, cenario) {
                    Ok(Some(controle)) if !controle.unidade.as_str().contains('\0') => {
                        tx.execute(
                            "INSERT INTO sim_bloco_geradora_sintetica(origem,cenario,tipo,numero,unidade)
                             VALUES(?1,?2,?3,?4,?5)",
                            params![instalacao.url_base(), cenario, tipo.nome(), id, controle.unidade.as_str()],
                        )?;
                    }
                    Err(crate::banco_cassettes::ErroBancoCassettes::Sqlite(erro)) => {
                        return Err(erro);
                    }
                    _ => {}
                }
            } else {
                tx.execute(
                    "INSERT INTO sim_bloco_cadastro_tipado(origem,cenario,tipo,numero,grupo)
                     VALUES(?1,?2,?3,?4,?5)",
                    params![instalacao.url_base(), cenario, tipo.nome(), id, grupo],
                )?;
                for (pos, d) in destinos.iter().enumerate() {
                    let pos = i64::try_from(pos).map_err(|_| rusqlite::Error::InvalidQuery)?;
                    tx.execute(
                        "INSERT INTO sim_bloco_destino_tipado(origem,cenario,tipo,numero,posicao,id,nome)
                         VALUES(?1,?2,?3,?4,?5,?6,?7)",
                        params![instalacao.url_base(), cenario, tipo.nome(), id, pos, d.id, d.nome],
                    )?;
                }
            }
        }
    }
    tx.commit()?;
    Ok(id)
}

mod excluir;
pub use excluir::{excluir_vazio, exclusao_vazia_oferecida};
mod concluir;
pub use concluir::{concluir_gerado, reabrir_concluido, reabrir_concluido_tipo};
mod devolucao;
pub use devolucao::retirar_recebido;
mod vinculo;
pub(crate) use vinculo::{
    cancelamento_oferecido, projetar_destinos, recolher_destinos, rotas_completas,
};
pub use vinculo::{devolucao_oferecida, devolver_vinculado};

#[cfg(test)]
mod tests;
