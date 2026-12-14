//! Simulador sintético de escrita de Favoritos (`protocolo_modelo_gerenciar/cadastrar/alterar/excluir`).
use super::grupos::url_acao;
use super::{ALTERAR, CADASTRAR, EXCLUIR, GERENCIAR, LISTAR};
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::favoritos::{self, FavoritoSimulado};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

fn redirecionar(destino: &str) -> Resposta {
    let mut resposta = Resposta::nova(Estado::Redirecionamento);
    resposta.localizacao = Some(destino.to_owned());
    resposta
}

fn resolver_protocolo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_protocolo: &str,
) -> Option<(String, String)> {
    if let Ok(Some(proc_sim)) = iesei::processos::ler(banco, instalacao, cenario, id_protocolo) {
        let tipo = iesei::criacao_processo::ler_criado(banco, instalacao, cenario, id_protocolo)
            .ok()
            .flatten()
            .map_or_else(|| "Processo simulado".to_owned(), |c| c.tipo);
        return Some((proc_sim.numero, tipo));
    }
    if let Ok(Some(doc_sim)) =
        iesei::documento_versoes::ler(banco, instalacao, cenario, id_protocolo)
    {
        return Some((doc_sim.numero, doc_sim.tipo));
    }
    None
}

fn formulario_favorito(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id_protocolo: &str,
    favorito: Option<&FavoritoSimulado>,
) -> Resposta {
    let Ok(grupos) = favoritos::listar_grupos(banco, instalacao, cenario, unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let (acao, tipo_pagina, botao, id_fav, desc, grupo_atual) = favorito.map_or(
        (CADASTRAR, "2", "sbmCadastrarProtocoloModelo", "", "", ""),
        |f| {
            (
                ALTERAR,
                "1",
                "sbmAlterarProtocoloModelo",
                f.id.as_str(),
                f.descricao.as_str(),
                f.grupo.as_str(),
            )
        },
    );
    let mut opcoes = String::from(if grupo_atual.is_empty() {
        "<option value='null' selected='selected'>&nbsp;</option>"
    } else {
        "<option value='null'>&nbsp;</option>"
    });
    for g in &grupos {
        let sel = if g.nome == grupo_atual {
            " selected='selected'"
        } else {
            ""
        };
        write!(
            opcoes,
            "<option value='{}'{sel}>{}</option>",
            escapar(&g.id),
            escapar(&g.nome)
        )
        .expect("formatação String");
    }
    let extra = if favorito.is_some() {
        format!("acao_origem={ALTERAR}&")
    } else {
        format!("acao_origem={CADASTRAR}&arvore=1&id_protocolo={id_protocolo}&")
    };
    let action = escapar(&url_acao(acao, &extra));
    let cabecalho_unidade = if favorito.is_some() {
        format!("<a id='lnkInfraUnidade'>{}</a>", escapar(unidade))
    } else {
        String::new()
    };
    Resposta::html(format!(
        "<html><body>{cabecalho_unidade}\
         <form id='frmProtocoloModeloCadastro' method='post' action='{action}'>\
         <input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='{tipo_pagina}'>\
         <input type='hidden' id='hdnIdProtocoloModelo' name='hdnIdProtocoloModelo' value='{}'>\
         <input type='hidden' id='hdnIdProtocolo' name='hdnIdProtocolo' value='{}'>\
         <select id='selGrupoProtocoloModelo' name='selGrupoProtocoloModelo'>{opcoes}</select>\
         <textarea id='txaDescricao' name='txaDescricao'>{}</textarea>\
         <button type='submit' name='{botao}' value='Salvar'>Salvar</button>\
         </form></body></html>",
        escapar(id_fav),
        escapar(id_protocolo),
        escapar(desc),
    ))
}

fn resolver_grupo_escolhido(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    valor: &str,
) -> Option<String> {
    if valor == "null" || valor.is_empty() {
        return Some(String::new());
    }
    let grupos = favoritos::listar_grupos(banco, instalacao, cenario, unidade).ok()?;
    grupos.into_iter().find(|g| g.id == valor).map(|g| g.nome)
}

fn descricao_valida(texto: &str) -> Option<String> {
    let limpo = texto.trim();
    if limpo.encode_utf16().count() > 1000 {
        return None;
    }
    Some(limpo.to_owned())
}

pub(super) fn responder_escrita(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match parametro_unico(alvo, "acao") {
        Some(GERENCIAR) => {
            if metodo != "GET" {
                return Resposta::nova(Estado::MetodoNaoPermitido);
            }
            let Some(id_protocolo) = parametro_unico(alvo, "id_protocolo")
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if resolver_protocolo(banco, instalacao, cenario, id_protocolo).is_none() {
                return Resposta::nova(Estado::NaoEncontrado);
            }
            redirecionar(&url_acao(
                CADASTRAR,
                &format!(
                    "acao_origem={GERENCIAR}&acao_retorno={GERENCIAR}&arvore=1&id_protocolo={id_protocolo}&"
                ),
            ))
        }
        Some(CADASTRAR) => {
            if metodo == "GET" {
                let Some(id_protocolo) = parametro_unico(alvo, "id_protocolo")
                    .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                if resolver_protocolo(banco, instalacao, cenario, id_protocolo).is_none() {
                    return Resposta::nova(Estado::NaoEncontrado);
                }
                return formulario_favorito(
                    banco,
                    instalacao,
                    cenario,
                    unidade,
                    id_protocolo,
                    None,
                );
            }
            if metodo != "POST" {
                return Resposta::nova(Estado::MetodoNaoPermitido);
            }
            let Some(campos) = pares(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if campo_unico(&campos, "hdnInfraTipoPagina") != Some("2")
                || campo_unico(&campos, "hdnIdProtocoloModelo") != Some("")
                || campo_unico(&campos, "sbmCadastrarProtocoloModelo") != Some("Salvar")
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            let Some(id_protocolo) = campo_unico(&campos, "hdnIdProtocolo")
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Some((protocolo, tipo)) =
                resolver_protocolo(banco, instalacao, cenario, id_protocolo)
            else {
                return Resposta::nova(Estado::NaoEncontrado);
            };
            let Some(grupo_valor) = campo_unico(&campos, "selGrupoProtocoloModelo") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Some(grupo) =
                resolver_grupo_escolhido(banco, instalacao, cenario, unidade, grupo_valor)
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Some(desc) = campo_unico(&campos, "txaDescricao")
                .and_then(decodificar_formulario)
                .and_then(|v| descricao_valida(&v))
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Ok(criado) = favoritos::criar(
                banco,
                instalacao,
                cenario,
                unidade,
                &protocolo,
                &tipo,
                "USUARIO",
                "14/12/2026",
                &desc,
                &grupo,
            ) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            redirecionar(&format!(
                "{}#ID-{}",
                url_acao(
                    GERENCIAR,
                    &format!("acao_origem={CADASTRAR}&id_protocolo={id_protocolo}&arvore=1&")
                ),
                criado.id
            ))
        }
        Some(ALTERAR) => match metodo {
            "GET" => {
                let Some(id_fav) = parametro_unico(alvo, "id_protocolo_modelo") else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Ok(Some(fav)) = favoritos::obter(banco, instalacao, cenario, unidade, id_fav)
                else {
                    return Resposta::nova(Estado::NaoEncontrado);
                };
                formulario_favorito(banco, instalacao, cenario, unidade, &fav.id, Some(&fav))
            }
            "POST" => {
                let Some(campos) = pares(corpo) else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Some(id_fav) = campo_unico(&campos, "hdnIdProtocoloModelo")
                    .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                if campo_unico(&campos, "hdnInfraTipoPagina") != Some("1")
                    || campo_unico(&campos, "hdnIdProtocolo").is_none()
                    || campo_unico(&campos, "sbmAlterarProtocoloModelo") != Some("Salvar")
                {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                }
                let Some(grupo_valor) = campo_unico(&campos, "selGrupoProtocoloModelo") else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Some(grupo) =
                    resolver_grupo_escolhido(banco, instalacao, cenario, unidade, grupo_valor)
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Some(desc) = campo_unico(&campos, "txaDescricao")
                    .and_then(decodificar_formulario)
                    .and_then(|v| descricao_valida(&v))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                match favoritos::alterar(banco, instalacao, cenario, unidade, id_fav, &desc, &grupo)
                {
                    Ok(true) => redirecionar(&format!(
                        "{}#ID-{id_fav}",
                        url_acao(LISTAR, &format!("acao_origem={ALTERAR}&"))
                    )),
                    Ok(false) => Resposta::nova(Estado::NaoEncontrado),
                    Err(_) => Resposta::nova(Estado::DadosInsuficientes),
                }
            }
            _ => Resposta::nova(Estado::MetodoNaoPermitido),
        },
        Some(EXCLUIR) => {
            if metodo != "POST" {
                return Resposta::nova(Estado::MetodoNaoPermitido);
            }
            let Some(campos) = pares(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let unico = campo_unico(&campos, "hdnInfraItemId").unwrap_or_default();
            let multiplos = campo_unico(&campos, "hdnInfraItensSelecionados").unwrap_or_default();
            let mut ids = Vec::new();
            if !unico.is_empty() {
                ids.push(unico);
            }
            for item in multiplos.split(',').filter(|s| !s.is_empty()) {
                if !ids.contains(&item) {
                    ids.push(item);
                }
            }
            if ids.is_empty() || !ids.iter().all(|id| id.bytes().all(|b| b.is_ascii_digit())) {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            for id in ids {
                match favoritos::excluir(banco, instalacao, cenario, unidade, id) {
                    Ok(true) => {}
                    Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
                    Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                }
            }
            redirecionar(&url_acao(LISTAR, &format!("acao_origem={EXCLUIR}&")))
        }
        _ => Resposta::nova(Estado::NaoEncontrado),
    }
}
