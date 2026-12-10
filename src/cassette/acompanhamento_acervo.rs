//! Auditoria agregada das URLs de acompanhamento nas cassettes originais.
//! Não imprime URLs, hashes, IDs de processo, nomes nem siglas.
use super::acervo::gravacao;
use super::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::consulta_do_controlador::ConsultaDoControlador;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

#[derive(Default)]
struct Medicao {
    gerenciar_200: usize,
    gerenciar_302: usize,
    url_assinada: usize,
    repetida_sem_arvore: usize,
    id_unidade_na_lista_200: usize,
    id_unidade_no_formulario_200: usize,
    action_gerenciar_no_formulario_200: usize,
    id_unidade_no_302: usize,
    controle_com_sigla: usize,
    gerenciar_com_sigla: usize,
}

fn decimal(v: &str) -> bool {
    !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())
}

fn consulta(url: &str) -> Option<ConsultaDoControlador<'_>> {
    url.split_once('?')
        .and_then(|(_, q)| ConsultaDoControlador::ler(q).ok())
}

fn id_e_unidade(url: &str) -> Option<(String, String)> {
    let q = consulta(url)?;
    if !q.sem_chaves_repetidas()
        || q.unico("id_procedimento").is_err()
        || q.unico("infra_unidade_atual").is_err()
        || !decimal(q.unico("id_procedimento").ok()?)
        || !decimal(q.unico("infra_unidade_atual").ok()?)
    {
        return None;
    }
    Some((
        q.unico("id_procedimento").ok()?.to_owned(),
        q.unico("infra_unidade_atual").ok()?.to_owned(),
    ))
}

fn tem_assinatura(url: &str) -> bool {
    consulta(url).is_some_and(|q| {
        q.sem_chaves_repetidas()
            && q.unico("infra_hash")
                .is_ok_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
    })
}

fn url_de_gerenciar_assinada(url: &str) -> bool {
    consulta(url).is_some_and(|q| {
        q.sem_chaves_repetidas()
            && q.acao() == Ok("acompanhamento_gerenciar")
            && id_e_unidade(url).is_some()
            && tem_assinatura(url)
    })
}

fn sigla_controle(json: &serde_json::Value) -> Option<String> {
    gravacao::respostas(json)
        .into_iter()
        .find(|r| r.operacao == "procedimento_controlar" && r.status == 200)
        .and_then(|r| html_da_resposta(r.interacao).ok())
        .and_then(|html| crate::tela_html::HtmlServido::novo(html).ok())
        .and_then(|html| {
            let dom = crate::tela_html::arvore(&html);
            dom.elementos("a")
                .into_iter()
                .find(|a| a.atributo("id") == Some("lnkInfraUnidade"))
                .map(|a| a.texto().split_whitespace().collect::<Vec<_>>().join(" "))
        })
        .filter(|s| !s.is_empty())
}

