//! Edição de interessados, destinatários, assuntos e remetente no cadastro de documento.
use super::super::{ItemCadastroDocumento, PropriedadesLidas};
use super::edicao::normalizar_espacos;
use crate::formulario_web::{TelaServida, valor_da_lupa};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::visao_do_controle::EnvioHttps;
use anyhow::{Context, bail, ensure};
use serde_json::{Map, Value, json};

mod ajax;
use ajax::{
    resolver_assunto, resolver_contato, url_autocomplete_declarada, verificar_remetente_editavel,
    verificar_visibilidade_e_select,
};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, clap::Args)]
pub(crate) struct AlterarParticipantesArgs {
    /// Interessado a incluir (nome exato via autocomplete).
    #[arg(long, alias = "incluir-interessado", value_name = "CONTATO")]
    pub(crate) interessado: Vec<String>,
    /// Interessado a retirar (ID lexical ou rótulo exato).
    #[arg(long, value_name = "CONTATO")]
    pub(crate) retirar_interessado: Vec<String>,
    /// Destinatário a incluir (nome exato via autocomplete).
    #[arg(long, alias = "incluir-destinatario", value_name = "CONTATO")]
    pub(crate) destinatario: Vec<String>,
    /// Destinatário a retirar (ID lexical ou rótulo exato).
    #[arg(long, value_name = "CONTATO")]
    pub(crate) retirar_destinatario: Vec<String>,
    /// Assunto a incluir (código ou rótulo exato via autocomplete).
    #[arg(long, alias = "incluir-assunto", value_name = "ASSUNTO")]
    pub(crate) assunto: Vec<String>,
    /// Assunto a retirar (ID lexical, código ou rótulo exato).
    #[arg(long, value_name = "ASSUNTO")]
    pub(crate) retirar_assunto: Vec<String>,
    /// Remetente do documento externo (nome exato; "" limpa).
    #[arg(long, value_name = "CONTATO")]
    pub(crate) remetente: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct PedidoParticipantes<'a> {
    pub(super) incluir_interessados: &'a [String],
    pub(super) retirar_interessados: &'a [String],
    pub(super) incluir_destinatarios: &'a [String],
    pub(super) retirar_destinatarios: &'a [String],
    pub(super) incluir_assuntos: &'a [String],
    pub(super) retirar_assuntos: &'a [String],
    pub(super) remetente: Option<&'a str>,
}

impl<'a> PedidoParticipantes<'a> {
    pub(super) fn de_args(args: &'a AlterarParticipantesArgs) -> anyhow::Result<Self> {
        let validar = |lista: &[String], erro: &str| -> anyhow::Result<()> {
            for item in lista {
                ensure!(
                    !item.trim().is_empty() && !item.chars().any(char::is_control),
                    "{erro}"
                );
            }
            Ok(())
        };
        validar(&args.interessado, "InteressadoDeDocumentoInvalido")?;
        validar(&args.retirar_interessado, "InteressadoDeDocumentoInvalido")?;
        validar(&args.destinatario, "DestinatarioDeDocumentoInvalido")?;
        validar(
            &args.retirar_destinatario,
            "DestinatarioDeDocumentoInvalido",
        )?;
        validar(&args.assunto, "AssuntoDeDocumentoInvalido")?;
        validar(&args.retirar_assunto, "AssuntoDeDocumentoInvalido")?;
        if let Some(rem) = &args.remetente {
            ensure!(
                !rem.chars().any(char::is_control),
                "RemetenteDeDocumentoInvalido"
            );
        }
        Ok(Self {
            incluir_interessados: &args.interessado,
            retirar_interessados: &args.retirar_interessado,
            incluir_destinatarios: &args.destinatario,
            retirar_destinatarios: &args.retirar_destinatario,
            incluir_assuntos: &args.assunto,
            retirar_assuntos: &args.retirar_assunto,
            remetente: args.remetente.as_deref(),
        })
    }

    pub(super) fn mudou_interessados(&self) -> bool {
        !self.incluir_interessados.is_empty() || !self.retirar_interessados.is_empty()
    }

    pub(super) fn mudou_destinatarios(&self) -> bool {
        !self.incluir_destinatarios.is_empty() || !self.retirar_destinatarios.is_empty()
    }

    pub(super) fn mudou_assuntos(&self) -> bool {
        !self.incluir_assuntos.is_empty() || !self.retirar_assuntos.is_empty()
    }

