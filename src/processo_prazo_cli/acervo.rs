//! Replay de conformidade do acervo público para `processo prazo` (definir e
//! excluir): nas cassettes que gravaram `controle_prazo_definir` ou
//! `controle_prazo_excluir`, as respostas passam pelos **mesmos leitores** do
//! comando, offline: a tela do prazo (`ler_tela`), o 302 de confirmação
//! (`aceite_confirmacao`), o link da lista na tela do controle
//! (`link_da_lista`), a lista (`id_na_lista`), a ação publicada
//! (`action_de_exclusao`) e, depois do 302 de exclusão, a lista relida. O
//! predicado do 302 de exclusão é inline em `escrever_e_verificar`; aqui ele é
//! replicado. Só contagens e formas, nunca URL, cookie, hash ou corpo.
//! `#[ignore]`: lê os ZIPs do cache local (`IES_ACERVO_CACHE`).
use super::aceite_confirmacao;
use super::exclusao::{action_de_exclusao, id_na_lista, link_da_lista};
use crate::arvore_processo::nup_declarado_na_arvore;
use crate::cassette::acervo::{INSTALACOES, gravacao, percorrer, publicar};
use crate::cassette::html_da_resposta;
use crate::processo_prazo::{EstadoDoPrazo, ler_tela};
use crate::tela_html::HtmlServido;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;

type Contagem = BTreeMap<(&'static str, String), BTreeMap<String, u64>>;

const TELA: &str = "1. tela do prazo (`ler_tela`)";
const CONFIRMACAO: &str = "2. 302 de `controle_prazo_definir` (`aceite_confirmacao`)";
const DEFINIR: &str = "3. resposta do POST `controle_prazo_definir`";
const LINK: &str = "4. link da lista na tela do controle (`link_da_lista`)";
const LISTA: &str = "5. lista de prazos (`id_na_lista`)";
const ACAO: &str = "6. ação de exclusão publicada (`action_de_exclusao`)";
const EXCLUSAO: &str = "7. 302 de `controle_prazo_excluir` (predicado inline)";

const EXCLUIDO: &str = "linha do NUP ainda presente (após exclusão aceita)";
const ANTES: &str = "linha do NUP (antes da exclusão)";
const SEM_LINHA_ANTES: &str = "sem linha do NUP (antes da exclusão)";
const SEM_LINHA_DEPOIS: &str = "sem linha do NUP (após exclusão aceita)";

/// As classes que a gravação comprova; qualquer outra é um achado.
fn esperada(leitor: &str, classe: &str) -> bool {
    match leitor {
        TELA => classe.starts_with("lida ("),
        CONFIRMACAO | EXCLUSAO => classe == "302 aceito",
        // HTTP 500 não é escrita confirmada: o transporte já a recusa.
        DEFINIR => classe == "HTML 200 (releitura pelo GET)" || classe == "status 500 (recusada)",
        LINK => classe == "link da lista publicado",
        LISTA => classe == ANTES || classe == SEM_LINHA_DEPOIS,
        ACAO => classe == "ação de exclusão publicada",
        _ => false,
    }
}

fn rotulo(estado: &EstadoDoPrazo) -> &'static str {
    match estado {
        EstadoDoPrazo::SemPrazo => "lida (sem prazo)",
        EstadoDoPrazo::Data(_) => "lida (data)",
        EstadoDoPrazo::Dias(_) => "lida (em dias)",
        EstadoDoPrazo::Concluido => "lida (concluído)",
    }
}

/// O que a gravação mostrou até o passo.
#[derive(Default)]
struct Estado {
    /// O NUP declarado na árvore do processo da gravação.
    nup: Option<String>,
    /// Verdadeiro depois de um 302 de exclusão aceito.
    apos_exclusao: bool,
}

