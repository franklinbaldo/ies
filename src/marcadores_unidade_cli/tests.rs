use clap::Parser;

use super::*;

#[test]
fn menu_ausente_ambiguo_e_origem_alheia() {
    let origem = "https://sei.example/sei";
    let instalacao = Instalacao::interpretar(origem).unwrap();
    let servida = format!("{origem}/controlador.php?acao=procedimento_controlar");
    let href = format!(
        "controlador.php?acao=marcador_listar&infra_hash={}",
        "a".repeat(64)
    );
    let link = format!("<a href='{href}'>Marcadores</a>");
    let ler = |html: &str| link_do_menu(&HtmlServido::de_teste(html), &servida, &instalacao);
    assert_eq!(ler(&link).unwrap(), format!("{origem}/{href}"));
    assert!(matches!(
        ler("<p>Controle</p>"),
        Err(FalhaLeitura::LinkAusente)
    ));
    assert!(matches!(
        ler(&format!("{link}{link}")),
        Err(FalhaLeitura::LinkAmbiguo)
    ));
    assert!(matches!(
        ler(&format!(
            "<a href='https://outra.example/sei/{href}'>Marcadores</a>"
        )),
        Err(FalhaLeitura::LinkInvalido)
    ));
}

#[test]
fn link_para_indice_exige_sistema_e_unidade_do_controle() {
    let origem = "https://sei.example/sei";
    let controle = format!(
        "{origem}/controlador.php?acao=procedimento_controlar&infra_sistema=99&infra_unidade_atual=200&infra_hash={}",
        "a".repeat(64)
    );
    let instalacao = Instalacao::interpretar(origem).unwrap();
    let link = |sistema: &str, unidade: &str| {
        HtmlServido::de_teste(&format!(
            "<a href='controlador.php?acao=marcador_listar&amp;infra_sistema={sistema}&amp;infra_unidade_atual={unidade}&amp;infra_hash={}'>Marcadores</a>",
            "b".repeat(64)
        ))
    };
    let valido = link_para_indice(&link("99", "200"), &controle, &instalacao);
    assert!(valido.is_some());
    assert!(link_para_indice(&link("98", "200"), &controle, &instalacao).is_none());
    assert!(link_para_indice(&link("99", "201"), &controle, &instalacao).is_none());
}

#[test]
fn contexto_publicado_da_lista_confirma_unidade_do_controle() {
    let conferir = |html: &str| conferir_unidade_da_lista(&HtmlServido::de_teste(html), "A");
    for html in [
        "<p>Janela sem barra</p>",
        "<a id='lnkInfraUnidade'>A</a>",
        "<div id='divInfraBarraSistemaMovel'><a id='lnkInfraUnidade' href='#'>A</a></div>\
         <div id='divInfraBarraSistemaPadrao'><a id='lnkInfraUnidade' href='#'>A</a></div>",
    ] {
        assert!(conferir(html).is_ok(), "{html}");
    }
    for html in [
        "<a id='lnkInfraUnidade'>B</a>",
        "<a id='lnkInfraUnidade'> </a>",
        "<span id='lnkInfraUnidade'>A</span>",
    ] {
        assert!(matches!(
            conferir(html),
            Err(FalhaLeitura::UnidadeInesperada)
        ));
    }
    assert!(matches!(
        conferir("<a id='lnkInfraUnidade'>A</a><a id='lnkInfraUnidade'>A</a>"),
        Err(FalhaLeitura::Controle(_))
    ));
}

// Diagnóstico da navegação na mesma fonte que já validou o leitor.
// Não imprime URL, hash, HTML ou cookie da gravação.
#[test]
#[ignore = "ZIPs originais no IES_ACERVO_CACHE; offline"]
fn cassette_menu_catalogo_unb_pen1() {
    use crate::cassette::acervo::gravacao;
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".cache/ies"),
        std::path::PathBuf::from,
    );
    // Inventário dos cards: Controle, catálogo e troca de unidade.
    for (caminho, esperadas) in [
        (
            "cassettes/unb/marcador-listar-estados-unb--c47ad7e28f89.md",
            [12, 3, 1],
        ),
        (
            "cassettes/pen1/marcador-listar-estados-pen1--8358611b6263.md",
            [1, 3, 1],
        ),
    ] {
        let card = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(caminho);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let mut controles = 0;
        let mut catalogos = 0;
        let mut anterior = None;
        let mut inventario = [0, 0, 0];
        for r in gravacao::respostas(&captura.json) {
            // Só o Controle imediatamente anterior é candidato. Qualquer
            // interação intermediária, inclusive troca, rompe a cadeia.
            let candidato: Option<(String, String)> = anterior.take();
            assert_eq!(r.metodo, "GET", "{caminho}: passo {}", r.passo);
            match r.operacao {
                "procedimento_controlar" => inventario[0] += 1,
                "marcador_listar" => inventario[1] += 1,
                "infra_trocar_unidade" => inventario[2] += 1,
                _ => panic!("{caminho}: operação não inventariada no passo {}", r.passo),
            }
            if r.status != 200 {
                if r.operacao == "marcador_listar" {
                    println!("{caminho}: passo {} unidade=NAO_200", r.passo);
                }
                continue;
            }
            if r.operacao == "procedimento_controlar" {
                let html = HtmlServido::de_teste(&html_da_resposta(r.interacao).unwrap());
                let servida = gravacao::url_sem_consulta(&captura.json, r.interacao);
                let resultado = link_do_menu(&html, &servida, &instalacao);
                assert!(
                    resultado.is_ok(),
                    "{caminho}: passo {} sem link utilizável",
                    r.passo
                );
                let unidade = crate::controle_contexto::unidade_html(&arvore(&html));
                if let Ok(Some(unidade)) = unidade {
                    anterior = Some((unidade, resultado.unwrap()));
                }
                controles += 1;
            } else if r.operacao == "marcador_listar" {
                let html = HtmlServido::de_teste(&html_da_resposta(r.interacao).unwrap());
                let dom = arvore(&html);
                let encadeada = candidato.as_ref().and_then(|(unidade, link)| {
                    (r.interacao["response"]["url"].as_str() == Some(link.as_str()))
                        .then_some(unidade.as_str())
                });
                let classe = match crate::controle_contexto::unidade_html(&dom) {
                    Ok(Some(unidade)) if encadeada.is_some_and(|u| u != unidade) => "CONFLITO",
                    Ok(Some(_)) => "DIRETA",
                    Ok(None) if dom.com_id("lnkInfraUnidade").next().is_some() => "INVALIDA",
                    Ok(None) if encadeada.is_some() => "LINK_EXATO",
                    Ok(None) => "SEM_VINCULO",
                    Err(_) => "INVALIDA",
                };
                // Nunca publicar a unidade, URL, hash ou corpo original.
                println!("{caminho}: passo {} unidade={classe}", r.passo);
                catalogos += 1;
            }
        }
        assert_eq!(inventario, esperadas, "{caminho}: inventário do card");
        assert!(controles > 0, "{caminho}: nenhum Controle original");
        assert!(catalogos > 0, "{caminho}: nenhum catálogo GET 200 original");
    }
}

#[test]
fn forma_publica_da_cli() {
    for args in [
        vec!["ies", "marcador"],
        vec!["ies", "marcador", "listar"],
        vec!["ies", "--json", "marcador", "listar", "--inativos"],
    ] {
        assert!(crate::Cli::try_parse_from(args).is_ok());
    }
    assert!(crate::Cli::try_parse_from(["ies", "marcador", "listar", "--confirmar"]).is_err());
}
