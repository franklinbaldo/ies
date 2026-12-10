//! Replay de conformidade do acervo público para as propriedades do documento
//! (`documento_alterar`, `documento_consultar` e as variantes `_recebido`): nas
//! cassettes que gravaram essas operações, as respostas passam pelos **mesmos
//! leitores** de produção, offline: a barra da árvore (`ler_link`, onde a #782
//! trocou a leitura de `acao=` por `ConsultaDoControlador`), o formulário do
//! cadastro (`ler_formulario`, atributos por `valor_decodificado`) e o anexo
//! publicado (`ler_anexo_publicado`). Só contagens e formas, nunca URL, cookie,
//! `infra_hash` ou corpo. `#[ignore]`: lê os ZIPs do cache local
//! (`IES_ACERVO_CACHE`).
use super::{ler_anexo_publicado, ler_formulario, ler_link};
use crate::cassette::acervo::{INSTALACOES, gravacao, percorrer, publicar};
use crate::cassette::html_da_resposta;
use crate::tela_html::HtmlServido;
use std::collections::BTreeMap;
use std::fmt::Write as _;

type Contagem = BTreeMap<(&'static str, String), BTreeMap<String, u64>>;

const BARRA: &str = "1. link de cadastro na barra (`ler_link`)";
const FORMULARIO: &str = "2. formulário do cadastro (`ler_formulario`)";
const ANEXO: &str = "3. anexo publicado no cadastro recebido (`ler_anexo_publicado`)";

/// Uma leitura aceita tem classe sem crase; um erro do leitor vem entre crases.
fn aceita(classe: &str) -> bool {
    !classe.starts_with('`')
}

/// O valor único do parâmetro `nome` na URL servida, ou vazio se ausente ou repetido.
fn valor_unico(interacao: &serde_json::Value, nome: &str) -> String {
    let valores = gravacao::parametro(interacao, nome);
    match valores.first() {
        Some(primeiro) if valores.iter().all(|v| v == primeiro) => (*primeiro).to_owned(),
        _ => String::new(),
    }
}

fn html(interacao: &serde_json::Value) -> Result<String, String> {
    html_da_resposta(interacao).map_err(|erro| format!("HTML ilegível: `{erro}`"))
}

fn barra(instalacao: &crate::instalacao::Instalacao, r: &gravacao::Resposta<'_>) -> String {
    let arvore = match html(r.interacao) {
        Ok(arvore) => arvore,
        Err(classe) => return classe,
    };
    let documento = valor_unico(r.interacao, "id_documento");
    let processo = gravacao::id_procedimento(r.interacao).unwrap_or_default();
    match ler_link(instalacao, &arvore, &documento, &processo) {
        Ok(None) => "sem link de cadastro na barra".to_owned(),
        Ok(Some(link)) => format!("link `{:?}`", link.fonte),
        Err(erro) => format!("`{erro:?}`"),
    }
}

/// Lê o formulário e, nos `_recebido`, o anexo publicado; cada um é uma leitura.
fn cadastro(
    instalacao: &crate::instalacao::Instalacao,
    r: &gravacao::Resposta<'_>,
) -> Vec<(&'static str, String)> {
    let corpo = HtmlServido::de_teste(&match html(r.interacao) {
        Ok(corpo) => corpo,
        Err(classe) => return vec![(FORMULARIO, classe)],
    });
    let documento = valor_unico(r.interacao, "id_documento");
    let processo = gravacao::id_procedimento(r.interacao).unwrap_or_default();
    let mut leituras = vec![(
        FORMULARIO,
        match ler_formulario(&corpo, &documento, &processo) {
            Ok(_) => "lido".to_owned(),
            Err(erro) => format!("`{erro:?}`"),
        },
    )];
    if r.operacao.ends_with("_recebido") {
        let anexo = match ler_anexo_publicado(instalacao, &corpo, &documento, &processo) {
            Ok(Some(_)) => "anexo publicado lido".to_owned(),
            Ok(None) => "sem anexo publicado".to_owned(),
            Err(erro) => format!("`{erro:?}`"),
        };
        leituras.push((ANEXO, anexo));
    }
    leituras
}

fn replay(json: &serde_json::Value) -> Vec<(&'static str, String)> {
    let instalacao = gravacao::instalacao(json).expect("instalação da gravação");
    let mut leituras = Vec::new();
    for r in gravacao::respostas(json) {
        if r.metodo != "GET" || r.status != 200 {
            continue;
        }
        match r.operacao {
            "procedimento_visualizar" => leituras.push((BARRA, barra(&instalacao, &r))),
            "documento_alterar"
            | "documento_consultar"
            | "documento_alterar_recebido"
            | "documento_consultar_recebido" => leituras.extend(cadastro(&instalacao, &r)),
            _ => {}
        }
    }
    leituras
}

#[test]
#[ignore = "lê os ZIPs do acervo em IES_ACERVO_CACHE (padrão ~/.cache/ies); sem rede"]
fn replay_de_propriedades_no_acervo() {
    let mut contagem = Contagem::new();
    let operacoes = [
        "procedimento_visualizar",
        "documento_alterar",
        "documento_consultar",
        "documento_alterar_recebido",
        "documento_consultar_recebido",
    ];
    let lidos = percorrer(&operacoes, |_, instalacao, json| {
        for (leitor, classe) in replay(json) {
            *contagem
                .entry((leitor, classe))
                .or_default()
                .entry(instalacao.to_owned())
                .or_default() += 1;
        }
    });
    let mut s = format!("{lidos} cassettes lidas.\n\n| Leitor | Classe |");
    for i in INSTALACOES {
        let _ = write!(s, " {i} |");
    }
    s.push_str("\n| --- | --- |");
    s.push_str(&" --- |".repeat(INSTALACOES.len()));
    for ((leitor, classe), por) in &contagem {
        let _ = write!(s, "\n| {leitor} | {classe} |");
        for i in INSTALACOES {
            let _ = write!(s, " {} |", por.get(i).copied().unwrap_or(0));
        }
    }
    s.push('\n');
    publicar(&s);

    let recusas: Vec<_> = contagem
        .keys()
        .filter(|(_, classe)| !aceita(classe))
        .collect();
    assert!(
        recusas.is_empty(),
        "leitores recusaram a gravação: {recusas:?}"
    );
    let total = |leitor: &str| -> u64 {
        contagem
            .iter()
            .filter(|((l, _), _)| *l == leitor)
            .flat_map(|(_, por)| por.values())
            .sum()
    };
    let links: u64 = contagem
        .iter()
        .filter(|((l, c), _)| *l == BARRA && c.starts_with("link"))
        .flat_map(|(_, por)| por.values())
        .sum();
    assert!(total(BARRA) > 0 && total(FORMULARIO) > 0 && total(ANEXO) > 0);
    assert!(links > 0, "nenhum link de cadastro lido na barra");
}

#[derive(Default)]
struct EscopoDoCadastro {
    respostas: usize,
    links_da_arvore: usize,
    url_com_unidade: usize,
    formulario_com_unidade: usize,
    formulario_com_unidade_e_alvo: usize,
    escopo_igual_ao_controle: usize,
    sigla_exibida: usize,
}

#[test]
#[ignore = "lê os ZIPs do acervo em IES_ACERVO_CACHE; sem rede"]
fn replay_escopo_para_reuso_do_cadastro_documental() {
    use crate::consulta_do_controlador::id_decimal;
    use crate::controle_contexto::unidade_html;
    use crate::tela_html::arvore;

    let operacoes = [
        "documento_alterar",
        "documento_consultar",
        "documento_alterar_recebido",
        "documento_consultar_recebido",
    ];
    let mut totais = BTreeMap::<(String, String), EscopoDoCadastro>::new();
    let lidos = percorrer(&operacoes, |_, nome, json| {
        let instalacao = gravacao::instalacao(json).expect("instalação da gravação");
        let mut arvores = BTreeMap::<String, &serde_json::Value>::new();
        let mut escopo_do_controle = None;
        for r in gravacao::respostas(json) {
            if r.metodo != "GET" || r.status != 200 {
                continue;
            }
            if r.operacao == "procedimento_controlar" {
                escopo_do_controle = r.interacao["response"]["url"].as_str().and_then(|url| {
                    Some((
                        id_decimal(url, "infra_sistema").ok()?,
                        id_decimal(url, "infra_unidade_atual").ok()?,
                    ))
                });
            }
            if r.operacao == "procedimento_visualizar" {
                if let Some(processo) = gravacao::id_procedimento(r.interacao) {
                    arvores.insert(processo, r.interacao);
                }
                continue;
            }
            if !operacoes.contains(&r.operacao) {
                continue;
            }
            let contagem = totais
                .entry((nome.to_owned(), r.operacao.to_owned()))
                .or_default();
            contagem.respostas += 1;
            let documento = valor_unico(r.interacao, "id_documento");
            let processo = gravacao::id_procedimento(r.interacao).unwrap_or_default();
            let url = r.interacao["response"]["url"]
                .as_str()
                .expect("URL do cadastro");
            if arvores
                .get(&processo)
                .and_then(|interacao| html(interacao).ok())
                .and_then(|arvore| {
                    ler_link(&instalacao, &arvore, &documento, &processo)
                        .ok()
                        .flatten()
                })
                .is_some_and(|link| link.url == url)
            {
                contagem.links_da_arvore += 1;
            }
            let corpo = HtmlServido::de_teste(&html(r.interacao).expect("HTML do cadastro"));
            let dom = arvore(&corpo);
            let form = super::cadastro_do_documento(&dom, &documento, &processo)
                .expect("identidade no cadastro");
            if unidade_html(&dom).ok().flatten().is_some() {
                contagem.sigla_exibida += 1;
            }
            if let Ok(unidade) = id_decimal(url, "infra_unidade_atual") {
                contagem.url_com_unidade += 1;
                if let Some(action) = form.atributo("action")
                    && id_decimal(action, "infra_unidade_atual") == Ok(unidade)
                {
                    contagem.formulario_com_unidade += 1;
                    let alvo = id_decimal(action, "id_documento") == Ok(documento.as_str())
                        && id_decimal(action, "id_procedimento") == Ok(processo.as_str());
                    contagem.formulario_com_unidade_e_alvo += usize::from(alvo);
                    if escopo_do_controle.is_some_and(|(sistema, unidade_do_controle)| {
                        unidade == unidade_do_controle
                            && id_decimal(url, "infra_sistema") == Ok(sistema)
                            && id_decimal(action, "infra_sistema") == Ok(sistema)
                    }) {
                        contagem.escopo_igual_ao_controle += 1;
                    }
                }
            }
        }
    });
    println!("{lidos} cassettes lidas");
    println!(
        "instalação | ação | GET 200 | oferta literal na árvore | unidade na URL | unidade no form | unidade e alvo na action | sistema e unidade do Controle | sigla exibida"
    );
    for ((instalacao, acao), c) in totais {
        println!(
            "{instalacao} | {acao} | {} | {} | {} | {} | {} | {} | {}",
            c.respostas,
            c.links_da_arvore,
            c.url_com_unidade,
            c.formulario_com_unidade,
            c.formulario_com_unidade_e_alvo,
            c.escopo_igual_ao_controle,
            c.sigla_exibida,
        );
    }
    assert!(lidos > 0);
}