    pub(super) fn tem_pedido(&self) -> bool {
        self.mudou_interessados()
            || self.mudou_destinatarios()
            || self.mudou_assuntos()
            || self.remetente.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct PlanoParticipantes {
    pub(super) interessados: Option<Vec<ItemCadastroDocumento>>,
    pub(super) destinatarios: Option<Vec<ItemCadastroDocumento>>,
    pub(super) assuntos: Option<Vec<ItemCadastroDocumento>>,
    pub(super) remetente: Option<Option<ItemCadastroDocumento>>,
    pub(super) alterar: bool,
}

impl PlanoParticipantes {
    pub(super) fn resumo_curto(&self) -> Option<String> {
        if let Some(rem) = &self.remetente {
            return Some(
                rem.as_ref()
                    .map_or_else(|| "remetente (limpo)".to_owned(), |r| r.rotulo.clone()),
            );
        }
        if let Some(lista) = [&self.assuntos, &self.interessados, &self.destinatarios]
            .into_iter()
            .flatten()
            .next()
        {
            if let Some(ultimo) = lista.last() {
                return Some(ultimo.rotulo.clone());
            }
            return Some("(lista limpa)".to_owned());
        }
        None
    }
}

fn norm(texto: &str) -> String {
    normalizar_espacos(texto).to_lowercase()
}

fn codigo_do_assunto(rotulo: &str) -> Option<&str> {
    rotulo.split_once(" - ").map(|(c, _)| c.trim())
}

fn encontrar_para_retirar<'a>(
    lista: &'a [ItemCadastroDocumento],
    alvo: &str,
    eh_assunto: bool,
    erro_ambiguo: &str,
) -> anyhow::Result<Option<&'a str>> {
    if let Some(exato_id) = lista.iter().find(|item| item.id == alvo) {
        return Ok(Some(exato_id.id.as_str()));
    }
    let alvo_norm = norm(alvo);
    let matches: Vec<_> = lista
        .iter()
        .filter(|item| {
            norm(&item.rotulo) == alvo_norm
                || (eh_assunto && codigo_do_assunto(&item.rotulo) == Some(alvo.trim()))
        })
        .collect();
    match matches.as_slice() {
        [] => Ok(None),
        [unico] => Ok(Some(unico.id.as_str())),
        _ => bail!("{erro_ambiguo}"),
    }
}

