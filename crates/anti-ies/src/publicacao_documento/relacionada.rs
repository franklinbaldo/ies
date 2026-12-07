//! Cadastro relacionado oferecido pelo documento com publicação concluída.
use super::{HASH, url};
use crate::documentos::{cadastro, campo_formulario_unico, erros_de_modelo};
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::cancelamento_documento::Situacao;
use iesei::instalacao::Instalacao;
use iesei::publicacao_documento::relacionada as modelo;
use rusqlite::Connection;

pub(crate) const GERAR: &str = "publicacao_gerar_relacionada";

pub(super) fn link(processo: &str, documento: &str) -> String {
    let href = escapar(&format!(
        "{}&acao_retorno=arvore_visualizar",
        url(GERAR, "arvore_visualizar", processo, documento)
    ));
    format!("<a href=\"{href}\">Gerar Documento Relacionado</a>")
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn contem_parametro(alvo: &str, nome: &str) -> bool {
    alvo.split_once('?').is_some_and(|(_, consulta)| {
        consulta
            .split('&')
            .any(|par| par.split('=').next() == Some(nome))
    })
}

fn conferir_cadastro(corpo: &str, processo: &str) -> Option<(String, String, String)> {
    let campos = [
        ("hdnIdProcedimento", processo),
        ("hdnFlagDocumentoCadastro", "2"),
        ("rdoNivelAcesso", "0"),
        ("rdoTextoInicial", "N"),
    ];
    if corpo.split('&').count() != 7
        || !campos
            .iter()
            .all(|(nome, valor)| campo_formulario_unico(corpo, nome).as_deref() == Some(*valor))
    {
        return None;
    }
    let documento = campo_formulario_unico(corpo, "hdnIdDocumento").filter(|id| decimal(id))?;
    let serie = campo_formulario_unico(corpo, "hdnIdSerie").filter(|id| decimal(id))?;
    let descricao = campo_formulario_unico(corpo, "txtDescricao")?;
    Some((documento, serie, descricao))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Some(processo) = parametro_unico(alvo, "id_procedimento").filter(|id| decimal(id)) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if parametro_unico(alvo, "infra_hash") != Some(HASH)
        || parametro_unico(alvo, "arvore") != Some("1")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match crate::documento_arvore::lista_visivel(banco, instalacao, cenario, processo) {
        Ok(true) => {}
        Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
        Err(estado) => return Resposta::nova(estado),
    }
    let acao_origem = parametro_unico(alvo, "acao_origem");
    match metodo {
        "GET" if acao_origem == Some("arvore_visualizar") => {
            let Some(documento) = parametro_unico(alvo, "id_documento").filter(|id| decimal(id))
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match crate::documento_cancelar::estado(banco, instalacao, cenario, documento, processo)
            {
                Ok(Some(Situacao::Disponivel)) => {}
                Ok(_) => return Resposta::nova(Estado::NaoEncontrado),
                Err(estado) => return Resposta::nova(estado),
            }
            match modelo::serie_oferecida(banco, instalacao, cenario, processo, documento) {
                Ok(Some(serie)) => cadastro(
                    banco,
                    instalacao,
                    cenario,
                    processo,
                    &serie,
                    Some(documento),
                ),
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        "POST" if acao_origem == Some(GERAR) && !contem_parametro(alvo, "id_documento") => {
            let Some((documento, serie, descricao)) = conferir_cadastro(corpo, processo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let cadastro = modelo::Cadastro {
                origem: &documento,
                serie: &serie,
                descricao: &descricao,
            };
            match modelo::criar(banco, instalacao, cenario, processo, cadastro) {
                Ok(Some(criado)) => Resposta::redirecionar(format!(
                    "{}&atualizar_arvore=1",
                    url("arvore_visualizar", GERAR, processo, &criado.id.to_string())
                )),
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(erro) => erros_de_modelo(&erro),
            }
        }
        "GET" | "POST" => Resposta::nova(Estado::RequisicaoInvalida),
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
