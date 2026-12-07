//! Oferta única de cadastro e envio do agendamento sintético.
use super::{AGENDAR, campo_formulario_unico, escapar, parametro_unico, url};
use crate::{Estado, Resposta};
use iesei::instalacao::Instalacao;
use iesei::publicacao_documento::{self, PedidoDeAgendamento, Publicacao};
use rusqlite::Connection;

const MOTIVO: &str = "1";
const VEICULO: &str = "1";

fn formulario(processo: &str, documento: &str, item: &Publicacao) -> Resposta {
    let action = escapar(&url(AGENDAR, AGENDAR, processo, documento));
    let numero = escapar(&item.numero);
    let identificacao = escapar(&item.tipo);
    let motivo = escapar(&item.motivo);
    let veiculo = escapar(&item.veiculo);
    let data = escapar(&item.data);
    Resposta::html(format!(
        "<html><body><form id='frmPublicacaoCadastro' method='post' action='{action}'>
         <input type='hidden' name='hdnInfraTipoPagina' value='2'>
         <button type='submit' name='sbmCadastrarPublicacao' value='Salvar'>Salvar</button>
         <input type='text' id='txtDocumento' name='txtDocumento' value='{numero}' readonly>
         <input type='text' id='txtIdentificacaoDocumento' name='txtIdentificacaoDocumento' value='{identificacao}' readonly>
         <select id='selStaMotivo' name='selStaMotivo'><option value='null'></option><option value='{MOTIVO}'>{motivo}</option></select>
         <select id='selVeiculoPublicacao' name='selVeiculoPublicacao'><option value='{VEICULO}' selected>{veiculo}</option></select>
         <input type='text' id='txtDisponibilizacao' name='txtDisponibilizacao' value='{data}'>
         <textarea id='txaResumo' name='txaResumo'></textarea>
         <select id='selVeiculoIO' name='selVeiculoIO'></select>
         <input type='text' name='txtPaginaIO' value=''>
         <input type='text' name='txtDataIO' value=''>
         <input type='hidden' id='hdnIdPublicacao' name='hdnIdPublicacao' value=''>
         <input type='hidden' name='hdnStaEstado' value=''>
         <input type='hidden' name='hdnStaTipoVeiculoPublicacao' value=''>
         <input type='hidden' name='hdnStaMotivo' value=''>
         <input type='hidden' id='hdnIdVeiculoPublicacao' name='hdnIdVeiculoPublicacao' value='{VEICULO}'>
         <input type='hidden' name='hdnDtaDisponibilizacao' value='{data}'>
         </form></body></html>"
    ))
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    item: &Publicacao,
) -> Resposta {
    let (Some(processo), Some(documento)) = (
        parametro_unico(alvo, "id_procedimento"),
        parametro_unico(alvo, "id_documento"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if metodo == "GET" {
        return formulario(processo, documento, item);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let campo = |nome| campo_formulario_unico(corpo, nome);
    let (Some(data), Some(resumo)) = (campo("txtDisponibilizacao"), campo("txaResumo")) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let esperados = [
        ("hdnInfraTipoPagina", "2"),
        ("sbmCadastrarPublicacao", "Salvar"),
        ("txtDocumento", &item.numero),
        ("txtIdentificacaoDocumento", &item.tipo),
        ("selStaMotivo", MOTIVO),
        ("selVeiculoPublicacao", VEICULO),
        ("txtPaginaIO", ""),
        ("txtDataIO", ""),
        ("hdnIdPublicacao", ""),
        ("hdnStaEstado", ""),
        ("hdnStaTipoVeiculoPublicacao", ""),
        ("hdnStaMotivo", MOTIVO),
        ("hdnIdVeiculoPublicacao", VEICULO),
        ("hdnDtaDisponibilizacao", data.as_str()),
    ];
    if parametro_unico(alvo, "acao_origem") != Some(AGENDAR)
        || corpo.split('&').count() != esperados.len() + 2
        || !esperados
            .iter()
            .all(|(nome, valor)| campo(nome).as_deref() == Some(*valor))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let pedido = PedidoDeAgendamento {
        veiculo: &item.veiculo,
        data: &data,
        motivo: &item.motivo,
        resumo: &resumo,
    };
    match publicacao_documento::agendar(banco, instalacao, cenario, processo, documento, pedido) {
        Ok(Some(_)) => Resposta::redirecionar(format!(
            "{}&atualizar_arvore=1",
            url("arvore_visualizar", AGENDAR, processo, documento)
        )),
        Ok(None) => Resposta::nova(Estado::MetodoNaoPermitido),
        Err(rusqlite::Error::InvalidQuery) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