fn encontrar_existente<'a>(
    lista: &'a [ItemCadastroDocumento],
    pedido: &str,
    eh_assunto: bool,
    erro_ambiguo: &str,
) -> anyhow::Result<Option<&'a ItemCadastroDocumento>> {
    let ped_norm = norm(pedido);
    let matches: Vec<_> = lista
        .iter()
        .filter(|item| {
            norm(&item.rotulo) == ped_norm
                || (eh_assunto && codigo_do_assunto(&item.rotulo) == Some(pedido.trim()))
        })
        .collect();
    match matches.as_slice() {
        [] => Ok(None),
        [unico] => Ok(Some(unico)),
        _ => bail!("{erro_ambiguo}"),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Resolve adições e retiradas para interessados, destinatários ou assuntos de forma uniforme"
)]
fn planejar_lista(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    antes: &[ItemCadastroDocumento],
    incluir: &[String],
    retirar: &[String],
    (eh_assunto, hdn_ac, txt_ac): (bool, &str, &str),
    (erro_ambiguo, erro_sem_edicao): (&str, &'static str),
    iniciar_consulta: &mut dyn FnMut(&HtmlServido) -> anyhow::Result<()>,
) -> anyhow::Result<Vec<ItemCadastroDocumento>> {
    let mut retirar_ids = Vec::new();
    for alvo in retirar {
        if let Some(id) = encontrar_para_retirar(antes, alvo, eh_assunto, erro_ambiguo)? {
            retirar_ids.push(id.to_owned());
        }
    }
    let mut resultado: Vec<ItemCadastroDocumento> = antes
        .iter()
        .filter(|item| !retirar_ids.iter().any(|r| r == &item.id))
        .cloned()
        .collect();
    if !incluir.is_empty() {
        let mut pendentes = Vec::new();
        for ped in incluir {
            if let Some(ja) = encontrar_existente(&resultado, ped, eh_assunto, erro_ambiguo)? {
                let _ = ja;
                continue;
            }
            pendentes.push(ped);
        }
        if !pendentes.is_empty() {
            iniciar_consulta(tela.html)?;
            let url =
                url_autocomplete_declarada(tela.html, hdn_ac, txt_ac).context(erro_sem_edicao)?;
            for ped in pendentes {
                let resolvido = if eh_assunto {
                    resolver_assunto(rede, instalacao, tela, cookie, &url, ped)?
                } else {
                    resolver_contato(rede, instalacao, tela, cookie, &url, ped)?
                };
                if !resultado.iter().any(|item| item.id == resolvido.id) {
                    resultado.push(resolvido);
                }
            }
        }
    }
    Ok(resultado)
}

#[expect(
    clippy::too_many_arguments,
    reason = "Recebe ação da tela, transporte e estado prévio do formulário para validar e preparar alterações"
)]
pub(super) fn preparar(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    acao: crate::acao_do_sei::AcaoDoSei,
    tela: &TelaServida<'_>,
    cookie: &str,
    (documento, processo): (&str, &str),
    antes: &PropriedadesLidas,
    pedido: &PedidoParticipantes<'_>,
) -> anyhow::Result<PlanoParticipantes> {
    if !pedido.tem_pedido() {
        return Ok(PlanoParticipantes::default());
    }
    let dom = arvore(tela.html);
    let form = super::cadastro_do_documento(&dom, documento, processo)?;
    let mut plano = PlanoParticipantes::default();

    if pedido.mudou_interessados() {
        verificar_visibilidade_e_select(
            tela.html,
            form,
            "divInteressados",
            "selInteressados",
            "hdnInteressados",
            true,
            "InteressadosSemEdicao",
        )?;
        let novos = planejar_lista(
            rede,
            instalacao,
            tela,
            cookie,
            &antes.interessados,
            pedido.incluir_interessados,
            pedido.retirar_interessados,
            (false, "hdnIdInteressado", "txtInteressado"),
            ("InteressadoAmbiguo", "InteressadosSemEdicao"),
            &mut |html| {
                let d = arvore(html);
                let f = super::cadastro_do_documento(&d, documento, processo)?;
                ensure!(
                    f.elementos("input")
                        .any(|n| n.atributo("name") == Some("txtInteressado")
                            && !n.presente("disabled")),
                    "InteressadosSemEdicao"
                );
                Ok(())
            },
        )?;
        if novos != antes.interessados {
            plano.alterar = true;
        }
        plano.interessados = Some(novos);
    }

    if pedido.mudou_destinatarios() {
        ensure!(
            acao == crate::acao_do_sei::AcaoDoSei::DocumentoAlterar,
            "DestinatariosSemEdicao"
        );
        verificar_visibilidade_e_select(
            tela.html,
            form,
            "divDestinatarios",
            "selDestinatarios",
            "hdnDestinatarios",
            false,
            "DestinatariosSemEdicao",
        )?;
        let novos = planejar_lista(
            rede,
            instalacao,
            tela,
            cookie,
            &antes.destinatarios,
            pedido.incluir_destinatarios,
            pedido.retirar_destinatarios,
            (false, "hdnIdDestinatario", "txtDestinatario"),
            ("DestinatarioAmbiguo", "DestinatariosSemEdicao"),
            &mut |html| {
                let d = arvore(html);
                let f = super::cadastro_do_documento(&d, documento, processo)?;
                ensure!(
                    f.elementos("input")
                        .any(|n| n.atributo("name") == Some("txtDestinatario")
                            && !n.presente("disabled")),
                    "DestinatariosSemEdicao"
                );
                Ok(())
            },
        )?;
        if novos != antes.destinatarios {
            plano.alterar = true;
        }
        plano.destinatarios = Some(novos);
    }

    if pedido.mudou_assuntos() {
        verificar_visibilidade_e_select(
            tela.html,
            form,
            "divAssuntos",
            "selAssuntos",
            "hdnAssuntos",
            true,
            "AssuntosSemEdicao",
        )?;
        let novos = planejar_lista(
            rede,
            instalacao,
            tela,
            cookie,
            &antes.assuntos,
            pedido.incluir_assuntos,
            pedido.retirar_assuntos,
            (true, "hdnIdAssunto", "txtAssunto"),
            ("AssuntoAmbiguo", "AssuntosSemEdicao"),
            &mut |html| {
                let d = arvore(html);
                let f = super::cadastro_do_documento(&d, documento, processo)?;
                ensure!(
                    f.elementos("input").any(
                        |n| n.atributo("name") == Some("txtAssunto") && !n.presente("disabled")
                    ),
                    "AssuntosSemEdicao"
                );
                Ok(())
            },
        )?;
        if novos != antes.assuntos {
            plano.alterar = true;
        }
        plano.assuntos = Some(novos);
    }

    if let Some(rem) = pedido.remetente {
        verificar_remetente_editavel(acao, tela.html, form)?;
        let alvo = if rem.trim().is_empty() {
            None
        } else if let Some(atual) = &antes.remetente
            && norm(&atual.rotulo) == norm(rem)
            && !atual.id.is_empty()
        {
            Some(atual.clone())
        } else {
            let url = url_autocomplete_declarada(tela.html, "hdnIdRemetente", "txtRemetente")
                .context("RemetenteSemEdicao")?;
            Some(resolver_contato(rede, instalacao, tela, cookie, &url, rem)?)
        };
        let mudou = match (&antes.remetente, &alvo) {
            (None, None) => false,
            (Some(a), Some(b)) => a.id != b.id || norm(&a.rotulo) != norm(&b.rotulo),
            _ => true,
        };
        if mudou {
            plano.alterar = true;
        }
        plano.remetente = Some(alvo);
    }

    Ok(plano)
}

