//! Diagnóstico de somente leitura para ofertas `comentario_listar` do processo.
//! Só publica nomes de cassettes e contagens; nunca imprime corpos, URLs ou hashes.
use super::acervo::{self, gravacao};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::processo_comentarios::{TelaDosComentarios, VisaoDosComentarios, ler_tela};
use crate::tela_html::{HtmlServido, arvore};
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
struct Contagem {
    arvores: usize,
    arvores_com_oferta: usize,
    arvores_oferta_escopada: usize,
    arvores_oferta_escopo_igual: usize,
    ofertas_na_barra_do_processo: usize,
    ofertas_na_barra_com_escopo: usize,
    ofertas_na_barra_com_escopo_igual: usize,
    arvores_com_indicio_acao: usize,
    arvores_com_acao_em_script: usize,
    arvores_com_padrao_nos_acoes: usize,
    outras_respostas_com_indicio_acao: usize,
    get_200: usize,
    listas_processuais: usize,
    formularios: usize,
    action_id_igual: usize,
    action_unidade_numerica: usize,
    action_unidade_igual_url: usize,
    vazias_302: usize,
    location_id_igual: usize,
    location_unidade_numerica: usize,
    location_unidade_igual_url: usize,
    cadastros_200: usize,
    cadastro_forms: usize,
    cadastro_action_id_igual: usize,
    cadastro_action_unidade_numerica: usize,
    cadastro_action_unidade_igual_url: usize,
    repetidas: usize,
    repetidas_sem_arvore: usize,
}

fn consulta(url: &str) -> Option<ConsultaDoControlador<'_>> {
    ConsultaDoControlador::ler(url.split_once('?')?.1).ok()
}

fn numero<'a>(valores: &[&'a str]) -> Option<&'a str> {
    let [valor] = valores else { return None };
    (!valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())).then_some(*valor)
}

fn processo_sem_relacao(interacao: &serde_json::Value) -> bool {
    gravacao::parametro(interacao, "id_rel_protocolo_protocolo").is_empty()
}

fn url_resposta(interacao: &serde_json::Value) -> Option<&str> {
    interacao["response"]["url"].as_str()
}

fn tem_indicio_acao_comentarios(html: &HtmlServido) -> bool {
    tem_indicio_acao_texto(html.as_str())
}

fn tem_indicio_acao_texto(texto: &str) -> bool {
    let minusculo = texto.to_ascii_lowercase();
    minusculo.contains("comentario_listar") || minusculo.contains("comentario%5flistar")
}

fn conferir_corpo(interacao: &serde_json::Value, c: &mut Contagem, cadastro: bool) {
    let bytes = gravacao::corpo(interacao);
    let mime = gravacao::mime(interacao);
    let Ok(html) = HtmlServido::do_corpo(&bytes, &mime) else {
        return;
    };
    if matches!(
        ler_tela(&html),
        Ok(TelaDosComentarios::Lista(ref lista))
            if matches!(lista.visao, VisaoDosComentarios::Processo | VisaoDosComentarios::Todos)
    ) {
        c.listas_processuais += 1;
    }
    let dom = arvore(&html);
    let id_form = if cadastro {
        "frmComentarioCadastro"
    } else {
        "frmComentarioLista"
    };
    let forms = dom.com_id(id_form).collect::<Vec<_>>();
    if forms.len() != 1 || forms[0].nome() != "form" {
        return;
    }
    if !cadastro {
        c.formularios += 1;
    }
    let Some(action) = forms[0].atributo("action") else {
        return;
    };
    let Some(action_query) = consulta(action) else {
        return;
    };
    let id_url = numero(&gravacao::parametro(interacao, "id_procedimento"));
    let id_action = action_query.unico("id_procedimento").ok();
    if id_url.is_some() && id_action == id_url {
        if cadastro {
            c.cadastro_action_id_igual += 1;
        } else {
            c.action_id_igual += 1;
        }
    }
    let unit_url = numero(&gravacao::parametro(interacao, "infra_unidade_atual"));
    let unit_action = action_query.unico("infra_unidade_atual").ok();
    if unit_action.is_some_and(|unit| !unit.is_empty() && unit.bytes().all(|b| b.is_ascii_digit()))
    {
        if cadastro {
            c.cadastro_action_unidade_numerica += 1;
        } else {
            c.action_unidade_numerica += 1;
        }
    }
    if unit_url.is_some() && unit_action == unit_url {
        if cadastro {
            c.cadastro_action_unidade_igual_url += 1;
        } else {
            c.action_unidade_igual_url += 1;
        }
    }
}

