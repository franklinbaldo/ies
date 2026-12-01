//! Sonda dos corpos originais para #876, sem declarar paridade da CLI.
use crate::cassette::acervo::{gravacao, percorrer, publicar};
use crate::cassette::html_da_resposta;
use crate::processo_enviar::itens_do_autocomplete_gravado;
use crate::tela_html::{HtmlServido, arvore};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

#[test]
#[ignore = "lê os ZIPs do acervo em IES_ACERVO_CACHE; sem rede"]
fn replay_diagnostico_dos_destinos_de_bloco() {
    let mut contagens = BTreeMap::new();
    let mut relatorio = String::new();
    percorrer(&["bloco_assinatura_alterar"], |nome, instalacao, json| {
        if !matches!(
            nome,
            "bloco-disponibilizar-pen3--aec2a85f490e" | "bloco-alterar-unb--d36a8c8725eb"
        ) {
            return;
        }
        relatar_charset_original(instalacao, json);
        let mut cadastros = 0;
        let mut consultas = 0;
        let _ = writeln!(relatorio, "{instalacao}:");
        for r in gravacao::respostas(json) {
            if r.operacao == "bloco_assinatura_alterar" && r.metodo == "GET" && r.status == 200 {
                let html = HtmlServido::de_teste(
                    &html_da_resposta(r.interacao).expect("HTML original de alteração"),
                );
                let dom = arvore(&html);
                let mut forms = dom.com_id("frmBlocoCadastro");
                let Some(form) = forms.next() else {
                    continue;
                };
                assert_eq!(form.nome(), "form");
                assert!(forms.next().is_none(), "cadastro duplicado");
                let mut ids = form
                    .elementos("input")
                    .filter(|no| no.atributo("name") == Some("hdnIdBloco"));
                let id = ids
                    .next()
                    .and_then(|no| no.atributo("value"))
                    .expect("identidade oculta do bloco");
                assert!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
                assert!(ids.next().is_none());
                let url_ids = gravacao::parametro(r.interacao, "id_bloco");
                if !url_ids.is_empty() {
                    assert!(url_ids.iter().all(|v| *v == id), "identidade divergente");
                }
                let mut selects = form
                    .elementos("select")
                    .filter(|no| no.atributo("name") == Some("selUnidades"));
                let select = selects.next().expect("select de unidades ausente");
                assert!(selects.next().is_none(), "select de unidades duplicado");
                let opcoes = select.elementos("option").count();
                let ids: Vec<_> = select
                    .elementos("option")
                    .filter_map(|o| o.atributo("value"))
                    .filter(|v| !v.trim().is_empty())
                    .collect();
                let sem_id = opcoes - ids.len();
                let distintos: BTreeSet<_> = ids.iter().copied().collect();
                let duplicados = ids.len() - distintos.len();
                cadastros += 1;
                let _ = writeln!(
                    relatorio,
                    "GET passo {}: opções {opcoes}, sem ID {sem_id}, IDs repetidos {duplicados}, identidade URL presente: {}",
                    r.passo,
                    !url_ids.is_empty()
                );
            }
            if r.operacao == "unidade_auto_completar_outras" && r.metodo == "POST" {
                let corpo = gravacao::corpo(r.interacao);
                let mime = gravacao::mime(r.interacao);
                let itens = itens_do_autocomplete_gravado(r.interacao, r.status)
                    .expect("resposta consultiva original recusada pelo leitor");
                let ids: BTreeSet<_> = itens.iter().map(|(id, _)| id.as_str()).collect();
                let repetidos = itens.len() - ids.len();
                consultas += 1;
                let _ = writeln!(
                    relatorio,
                    "POST consultivo passo {}: MIME {mime}, bytes {}, itens {}, IDs repetidos {repetidos}",
                    r.passo,
                    corpo.len(),
                    itens.len()
                );
            }
        }
        assert!(cadastros > 0, "nenhum cadastro original localizado");
        assert_eq!(consultas, 2, "censo original de autocomplete");
        assert!(contagens.insert(instalacao.to_owned(), consultas).is_none());
    });
    assert_eq!(contagens.get("pen3"), Some(&2));
    assert_eq!(contagens.get("unb"), Some(&2));
    publicar(&relatorio);
}

