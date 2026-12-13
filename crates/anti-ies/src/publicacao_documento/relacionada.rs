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
    if campo_formulario_unico(corpo, "hdnIdProcedimento").as_deref() != Some(processo)
        || campo_formulario_unico(corpo, "hdnFlagDocumentoCadastro").as_deref() != Some("2")
    {
        return None;
    }
    let permitidos = [
        "hdnIdProcedimento",
        "hdnFlagDocumentoCadastro",
        "hdnIdDocumento",
        "hdnIdSerie",
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtTextoPadrao",
        "hdnIdTextoPadrao",
        "txtProtocoloDocumentoTextoBase",
        "hdnIdDocumentoTextoBase",
    ];
    let mut vistos = std::collections::HashSet::new();
    for par in corpo.split('&') {
        let (nome, _) = par.split_once('=')?;
        if !permitidos.contains(&nome) || !vistos.insert(nome) {
            return None;
        }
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
            let Some((nivel, hipotese_escolhida)) =
                crate::documentos::hipotese::extrair_do_post(corpo)
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if let Err(estado) = crate::documentos::trabalho::validar_texto_inicial(
                corpo, banco, instalacao, cenario,
            ) {
                return Resposta::nova(estado);
            }
            match crate::documento_cancelar::estado(
                banco, instalacao, cenario, &documento, processo,
            ) {
                Ok(Some(Situacao::Disponivel)) => {}
                Ok(_) => return Resposta::nova(Estado::NaoEncontrado),
                Err(estado) => return Resposta::nova(estado),
            }
            let cadastro = modelo::Cadastro {
                origem: &documento,
                serie: &serie,
                descricao: &descricao,
            };
            match modelo::criar(banco, instalacao, cenario, processo, cadastro) {
                Ok(Some(criado)) => {
                    let hipotese_ref = hipotese_escolhida
                        .as_ref()
                        .map(|(h_id, h_nome)| (h_id.as_str(), *h_nome));
                    if iesei::documento_nivel::gravar(
                        banco,
                        instalacao,
                        cenario,
                        'I',
                        criado.id,
                        nivel,
                        hipotese_ref,
                    )
                    .is_err()
                    {
                        return Resposta::nova(Estado::DadosInsuficientes);
                    }
                    let nome_na_arvore =
                        campo_formulario_unico(corpo, "txtNomeArvore").unwrap_or_default();
                    let observacoes = campo_formulario_unico(corpo, "txaObservacoes")
                        .unwrap_or_default()
                        .replace("\r\n", "\n");
                    let numero_documento =
                        campo_formulario_unico(corpo, "txtNumero").unwrap_or_default();
                    let data_elaboracao =
                        campo_formulario_unico(corpo, "txtDataElaboracao").unwrap_or_default();
                    if (!nome_na_arvore.is_empty()
                        || !observacoes.is_empty()
                        || !numero_documento.is_empty()
                        || !data_elaboracao.is_empty())
                        && iesei::documentos_simulados::alterar_cadastro(
                            banco,
                            instalacao,
                            cenario,
                            processo,
                            criado.id,
                            &descricao,
                            &iesei::documentos_simulados::CadastroDocumento {
                                nome_na_arvore,
                                observacoes,
                                numero_documento,
                                data_elaboracao,
                            },
                        )
                        .is_err()
                    {
                        return Resposta::nova(Estado::DadosInsuficientes);
                    }
                    Resposta::redirecionar(format!(
                        "{}&atualizar_arvore=1",
                        url("arvore_visualizar", GERAR, processo, &criado.id.to_string())
                    ))
                }
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(erro) => erros_de_modelo(&erro),
            }
        }
        "GET" | "POST" => Resposta::nova(Estado::RequisicaoInvalida),
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::cancelamento_documento::aplicar;
    use iesei::documento_versoes::{DocumentoSimulado, Revisao, guardar};
    use iesei::documentos_simulados::{Tipo, registrar_tipo};
    use iesei::processos::{ProcessoSimulado, guardar as guardar_processo};
    use std::num::NonZeroU32;

    #[test]
    fn post_relacionada_recusa_documento_cancelado() {
        let mut banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cenario = "teste-relacionada";

        guardar_processo(
            &mut banco,
            &instalacao,
            cenario,
            &ProcessoSimulado {
                id: "10".into(),
                numero: "00001.000001/2026-01".into(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec!["TESTE".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        guardar(
            &mut banco,
            cenario,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: "21".into(),
                id_procedimento: "10".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: "0000101".into(),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Teste".into(),
                    unidade: "TESTE".into(),
                    modificacao: "26/11/2026".into(),
                    html_corpo: "<p>Corpo</p>".into(),
                }],
            },
        )
        .unwrap();
        registrar_tipo(
            &banco,
            &instalacao,
            cenario,
            "10",
            &Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        aplicar(&banco, &instalacao, cenario, "21", "10", "erro material").unwrap();

        let alvo = format!(
            "/sei/controlador.php?acao={GERAR}&acao_origem={GERAR}&arvore=1&id_procedimento=10&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
        );
        let corpo = "hdnIdProcedimento=10&hdnFlagDocumentoCadastro=2&rdoNivelAcesso=0&rdoTextoInicial=N&hdnIdDocumento=21&hdnIdSerie=291&txtDescricao=Relacionada";
        let resposta = responder("POST", &alvo, corpo, &banco, &instalacao, cenario);
        assert_eq!(resposta.estado, Estado::NaoEncontrado);
    }
}