impl Estado {
    fn aceite_exclusao(&mut self, r: &gravacao::Resposta<'_>) -> &'static str {
        let aceito = gravacao::localizacao(r.interacao).is_some_and(|local| {
            local.contains("acao=controle_prazo_listar")
                && local.contains("acao_origem=controle_prazo_excluir")
        });
        if aceito {
            self.apos_exclusao = true;
            "302 aceito"
        } else {
            "302 não aceito"
        }
    }

    fn lista(&self, interacao: &Value) -> Vec<(&'static str, String)> {
        let html = match html_da_resposta(interacao) {
            Ok(html) => html,
            Err(erro) => return vec![(LISTA, format!("HTML ilegível: `{erro}`"))],
        };
        let Some(nup) = self.nup.as_deref() else {
            return vec![(LISTA, "NUP não lido na árvore".to_owned())];
        };
        let classe = match (
            id_na_lista(&HtmlServido::de_teste(&html), nup),
            self.apos_exclusao,
        ) {
            (Err(erro), _) => format!("`{erro:?}`"),
            (Ok(Some(_)), false) => ANTES.to_owned(),
            (Ok(None), false) => SEM_LINHA_ANTES.to_owned(),
            (Ok(Some(_)), true) => EXCLUIDO.to_owned(),
            (Ok(None), true) => SEM_LINHA_DEPOIS.to_owned(),
        };
        let mut leituras = vec![(LISTA, classe)];
        if !self.apos_exclusao {
            let acao = match action_de_exclusao(&html) {
                Ok(_) => "ação de exclusão publicada".to_owned(),
                Err(erro) => format!("`{erro:?}`"),
            };
            leituras.push((ACAO, acao));
        }
        leituras
    }
}

fn origem(json: &Value) -> Option<String> {
    let raiz = json["sei_root"].as_str()?;
    let caminho = json["interactions"]
        .as_array()?
        .iter()
        .filter_map(|it| it["request"]["pathname"].as_str())
        .find(|c| c.ends_with("/controlador.php"))?;
    let base = caminho.strip_suffix("/controlador.php")?;
    Some(format!("{raiz}{base}"))
}

fn replay(json: &Value) -> Vec<(&'static str, String)> {
    let mut estado = Estado::default();
    let mut leituras = Vec::new();
    let origem = origem(json).unwrap_or_default();
    let respostas = gravacao::respostas(json);
    let excluiu = respostas
        .iter()
        .any(|r| r.operacao == "controle_prazo_excluir");
    for r in &respostas {
        let id = gravacao::id_procedimento(r.interacao).unwrap_or_default();
        match (r.operacao, r.metodo, r.status) {
            ("procedimento_visualizar", "GET", 200) => {
                if estado.nup.is_none() {
                    estado.nup = html_da_resposta(r.interacao)
                        .ok()
                        .and_then(|h| nup_declarado_na_arvore(&h));
                }
            }
            ("controle_prazo_definir", "GET", 200) => {
                leituras.push((TELA, tela(r.interacao, &id)));
            }
            ("controle_prazo_definir", "POST", 302) => {
                let aceito = gravacao::localizacao(r.interacao).is_some_and(|local| {
                    let url = gravacao::url_sem_consulta(json, r.interacao);
                    aceite_confirmacao(local, &url, &id)
                });
                let classe = if aceito {
                    "302 aceito"
                } else {
                    "302 não aceito"
                };
                leituras.push((CONFIRMACAO, classe.to_owned()));
            }
            ("controle_prazo_definir", "POST", 200) => {
                leituras.push((DEFINIR, "HTML 200 (releitura pelo GET)".to_owned()));
            }
            ("controle_prazo_definir", "POST", status) => {
                leituras.push((DEFINIR, format!("status {status} (recusada)")));
            }
            ("procedimento_controlar", "GET", 200) if excluiu => {
                let classe = match html_da_resposta(r.interacao) {
                    Ok(html) => match link_da_lista(&HtmlServido::de_teste(&html), &origem) {
                        Ok(_) => "link da lista publicado".to_owned(),
                        Err(erro) => format!("`{erro:?}`"),
                    },
                    Err(erro) => format!("HTML ilegível: `{erro}`"),
                };
                leituras.push((LINK, classe));
            }
            ("controle_prazo_listar", "GET", 200) => leituras.extend(estado.lista(r.interacao)),
            ("controle_prazo_excluir", "POST", 302) => {
                leituras.push((EXCLUSAO, estado.aceite_exclusao(r).to_owned()));
            }
            ("controle_prazo_excluir", "POST", status) => {
                leituras.push((EXCLUSAO, format!("status {status} (não confirmada)")));
            }
            _ => {}
        }
    }
    leituras
}

fn tela(interacao: &Value, id: &str) -> String {
    match html_da_resposta(interacao) {
        Ok(html) => match ler_tela(&HtmlServido::de_teste(&html), id) {
            Ok(tela) => rotulo(&tela.estado).to_owned(),
            Err(erro) => format!("`{erro:?}`"),
        },
        Err(erro) => format!("HTML ilegível: `{erro}`"),
    }
}

#[test]
#[ignore = "lê os ZIPs do acervo em IES_ACERVO_CACHE (padrão ~/.cache/ies); sem rede"]
fn replay_de_processo_prazo_no_acervo() {
    let mut contagem = Contagem::new();
    let operacoes = ["controle_prazo_definir", "controle_prazo_excluir"];
    let lidos = percorrer(&operacoes, |_, nome, json| {
        for (leitor, classe) in replay(json) {
            *contagem
                .entry((leitor, classe))
                .or_default()
                .entry(nome.to_owned())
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

    let achados: Vec<_> = contagem
        .keys()
        .filter(|(leitor, classe)| !esperada(leitor, classe))
        .collect();
    assert!(
        achados.is_empty(),
        "leitores recusaram a gravação: {achados:?}"
    );
    let total = |leitor: &str| -> u64 {
        contagem
            .iter()
            .filter(|((l, _), _)| *l == leitor)
            .flat_map(|(_, por)| por.values())
            .sum()
    };
    assert!(lidos > 0 && total(TELA) > 0 && total(LINK) > 0 && total(LISTA) > 0);
    assert!(total(ACAO) > 0 && total(EXCLUSAO) > 0 && total(DEFINIR) > 0);
    let depois = contagem
        .get(&(LISTA, SEM_LINHA_DEPOIS.to_owned()))
        .map_or(0, |por| por.values().sum::<u64>());
    assert!(depois >= total(EXCLUSAO), "toda exclusão aceita é relida");
}

#[derive(Default)]
struct EscopoDoPrazo {
    formularios: usize,
    oferta_da_arvore: usize,
    oferta_igual_ao_get: usize,
    escopo_igual_ao_controle: usize,
    escopo_igual_ao_action: usize,
}

fn escopo_do_prazo(url: &str) -> Option<(&str, &str)> {
    use crate::consulta_do_controlador::id_decimal;

    Some((
        id_decimal(url, "infra_sistema").ok()?,
        id_decimal(url, "infra_unidade_atual").ok()?,
    ))
}

fn auditar_ofertas(json: &Value, total: &mut EscopoDoPrazo) {
    let Some(instalacao) = gravacao::instalacao(json) else {
        return;
    };
    let mut controle = None;
    let mut ofertas = BTreeMap::new();
    for resposta in gravacao::respostas(json) {
        if resposta.metodo != "GET" || resposta.status != 200 {
            continue;
        }
        let url = resposta.interacao["response"]["url"].as_str().unwrap_or("");
        if resposta.operacao == "procedimento_controlar" {
            controle = escopo_do_prazo(url);
            ofertas.clear();
            continue;
        }
        let Some(id) = gravacao::id_procedimento(resposta.interacao) else {
            continue;
        };
        let Ok(html) = html_da_resposta(resposta.interacao) else {
            continue;
        };
        match resposta.operacao {
            "procedimento_visualizar" | "arvore_visualizar" => {
                ofertas.remove(&id);
                if let Ok(Some(link)) =
                    crate::arvore_processo::ler_link_do_prazo(&instalacao, &html, &id)
                {
                    ofertas.insert(id, link);
                }
            }
            "controle_prazo_definir" => {
                let html = HtmlServido::de_teste(&html);
                if ler_tela(&html, &id).is_err() {
                    continue;
                }
                total.formularios += 1;
                total.oferta_da_arvore += usize::from(ofertas.contains_key(&id));
                total.oferta_igual_ao_get +=
                    usize::from(ofertas.get(&id).is_some_and(|oferta| oferta == url));
                let escopo = escopo_do_prazo(url);
                total.escopo_igual_ao_controle +=
                    usize::from(controle.is_some() && controle == escopo);
                let dom = crate::tela_html::arvore(&html);
                let action =
                    crate::formulario_web::localizar_formulario(&dom, "frmControlePrazoCadastro")
                        .ok()
                        .and_then(|form| form.atributo("action"))
                        .and_then(escopo_do_prazo);
                total.escopo_igual_ao_action += usize::from(escopo.is_some() && escopo == action);
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "requer ZIPs originais verificados em IES_ACERVO_CACHE"]
fn replay_audita_escopo_do_formulario_de_prazo() {
    let mut instalacoes = BTreeMap::<String, EscopoDoPrazo>::new();
    let cassettes = percorrer(&["controle_prazo_definir"], |_, nome, json| {
        auditar_ofertas(json, instalacoes.entry(nome.to_owned()).or_default());
    });
    let mut relatorio = format!("{cassettes} cassettes verificadas.\n");
    relatorio.push_str(
        "\n| Instalação | Formulários válidos | Oferta na árvore | Oferta igual ao GET | Mesmo escopo do Controle | Mesmo escopo da ação |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    for (nome, c) in &instalacoes {
        let _ = writeln!(
            relatorio,
            "| {nome} | {} | {} | {} | {} | {} |",
            c.formularios,
            c.oferta_da_arvore,
            c.oferta_igual_ao_get,
            c.escopo_igual_ao_controle,
            c.escopo_igual_ao_action,
        );
    }
    publicar(&relatorio);
    assert!(cassettes > 0 && instalacoes.values().any(|c| c.formularios > 0));
}

#[derive(Default)]
struct VigenciaDaOferta {
    formularios: usize,
    com_id_do_prazo: usize,
    com_id_na_action: usize,
    prazo_mudou_na_mesma_url: usize,
    prazo_mudou_sem_id_na_mesma_url: usize,
    releituras_de_exclusao: usize,
    url_mudou_apos_exclusao: usize,
}

fn tem_id_do_prazo(url: &str) -> bool {
    crate::consulta_do_controlador::id_decimal(url, "id_controle_prazo")
        .is_ok_and(|id| id.bytes().any(|digito| digito != b'0'))
}

fn auditar_vigencia(json: &Value, total: &mut VigenciaDaOferta) {
    let Some(instalacao) = gravacao::instalacao(json) else {
        return;
    };
    let mut estados = BTreeMap::new();
    let mut oferta_anterior = None;
    let mut oferta_antes_de_excluir = None;
    for resposta in gravacao::respostas(json) {
        let url = resposta.interacao["response"]["url"].as_str().unwrap_or("");
        match (resposta.operacao, resposta.metodo, resposta.status) {
            ("procedimento_visualizar" | "arvore_visualizar", "GET", 200) => {
                oferta_anterior = gravacao::id_procedimento(resposta.interacao).and_then(|id| {
                    let html = html_da_resposta(resposta.interacao).ok()?;
                    let url = crate::arvore_processo::ler_link_do_prazo(&instalacao, &html, &id)
                        .ok()??;
                    Some((id, url))
                });
            }
            ("controle_prazo_excluir", "POST", 302) => {
                let mut estado = Estado::default();
                estado.aceite_exclusao(&resposta);
                if estado.apos_exclusao {
                    oferta_antes_de_excluir = oferta_anterior.take();
                }
            }
            ("controle_prazo_definir", "GET", 200) => {
                let Some(id) = gravacao::id_procedimento(resposta.interacao) else {
                    continue;
                };
                let Ok(corpo) = html_da_resposta(resposta.interacao) else {
                    continue;
                };
                let html = HtmlServido::de_teste(&corpo);
                let Ok(tela) = ler_tela(&html, &id) else {
                    continue;
                };
                total.formularios += 1;
                let tem_id = tem_id_do_prazo(url);
                total.com_id_do_prazo += usize::from(tem_id);
                let dom = crate::tela_html::arvore(&html);
                let action =
                    crate::formulario_web::localizar_formulario(&dom, "frmControlePrazoCadastro")
                        .ok()
                        .and_then(|form| form.atributo("action"));
                total.com_id_na_action += usize::from(action.is_some_and(tem_id_do_prazo));
                let anterior = estados.insert(url, tela.estado.clone());
                if anterior.is_some_and(|anterior| anterior != tela.estado) {
                    total.prazo_mudou_na_mesma_url += 1;
                    total.prazo_mudou_sem_id_na_mesma_url += usize::from(!tem_id);
                }
                if let Some((id_anterior, url_anterior)) = &oferta_antes_de_excluir
                    && *id_anterior == id
                    && tela.estado == EstadoDoPrazo::SemPrazo
                {
                    total.releituras_de_exclusao += 1;
                    total.url_mudou_apos_exclusao += usize::from(url_anterior != url);
                    oferta_antes_de_excluir = None;
                }
            }
            _ => {}
        }
    }
}

#[test]
#[ignore = "requer ZIPs originais verificados em IES_ACERVO_CACHE"]
fn replay_audita_vigencia_da_oferta_de_prazo() {
    let mut total = VigenciaDaOferta::default();
    let cassettes = percorrer(
        &["controle_prazo_definir", "controle_prazo_excluir"],
        |_, _, json| {
            auditar_vigencia(json, &mut total);
        },
    );
    publicar(&format!(
        "{cassettes} cassettes verificadas. {} formulários válidos; {} URLs e {} actions com ID do controle. \
         Em {} GETs, a mesma URL mostrou um prazo diferente ({} sem ID na URL). Após excluir, {} GETs conferiram \
         o mesmo processo sem prazo e {} usaram outro link.",
        total.formularios,
        total.com_id_do_prazo,
        total.com_id_na_action,
        total.prazo_mudou_na_mesma_url,
        total.prazo_mudou_sem_id_na_mesma_url,
        total.releituras_de_exclusao,
        total.url_mudou_apos_exclusao,
    ));
    assert!(cassettes > 0 && total.formularios > 0 && total.releituras_de_exclusao > 0);
}