#[test]
fn sonda_preserva_charset_e_recusa_mime_alheio() {
    use base64::Engine as _;
    let bytes = b"<itens><item id='1' descricao='A - Se\xe7\xe3o'/></itens>";
    let mut gravado = serde_json::json!({
        "response": {
            "headers": {"content-type": "application/xml; charset=iso-8859-1"},
            "body_base64": base64::engine::general_purpose::STANDARD.encode(bytes)
        }
    });
    assert_eq!(
        itens_do_autocomplete_gravado(&gravado, 200),
        Some(vec![("1".to_owned(), "A - Seção".to_owned())])
    );
    assert!(itens_do_autocomplete_gravado(&gravado, 403).is_none());
    gravado["response"]["headers"]["content-type"] = serde_json::json!("text/html");
    assert!(itens_do_autocomplete_gravado(&gravado, 200).is_none());
}

fn relatar_charset_original(instalacao: &str, json: &serde_json::Value) {
    let mut aceitacao = [0usize; 4];
    let mut projecao = [0usize; 4];
    let mut ids_iguais = 0usize;
    let mut pares_iguais = 0usize;
    for r in gravacao::respostas(json) {
        if r.operacao != "bloco_assinatura_alterar" || r.metodo != "GET" || r.status != 200 {
            continue;
        }
        let replay = html_da_resposta(r.interacao)
            .ok()
            .and_then(|texto| HtmlServido::novo(texto).ok());
        let bytes = gravacao::corpo(r.interacao);
        let mime = gravacao::mime(r.interacao);
        let producao = HtmlServido::do_corpo(&bytes, &mime).ok();
        // Índice: 0 nenhum, 1 só produção, 2 só replay, 3 ambos.
        let indice = |a: bool, b: bool| usize::from(a) * 2 + usize::from(b);
        aceitacao[indice(replay.is_some(), producao.is_some())] += 1;
        if let (Some(a), Some(b)) = (replay, producao) {
            let pa = pares_de_destino_charset(&a);
            let pb = pares_de_destino_charset(&b);
            projecao[indice(pa.is_some(), pb.is_some())] += 1;
            if let (Some(pa), Some(pb)) = (pa, pb) {
                if pa.iter().map(|p| &p.0).eq(pb.iter().map(|p| &p.0)) {
                    ids_iguais += 1;
                }
                if pa == pb {
                    pares_iguais += 1;
                }
            }
        }
    }
    println!(
        "{instalacao} charset GET 200: total {}; nenhum {}; só produção {}; só replay {}; ambos {};          projeção entre ambos: nenhuma {}; só produção {}; só replay {}; ambas {};          IDs iguais {ids_iguais}; pares iguais {pares_iguais}",
        aceitacao.iter().sum::<usize>(),
        aceitacao[0],
        aceitacao[1],
        aceitacao[2],
        aceitacao[3],
        projecao[0],
        projecao[1],
        projecao[2],
        projecao[3],
    );
}

// Preserva ordem, duplicatas, valor ausente versus vazio e texto DOM literal.
// Ausência/ambiguidade de formulário ou select não equivale a lista vazia.
// Não confere toda a identidade do cadastro: essa é a tarefa da sonda R292.
fn pares_de_destino_charset(html: &HtmlServido) -> Option<Vec<(Option<String>, String)>> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmBlocoCadastro");
    let form = forms.next()?;
    if form.nome() != "form" || forms.next().is_some() {
        return None;
    }
    let mut selects = form
        .elementos("select")
        .filter(|no| no.atributo("name") == Some("selUnidades"));
    let select = selects.next()?;
    if selects.next().is_some() {
        return None;
    }
    Some(
        select
            .elementos("option")
            .map(|o| (o.atributo("value").map(str::to_owned), o.texto()))
            .collect(),
    )
}
