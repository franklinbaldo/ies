//! Estado da gerência de assinaturas externas por documento de treinamento.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, Result};

mod cancelamento;
pub use cancelamento::cancelar;

pub struct Escopo<'a> {
    pub instalacao: &'a Instalacao,
    pub cenario: &'a str,
    pub processo: &'a str,
    pub documento: &'a str,
    pub unidade: &'a str,
}

impl<'a> Escopo<'a> {
    fn chaves(&self) -> (String, &str, &str, &str, &str) {
        (
            self.instalacao.url_base(),
            self.cenario,
            self.processo,
            self.documento,
            self.unidade,
        )
    }
}

pub struct Usuario {
    pub id: String,
    pub nome: String,
    pub email: String,
}

impl Usuario {
    #[must_use]
    pub fn rotulo(&self) -> String {
        format!("{} ({})", self.nome, self.email)
    }
}

pub struct Oferta {
    pub remetente: String,
    pub usuarios: Vec<Usuario>,
}

pub struct Liberacao {
    pub id: String,
    pub usuario: String,
    pub unidade: String,
    pub liberacao: String,
    pub validade: String,
    pub visualizacao: String,
    pub utilizacao: String,
    pub cancelamento: String,
}

/// Cadastra a oferta observável sem apagar liberações existentes.
pub fn semear(banco: &Connection, escopo: &Escopo<'_>, oferta: &Oferta) -> Result<()> {
    let (origem, cenario, processo, documento, unidade) = escopo.chaves();
    let txn = banco.unchecked_transaction()?;
    txn.execute(
        "INSERT INTO sim_assinatura_externa_oferta VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(origem, cenario, processo, documento, unidade)
         DO UPDATE SET remetente=excluded.remetente",
        (
            &origem,
            cenario,
            processo,
            documento,
            unidade,
            &oferta.remetente,
        ),
    )?;
    txn.execute(
        "DELETE FROM sim_assinatura_externa_usuario
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5",
        escopo.chaves(),
    )?;
    for usuario in &oferta.usuarios {
        txn.execute(
            "INSERT INTO sim_assinatura_externa_usuario VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            (
                &origem,
                cenario,
                processo,
                documento,
                unidade,
                &usuario.id,
                &usuario.nome,
                &usuario.email,
            ),
        )?;
    }
    txn.commit()
}

pub fn oferta(banco: &Connection, escopo: &Escopo<'_>) -> Result<Option<Oferta>> {
    let Some(remetente) = banco
        .query_row(
            "SELECT remetente FROM sim_assinatura_externa_oferta
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5",
            escopo.chaves(),
            |linha| linha.get(0),
        )
        .optional()?
    else {
        return Ok(None);
    };
    let mut consulta = banco.prepare(
        "SELECT id_usuario, nome, email FROM sim_assinatura_externa_usuario
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5
         ORDER BY id_usuario",
    )?;
    let usuarios = consulta
        .query_map(escopo.chaves(), |linha| {
            Ok(Usuario {
                id: linha.get(0)?,
                nome: linha.get(1)?,
                email: linha.get(2)?,
            })
        })?
        .collect::<Result<_>>()?;
    Ok(Some(Oferta {
        remetente,
        usuarios,
    }))
}

pub fn listar(banco: &Connection, escopo: &Escopo<'_>) -> Result<Vec<Liberacao>> {
    let mut consulta = banco.prepare(
        "SELECT CAST(id AS TEXT), usuario, unidade, liberacao, validade, visualizacao, utilizacao, cancelamento
         FROM sim_assinatura_externa_liberacao
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5
         ORDER BY id DESC",
    )?;
    consulta
        .query_map(escopo.chaves(), |linha| {
            Ok(Liberacao {
                id: linha.get(0)?,
                usuario: linha.get(1)?,
                unidade: linha.get(2)?,
                liberacao: linha.get(3)?,
                validade: linha.get(4)?,
                visualizacao: linha.get(5)?,
                utilizacao: linha.get(6)?,
                cancelamento: linha.get(7)?,
            })
        })?
        .collect()
}

pub fn liberar(
    banco: &Connection,
    escopo: &Escopo<'_>,
    usuario: &str,
    dias: u16,
) -> Result<Option<String>> {
    let (origem, cenario, processo, documento, unidade) = escopo.chaves();
    banco.query_row(
        "INSERT INTO sim_assinatura_externa_liberacao
         (origem, cenario, processo, documento, unidade, usuario, liberacao, validade)
         SELECT origem, cenario, processo, documento, unidade, email,
                strftime('%d/%m/%Y %H:%M','now'), strftime('%d/%m/%Y %H:%M','now', '+' || ?7 || ' days')
         FROM sim_assinatura_externa_usuario
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5 AND id_usuario=?6
               AND ?7 BETWEEN 1 AND 9999
         RETURNING CAST(id AS TEXT)",
        (origem, cenario, processo, documento, unidade, usuario, dias), |linha| linha.get(0),
    ).optional()
}