fn contar(json: &serde_json::Value, c: &mut Contagem) {
    let mut arvores_anteriores = 0usize;
    let mut vistas = HashMap::<String, usize>::new();
    for passo in gravacao::respostas(json) {
        if passo.metodo != "GET" || !processo_sem_relacao(passo.interacao) {
            continue;
        }
        if passo.status == 200
            && matches!(
                passo.operacao,
                "procedimento_visualizar" | "arvore_visualizar"
            )
        {
            arvores_anteriores += 1;
        }
        if passo.operacao == "procedimento_visualizar" {
            c.arvores += 1;
            if passo.status == 200
                && let Some(id) = numero(&gravacao::parametro(passo.interacao, "id_procedimento"))
            {
                let bytes = gravacao::corpo(passo.interacao);
                let mime = gravacao::mime(passo.interacao);
                if let Ok(html) = HtmlServido::do_corpo(&bytes, &mime) {
                    c.arvores_com_indicio_acao += usize::from(tem_indicio_acao_comentarios(&html));
                    let documento = arvore(&html);
                    c.arvores_com_acao_em_script += usize::from(
                        documento
                            .elementos("script")
                            .any(|script| tem_indicio_acao_texto(&script.texto())),
                    );
                    let minusculo = html.as_str().to_ascii_lowercase();
                    c.arvores_com_padrao_nos_acoes += usize::from(
                        minusculo.contains("nos[")
                            && minusculo.contains("acoes")
                            && tem_indicio_acao_comentarios(&html),
                    );
                    if let Some(instalacao) = gravacao::instalacao(json)
                        && let Ok(Some(oferta)) = crate::arvore_processo::ler_link_dos_comentarios(
                            &instalacao,
                            html.as_str(),
                            id,
                        )
                    {
                        c.ofertas_na_barra_do_processo += 1;
                        if let Some(query) = consulta(oferta.as_str()) {
                            let id_oferta = query.unico("id_procedimento").ok();
                            let unidade = numero(
                                query
                                    .valores("infra_unidade_atual")
                                    .collect::<Vec<_>>()
                                    .as_slice(),
                            );
                            let sistema = numero(
                                query
                                    .valores("infra_sistema")
                                    .collect::<Vec<_>>()
                                    .as_slice(),
                            );
                            if id_oferta == Some(id) && unidade.is_some() && sistema.is_some() {
                                c.ofertas_na_barra_com_escopo += 1;
                            }
                            if id_oferta == Some(id)
                                && unidade
                                    == numero(&gravacao::parametro(
                                        passo.interacao,
                                        "infra_unidade_atual",
                                    ))
                                && sistema
                                    == numero(&gravacao::parametro(
                                        passo.interacao,
                                        "infra_sistema",
                                    ))
                            {
                                c.ofertas_na_barra_com_escopo_igual += 1;
                            }
                        }
                    }
                    let links = documento
                        .elementos("a")
                        .filter_map(|no| no.atributo("href"))
                        .filter_map(|href| {
                            let consulta = href.split_once('?')?.1;
                            ConsultaDoControlador::ler(consulta)
                                .ok()
                                .filter(|consulta| {
                                    consulta.acao() == Ok(AcaoDoSei::ComentarioListar.como_na_url())
                                })
                        })
                        .collect::<Vec<_>>();
                    for consulta in links {
                        c.arvores_com_oferta += 1;
                        let id_oferta = consulta.unico("id_procedimento").ok();
                        let unidade = consulta.unico("infra_unidade_atual").ok();
                        let sistema = consulta.unico("infra_sistema").ok();
                        let num = |valor: Option<&str>| {
                            valor.is_some_and(|valor| {
                                !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
                            })
                        };
                        if id_oferta == Some(id) && num(unidade) && num(sistema) {
                            c.arvores_oferta_escopada += 1;
                        }
                        if id_oferta == Some(id)
                            && unidade
                                == numero(&gravacao::parametro(
                                    passo.interacao,
                                    "infra_unidade_atual",
                                ))
                            && sistema
                                == numero(&gravacao::parametro(passo.interacao, "infra_sistema"))
                        {
                            c.arvores_oferta_escopo_igual += 1;
                        }
                    }
                }
            }
            continue;
        }
        if passo.status == 200 && passo.operacao != "comentario_listar" {
            let bytes = gravacao::corpo(passo.interacao);
            let mime = gravacao::mime(passo.interacao);
            if let Ok(html) = HtmlServido::do_corpo(&bytes, &mime) {
                c.outras_respostas_com_indicio_acao +=
                    usize::from(tem_indicio_acao_comentarios(&html));
            }
        }
        if passo.operacao == "comentario_cadastrar" && passo.metodo == "GET" && passo.status == 200
        {
            c.cadastros_200 += 1;
            let html = gravacao::corpo(passo.interacao);
            let mime = gravacao::mime(passo.interacao);
            if let Ok(html) = HtmlServido::do_corpo(&html, &mime) {
                let dom = crate::tela_html::arvore(&html);
                let forms = dom.com_id("frmComentarioCadastro").collect::<Vec<_>>();
                if forms.len() == 1 && forms[0].nome() == "form" {
                    c.cadastro_forms += 1;
                }
            }
            conferir_corpo(passo.interacao, c, true);
            continue;
        }
        if passo.operacao != "comentario_listar" {
            continue;
        }
        match passo.status {
            200 => {
                c.get_200 += 1;
                if let Some(url) = url_resposta(passo.interacao)
                    && let Some(anterior) = vistas.insert(url.to_owned(), arvores_anteriores)
                {
                    c.repetidas += 1;
                    c.repetidas_sem_arvore += usize::from(anterior == arvores_anteriores);
                }
                conferir_corpo(passo.interacao, c, false);
            }
            302 => {
                c.vazias_302 += 1;
                let (Some(location), Some(id)) = (
                    gravacao::localizacao(passo.interacao),
                    numero(&gravacao::parametro(passo.interacao, "id_procedimento")),
                ) else {
                    continue;
                };
                if let Some(query) = consulta(location) {
                    if query.acao() == Ok(AcaoDoSei::ComentarioCadastrar.como_na_url())
                        && query.unico("id_procedimento").ok() == Some(id)
                    {
                        c.location_id_igual += 1;
                    }
                    if query.unico("infra_unidade_atual").is_ok_and(|unit| {
                        !unit.is_empty() && unit.bytes().all(|b| b.is_ascii_digit())
                    }) {
                        c.location_unidade_numerica += 1;
                    }
                    if query.unico("infra_unidade_atual").ok()
                        == numero(&gravacao::parametro(passo.interacao, "infra_unidade_atual"))
                    {
                        c.location_unidade_igual_url += 1;
                    }
                }
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "requer ZIPs originais verificados em IES_ACERVO_CACHE"]
fn replay_audita_identidade_e_unidade_do_gerenciador_comentarios_processo() {
    let mut totais = BTreeMap::<(String, String), Contagem>::new();
    let cassettes = acervo::percorrer(
        &[
            "procedimento_visualizar",
            "comentario_listar",
            "comentario_cadastrar",
        ],
        |nome, instalacao, json| {
            contar(
                json,
                totais
                    .entry((nome.to_owned(), instalacao.to_owned()))
                    .or_default(),
            );
        },
    );
    println!("cassettes verificadas: {cassettes}");
    println!(
        "cassette | instalação | árvore | oferta em âncora | escopo na âncora | âncora igual ao Controle | oferta extraída de Nos[i].acoes | oferta de barra com escopo | oferta de barra igual ao Controle | árvore com token de ação | token em script | padrão Nos[i].acoes | outra resposta com token de ação | GET 200 | lista processual | form | id igual | unidade numérica | unidade igual | vazia 302 | Location id igual | Location unidade numérica | Location unidade igual | cadastro GET | cadastro form | cadastro action ID igual | cadastro action unidade numérica | cadastro action unidade igual | URL repetida | repetida sem árvore"
    );
    for ((nome, instalacao), c) in totais {
        println!(
            "{nome} | {instalacao} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            c.arvores,
            c.arvores_com_oferta,
            c.arvores_oferta_escopada,
            c.arvores_oferta_escopo_igual,
            c.ofertas_na_barra_do_processo,
            c.ofertas_na_barra_com_escopo,
            c.ofertas_na_barra_com_escopo_igual,
            c.arvores_com_indicio_acao,
            c.arvores_com_acao_em_script,
            c.arvores_com_padrao_nos_acoes,
            c.outras_respostas_com_indicio_acao,
            c.get_200,
            c.listas_processuais,
            c.formularios,
            c.action_id_igual,
            c.action_unidade_numerica,
            c.action_unidade_igual_url,
            c.vazias_302,
            c.location_id_igual,
            c.location_unidade_numerica,
            c.location_unidade_igual_url,
            c.cadastros_200,
            c.cadastro_forms,
            c.cadastro_action_id_igual,
            c.cadastro_action_unidade_numerica,
            c.cadastro_action_unidade_igual_url,
            c.repetidas,
            c.repetidas_sem_arvore
        );
    }
}
