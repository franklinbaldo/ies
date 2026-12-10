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
    get_200: usize,
    listas_processuais: usize,
    formularios: usize,
    action_id_igual: usize,
    action_unidade_numerica: usize,
    action_unidade_igual_url: usize,
    vazias_302: usize,
    location_id_igual: usize,
    location_unidade_numerica: usize,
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

fn conferir_corpo(interacao: &serde_json::Value, c: &mut Contagem) {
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
    let forms = dom.com_id("frmComentarioLista").collect::<Vec<_>>();
    if forms.len() != 1 || forms[0].nome() != "form" {
        return;
    }
    c.formularios += 1;
    let (Some(action), Some(request_url)) = (forms[0].atributo("action"), url_resposta(interacao))
    else {
        return;
    };
    let Some(action_query) = consulta(action) else {
        return;
    };
    let id_url = numero(&gravacao::parametro(interacao, "id_procedimento"));
    let id_action = action_query.unico("id_procedimento").ok();
    if id_url.is_some() && id_action == id_url {
        c.action_id_igual += 1;
    }
    let unit_url = numero(&gravacao::parametro(interacao, "infra_unidade_atual"));
    let unit_action = action_query.unico("infra_unidade_atual").ok();
    if unit_action.is_some_and(|unit| !unit.is_empty() && unit.bytes().all(|b| b.is_ascii_digit()))
    {
        c.action_unidade_numerica += 1;
    }
    if unit_url.is_some() && unit_action == unit_url {
        c.action_unidade_igual_url += 1;
    }
}

fn contar(json: &serde_json::Value, c: &mut Contagem) {
    let mut arvore = 0usize;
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
            arvore += 1;
        }
        if passo.operacao != "comentario_listar" {
            continue;
        }
        match passo.status {
            200 => {
                c.get_200 += 1;
                if let Some(url) = url_resposta(passo.interacao) {
                    if let Some(anterior) = vistas.insert(url.to_owned(), arvore) {
                        c.repetidas += 1;
                        c.repetidas_sem_arvore += usize::from(anterior == arvore);
                    }
                }
                conferir_corpo(passo.interacao, c);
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
    let cassettes = acervo::percorrer(&["comentario_listar"], |nome, instalacao, json| {
        contar(
            json,
            totais
                .entry((nome.to_owned(), instalacao.to_owned()))
                .or_default(),
        );
    });
    println!("cassettes verificadas: {cassettes}");
    println!(
        "cassette | instalação | GET 200 | lista processual | form | id igual | unidade numérica | unidade igual | vazia 302 | Location id igual | Location unidade numérica | URL repetida | repetida sem árvore"
    );
    for ((nome, instalacao), c) in totais {
        println!(
            "{nome} | {instalacao} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            c.get_200,
            c.listas_processuais,
            c.formularios,
            c.action_id_igual,
            c.action_unidade_numerica,
            c.action_unidade_igual_url,
            c.vazias_302,
            c.location_id_igual,
            c.location_unidade_numerica,
            c.repetidas,
            c.repetidas_sem_arvore
        );
    }
}
