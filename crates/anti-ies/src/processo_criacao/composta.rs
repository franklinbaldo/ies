//! Mutação cadastral composta na bancada sintética (`https://sei.test/sei`).
use super::alteracao::redirecionar_para_arvore;
use super::assuntos::CATALOGO_SINTETICO;
use crate::protocolo_sintetico::CONTATOS_RI1225;
use crate::{Estado, Resposta};
use iesei::criacao_processo::{self, Criado};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::collections::HashSet;

pub(super) struct Pedido<'a> {
    pub(super) id_tipo: &'a str,
    pub(super) especificacao: &'a str,
    pub(super) observacao: &'a str,
    pub(super) nivel: (i64, Option<&'a str>, Option<&'a str>),
    pub(super) prioridade: Option<(&'a str, &'a str)>,
    pub(super) assuntos: &'a str,
    pub(super) interessados: &'a str,
}

fn analisar_lupa(bruto: &str) -> Option<Vec<(String, String)>> {
    if bruto.is_empty() {
        return Some(Vec::new());
    }
    let mut itens = Vec::new();
    for parte in bruto.split('¥') {
        let (id, rotulo) = parte.split_once('±')?;
        if id.is_empty() || rotulo.is_empty() {
            return None;
        }
        itens.push((id.to_owned(), rotulo.to_owned()));
    }
    Some(itens)
}

fn assuntos_validos(criado: &Criado, novos: &[(String, String)]) -> bool {
    if novos.is_empty() {
        return false;
    }
    for (id, rotulo) in novos {
        let existente = criado
            .assuntos
            .iter()
            .any(|a| &a.id == id && &a.rotulo == rotulo);
        let catalogo = CATALOGO_SINTETICO
            .iter()
            .any(|(cid, crot)| cid == id && crot == rotulo);
        if !existente && !catalogo {
            return false;
        }
    }
    let mut vistos = HashSet::new();
    for (id, _) in novos {
        let ja_repetido = criado.assuntos.iter().filter(|a| &a.id == id).count() > 1;
        if !ja_repetido && !vistos.insert(id.as_str()) {
            return false;
        }
    }
    true
}

fn interessados_validos(criado: &Criado, novos: &[(String, String)]) -> bool {
    for (id, nome) in novos {
        let existente = criado
            .interessados
            .iter()
            .any(|i| &i.id == id && &i.nome == nome);
        let catalogo = CONTATOS_RI1225
            .iter()
            .any(|(cid, cnome)| cid == id && cnome == nome);
        if !existente && !catalogo {
            return false;
        }
    }
    let mut vistos = HashSet::new();
    for (id, _) in novos {
        let ja_repetido = criado.interessados.iter().filter(|i| &i.id == id).count() > 1;
        if !ja_repetido && !vistos.insert(id.as_str()) {
            return false;
        }
    }
    true
}

pub(super) fn alterar(
    alvo_url: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    pedido: &Pedido<'_>,
) -> Resposta {
    if pedido.observacao
        != pedido
            .observacao
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\n', "\r\n")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(novos_assuntos) = analisar_lupa(pedido.assuntos) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(novos_interessados) = analisar_lupa(pedido.interessados) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if !assuntos_validos(criado, &novos_assuntos)
        || !interessados_validos(criado, &novos_interessados)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if pedido.id_tipo != criado.id_tipo
        && !matches!(
            criacao_processo::consultar(banco, instalacao, cenario, pedido.id_tipo),
            Ok(Some(_))
        )
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let tx = match Transaction::new_unchecked(banco, TransactionBehavior::Immediate) {
        Ok(tx) => tx,
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    let (nivel, hip_id, hip_nome) = pedido.nivel;
    let (prio_id, prio_nome) = match pedido.prioridade {
        Some((id, nome)) => (Some(id), Some(nome)),
        None => (None, None),
    };
    let alterado = tx.execute(
        "UPDATE processo_criado
         SET id_tipo=?1, especificacao=?2, observacoes=?3, nivel=?4, hipotese_id=?5, hipotese_nome=?6,
             prioridade_id=?16, prioridade_nome=?17
         WHERE origem=?7 AND cenario=?8 AND id_procedimento=?9
           AND id_tipo=?10 AND especificacao=?11 AND observacoes=?12
           AND nivel=?13 AND hipotese_id IS ?14 AND hipotese_nome IS ?15
           AND prioridade_id IS ?18 AND prioridade_nome IS ?19",
        rusqlite::params![
            pedido.id_tipo,
            pedido.especificacao,
            pedido.observacao,
            nivel,
            hip_id,
            hip_nome,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.id_tipo,
            criado.especificacao,
            criado.observacoes,
            criado.nivel,
            criado.hipotese_id,
            criado.hipotese_nome,
            prio_id,
            prio_nome,
            criado.prioridade_id,
            criado.prioridade_nome,
        ],
    );
    let Ok(1) = alterado else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(id_proc): Result<i64, _> = tx.query_row(
        "SELECT id FROM processo_criado WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        rusqlite::params![instalacao.url_base(), cenario, criado.id_procedimento],
        |r| r.get(0),
    ) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if tx
        .execute(
            "DELETE FROM processo_criado_assunto WHERE id_processo=?1",
            [id_proc],
        )
        .is_err()
        || tx
            .execute(
                "DELETE FROM processo_criado_interessado WHERE id_processo=?1",
                [id_proc],
            )
            .is_err()
    {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    for (pos, (id, rotulo)) in novos_assuntos.into_iter().enumerate() {
        let Ok(pos) = i64::try_from(pos) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if tx
            .execute(
                "INSERT INTO processo_criado_assunto (id_processo,posicao,id_assunto,assunto) VALUES (?1,?2,?3,?4)",
                rusqlite::params![id_proc, pos, id, rotulo],
            )
            .is_err()
        {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
    }
    for (pos, (id, nome)) in novos_interessados.into_iter().enumerate() {
        let Ok(pos) = i64::try_from(pos) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if tx
            .execute(
                "INSERT INTO processo_criado_interessado (id_processo,posicao,id_interessado,nome) VALUES (?1,?2,?3,?4)",
                rusqlite::params![id_proc, pos, id, nome],
            )
            .is_err()
        {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
    }
    if tx.commit().is_err() {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    redirecionar_para_arvore(alvo_url, &criado.id_procedimento)
}
