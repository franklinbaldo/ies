use super::{ErroProcessos, PedidoEnvio, ProcessoSimulado, ler};
use crate::conclusoes::{ReaberturaProgramada, registrar_reabertura};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension as _, params};

#[derive(Clone, Copy, Debug, Default)]
pub struct OpcoesEnvio<'a> {
    pub notificar_email: bool,
    pub reabertura: Option<&'a ReaberturaProgramada>,
}

/// Tramita para todos os destinos com opções de notificação e reabertura programada.
///
/// # Errors
/// Recusa lista vazia, destinos repetidos, não oferecidos ou já abertos,
/// origem fechada, reabertura combinada com `manter_aberto` e falhas de SQLite.
pub fn enviar_destinos_da_unidade_com_opcoes(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pedido: PedidoEnvio<'_, &[&str]>,
    unidade: &str,
    opcoes: OpcoesEnvio<'_>,
) -> Result<ProcessoSimulado, ErroProcessos> {
    enviar_com_unidade(banco, instalacao, cenario, pedido, Some(unidade), opcoes)
}

/// Lê se o último envio na unidade de origem solicitou notificação por e-mail.
///
/// # Errors
/// Propaga falha SQLite.
pub fn ler_notificacao_envio(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade_origem: &str,
) -> rusqlite::Result<Option<bool>> {
    let valor: Option<i64> = banco
        .query_row(
            "SELECT notificar_email FROM sim_envio_notificacao
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade_origem=?4",
            params![instalacao.url_base(), cenario, id, unidade_origem],
            |linha| linha.get(0),
        )
        .optional()?;
    Ok(valor.map(|v| v != 0))
}

pub(super) fn enviar_com_unidade(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pedido: PedidoEnvio<'_, &[&str]>,
    unidade: Option<&str>,
    opcoes: OpcoesEnvio<'_>,
) -> Result<ProcessoSimulado, ErroProcessos> {
    if opcoes.reabertura.is_some() && pedido.manter_aberto {
        return Err(ErroProcessos::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    let mut processo =
        ler(&tx, instalacao, cenario, pedido.id)?.ok_or(ErroProcessos::ProcessoNaoEncontrado)?;
    let unidade_atual = unidade.unwrap_or(&processo.unidade_origem).to_owned();
    if !processo.aberto_em.contains(&unidade_atual) {
        return Err(ErroProcessos::OrigemNaoAberta);
    }
    if pedido.id_destino.is_empty() {
        return Err(ErroProcessos::DadoInvalido);
    }
    let mut siglas = Vec::with_capacity(pedido.id_destino.len());
    for id in pedido.id_destino {
        let destino = processo
            .destinos
            .iter()
            .find(|d| d.id == *id)
            .ok_or(ErroProcessos::DestinoNaoOferecido)?;
        if processo.aberto_em.contains(&destino.sigla) {
            return Err(ErroProcessos::DestinoJaAberto);
        }
        if siglas.contains(&destino.sigla) {
            return Err(ErroProcessos::DadoInvalido);
        }
        siglas.push(destino.sigla.clone());
    }
    if pedido.remover_anotacoes {
        if unidade_atual != processo.unidade_origem {
            return Err(ErroProcessos::AnotacaoNaoObservada);
        }
        let anotacao = processo
            .anotacao_origem
            .as_mut()
            .ok_or(ErroProcessos::AnotacaoNaoObservada)?;
        anotacao.clear();
    }
    if !pedido.manter_aberto {
        processo
            .aberto_em
            .retain(|unidade| unidade != &unidade_atual);
    }
    processo.aberto_em.extend(siglas);
    let origem = instalacao.url_base();
    tx.execute(
        "UPDATE processo_simulado SET anotacao_origem=?4
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        params![origem, cenario, pedido.id, processo.anotacao_origem],
    )?;
    tx.execute(
        "DELETE FROM processo_abertura
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        params![origem, cenario, pedido.id],
    )?;
    for (i, unidade) in processo.aberto_em.iter().enumerate() {
        let i = i64::try_from(i).map_err(|_| ErroProcessos::DadoInvalido)?;
        tx.execute(
            "INSERT INTO processo_abertura
             (origem, cenario, id_procedimento, posicao, unidade)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![origem, cenario, pedido.id, i, unidade],
        )?;
    }
    if opcoes.notificar_email {
        tx.execute(
            "INSERT OR REPLACE INTO sim_envio_notificacao
             (origem, cenario, id_procedimento, unidade_origem, notificar_email)
             VALUES (?1, ?2, ?3, ?4, 1)",
            params![origem, cenario, pedido.id, unidade_atual],
        )?;
    }
    if let Some(reabertura) = opcoes.reabertura {
        registrar_reabertura(
            &tx,
            instalacao,
            cenario,
            pedido.id,
            &unidade_atual,
            "enviar",
            reabertura,
        )?;
    }
    tx.commit()?;
    Ok(processo)
}