fn pares_do_select_dom(form: Elemento<'_>, select_id: &str) -> Vec<(String, String)> {
    form.com_id(select_id)
        .next()
        .map(|sel| {
            sel.elementos("option")
                .filter_map(|op| {
                    let id = op
                        .atributo("value")
                        .filter(|v| !v.is_empty() && *v != "null")?;
                    Some((id.to_owned(), op.texto()))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn aplicar_no_formulario(
    form: Elemento<'_>,
    campos: &mut Vec<(String, String)>,
    plano: &PlanoParticipantes,
) {
    let lupas = [
        ("selInteressados", "hdnInteressados", &plano.interessados),
        ("selDestinatarios", "hdnDestinatarios", &plano.destinatarios),
        ("selAssuntos", "hdnAssuntos", &plano.assuntos),
    ];
    for (select_id, oculto_name, alvo) in lupas {
        let tem_oculto = form
            .elementos("input")
            .any(|n| n.atributo("name") == Some(oculto_name));
        if !tem_oculto {
            continue;
        }
        let dom_pares = pares_do_select_dom(form, select_id);
        let pares: Vec<(String, String)> = match alvo {
            Some(novos) => novos
                .iter()
                .map(|item| {
                    let texto_dom = dom_pares
                        .iter()
                        .find(|(id, _)| id == &item.id)
                        .map_or_else(|| item.rotulo.clone(), |(_, t)| t.clone());
                    (item.id.clone(), texto_dom)
                })
                .collect(),
            None => dom_pares,
        };
        if alvo.is_some() || !pares.is_empty() {
            campos.retain(|(n, _)| n != oculto_name && n != select_id);
            let valor = valor_da_lupa(pares.iter().map(|(id, rot)| (id.as_str(), rot.as_str())));
            campos.push((oculto_name.to_owned(), valor));
        }
    }
    if let Some(rem) = &plano.remetente {
        campos.retain(|(n, _)| n != "txtRemetente" && n != "hdnIdRemetente");
        match rem {
            Some(item) => {
                campos.push(("txtRemetente".to_owned(), item.rotulo.clone()));
                campos.push(("hdnIdRemetente".to_owned(), item.id.clone()));
            }
            None => {
                campos.push(("txtRemetente".to_owned(), String::new()));
                campos.push(("hdnIdRemetente".to_owned(), String::new()));
            }
        }
    }
}

pub(super) fn aplicar_esperado_na_releitura(
    antes: &mut PropriedadesLidas,
    plano: &PlanoParticipantes,
) {
    let normalizar_lista = |lista: &[ItemCadastroDocumento]| -> Vec<ItemCadastroDocumento> {
        lista
            .iter()
            .map(|item| ItemCadastroDocumento {
                id: item.id.clone(),
                rotulo: normalizar_espacos(&item.rotulo),
            })
            .collect()
    };
    if let Some(novos) = &plano.interessados {
        antes.interessados = normalizar_lista(novos);
    }
    if let Some(novos) = &plano.destinatarios {
        antes.destinatarios = normalizar_lista(novos);
    }
    if let Some(novos) = &plano.assuntos {
        antes.assuntos = normalizar_lista(novos);
    }
    if let Some(rem) = &plano.remetente {
        antes.remetente = rem.as_ref().map(|item| ItemCadastroDocumento {
            id: item.id.clone(),
            rotulo: normalizar_espacos(&item.rotulo),
        });
    }
}

pub(super) fn montar_json(
    mapa: &mut Map<String, Value>,
    antes: &PropriedadesLidas,
    plano: &PlanoParticipantes,
) {
    if let Some(novos) = &plano.interessados {
        mapa.insert("interessados_anterior".into(), json!(antes.interessados));
        mapa.insert("interessados".into(), json!(novos));
    }
    if let Some(novos) = &plano.destinatarios {
        mapa.insert("destinatarios_anterior".into(), json!(antes.destinatarios));
        mapa.insert("destinatarios".into(), json!(novos));
    }
    if let Some(novos) = &plano.assuntos {
        mapa.insert("assuntos_anterior".into(), json!(antes.assuntos));
        mapa.insert("assuntos".into(), json!(novos));
    }
    if let Some(rem) = &plano.remetente {
        mapa.insert("remetente_anterior".into(), json!(antes.remetente));
        mapa.insert("remetente".into(), json!(rem));
    }
}