fn auditar(json: &serde_json::Value, medicao: &mut Medicao) {
    let sigla = sigla_controle(json);
    let mut arvores = 0usize;
    let mut urls = HashMap::<String, usize>::new();
    for r in gravacao::respostas(json) {
        if r.metodo == "GET"
            && matches!(r.operacao, "procedimento_visualizar" | "arvore_visualizar")
        {
            arvores += 1;
        }
        if r.metodo != "GET" || r.operacao != "acompanhamento_gerenciar" {
            continue;
        }
        if r.status == 200 {
            medicao.gerenciar_200 += 1;
            if let Some(url) = r.interacao["response"]["url"].as_str()
                && url_de_gerenciar_assinada(url)
            {
                medicao.url_assinada += 1;
                if let Some(anterior) = urls.insert(url.to_owned(), arvores)
                    && anterior == arvores
                {
                    medicao.repetida_sem_arvore += 1;
                }
            }
            if let Ok(html) = html_da_resposta(r.interacao) {
                let Ok(html_servido) = crate::tela_html::HtmlServido::novo(html.clone()) else {
                    continue;
                };
                let dom = crate::tela_html::arvore(&html_servido);
                if let (Some((id_url, unidade_url)), Some(form)) = (
                    r.interacao["response"]["url"]
                        .as_str()
                        .and_then(id_e_unidade),
                    dom.elementos("form")
                        .find(|form| form.atributo("id") == Some("frmGerenciarAcompanhamento")),
                ) && form.atributo("action").and_then(id_e_unidade)
                    == Some((id_url, unidade_url))
                {
                    medicao.id_unidade_no_formulario_200 += 1;
                }
                if let Some(form) = dom
                    .elementos("form")
                    .find(|form| form.atributo("id") == Some("frmGerenciarAcompanhamento"))
                    && form.atributo("action").is_some_and(|action| {
                        consulta(action).is_some_and(|q| {
                            q.sem_chaves_repetidas()
                                && q.acao() == Ok("acompanhamento_gerenciar")
                                && id_e_unidade(action).is_some()
                        })
                    })
                {
                    medicao.action_gerenciar_no_formulario_200 += 1;
                }
                for botao in dom.elementos("button") {
                    if botao.atributo("id") != Some("btnAdicionar") {
                        continue;
                    }
                    let url = botao
                        .atributo("onclick")
                        .and_then(|v| {
                            v.strip_prefix("location.href='")
                                .or_else(|| v.strip_prefix("location.href=\""))
                        })
                        .and_then(|v| {
                            v.strip_suffix("';")
                                .or_else(|| v.strip_suffix("'").or_else(|| v.strip_suffix("\"")))
                        });
                    let Some(url) = url else { continue };
                    if let (Some((id, unidade)), Some((id_url, unidade_url))) = (
                        id_e_unidade(url),
                        r.interacao["response"]["url"]
                            .as_str()
                            .and_then(id_e_unidade),
                    ) && id == id_url
                        && unidade == unidade_url
                    {
                        medicao.id_unidade_na_lista_200 += 1;
                    }
                }
                if let (Some(sigla), Some(unidade)) = (&sigla, unidade_no_html(&html))
                    && sigla == &unidade
                {
                    medicao.gerenciar_com_sigla += 1;
                }
            }
        } else if r.status == 302 {
            medicao.gerenciar_302 += 1;
            if let Some(loc) = gravacao::localizacao(r.interacao)
                && consulta(loc).is_some_and(|q| q.acao() == Ok("acompanhamento_cadastrar"))
                && let (Some((id, unidade)), Some((id_url, unidade_url))) = (
                    id_e_unidade(loc),
                    r.interacao["response"]["url"]
                        .as_str()
                        .and_then(id_e_unidade),
                )
                && id == id_url
                && unidade == unidade_url
            {
                medicao.id_unidade_no_302 += 1;
            }
        }
    }
    medicao.controle_com_sigla += usize::from(sigla.is_some());
}

fn unidade_no_html(html: &str) -> Option<String> {
    let html = crate::tela_html::HtmlServido::novo(html.to_owned()).ok()?;
    let dom = crate::tela_html::arvore(&html);
    dom.elementos("a")
        .into_iter()
        .find(|a| a.atributo("id") == Some("lnkInfraUnidade"))
        .map(|a| a.texto().split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
}

fn cartoes(raiz: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut lotes = BTreeMap::<String, Vec<PathBuf>>::new();
    for sigla in ["unb", "ufrj", "go", "pen1", "pen2", "pen3", "pen4"] {
        for entrada in std::fs::read_dir(raiz.join(sigla)).expect("instalação") {
            let caminho = entrada.expect("cartão").path();
            let stem = caminho
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if caminho.extension().and_then(|e| e.to_str()) != Some("md")
                || !stem.starts_with("processo-acompanhar-")
            {
                continue;
            }
            lotes
                .entry(archive_filename(&caminho).expect("ZIP do cartão"))
                .or_default()
                .push(caminho);
        }
    }
    lotes
}

#[test]
#[ignore = "auditoria agregada; exige ZIPs processo-acompanhar verificados no IES_ACERVO_CACHE"]
fn replay_audita_escopo_e_repeticao_de_acompanhamento() {
    let acervo = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let mut totais = BTreeMap::<String, Medicao>::new();
    let mut conferidas = 0usize;
    for (lote, caminhos) in cartoes(&raiz) {
        let zip = ZipDoAcervo::ler(&acervo.join(lote)).expect("ZIP original");
        for caminho in caminhos {
            let c =
                conferir_cassette_ate(&caminho, &zip, 120_000_000).expect("cassette verificada");
            auditar(&c.json, totais.entry(c.instalacao).or_default());
            conferidas += 1;
        }
    }
    println!("Cassettes conferidas: {conferidas}; dados sensíveis: omitidos");
    println!(
        "instalação | gerenciar 200 | gerenciar 302 | URL assinada | repetida sem árvore | ID+unidade na lista | ID+unidade no formulário | action gerenciar no form | ID+unidade no 302 | Controle com sigla | gerenciar com sigla"
    );
    for (instalacao, m) in totais {
        println!(
            "{instalacao} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            m.gerenciar_200,
            m.gerenciar_302,
            m.url_assinada,
            m.repetida_sem_arvore,
            m.id_unidade_na_lista_200,
            m.id_unidade_no_formulario_200,
            m.action_gerenciar_no_formulario_200,
            m.id_unidade_no_302,
            m.controle_com_sigla,
            m.gerenciar_com_sigla
        );
    }
    assert_eq!(
        conferidas, 8,
        "esperadas as oito cassettes processo-acompanhar"
    );
}
