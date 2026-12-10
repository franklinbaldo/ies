use super::{RELACAO, ler, ler_cadastro_vazio, link, url_do_cadastro};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::processo_comentarios::{TelaDosComentarios, VisaoDosComentarios, ler_tela};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_comentarios_documentais_ufrj_no_acervo() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [processual, arvore, documental] = [24, 34, 35].map(|n| &respostas[n - 1]);
    assert_eq!(
        (arvore.metodo, arvore.operacao, arvore.status),
        ("GET", "procedimento_visualizar", 200)
    );
    for lista in [processual, documental] {
        assert_eq!(
            (lista.metodo, lista.operacao, lista.status),
            ("GET", "comentario_listar", 200)
        );
    }
    let processo = gravacao::id_procedimento(arvore.interacao).unwrap();
    for lista in [processual, documental] {
        assert!(gravacao::id_procedimento(lista.interacao).as_deref() == Some(processo.as_str()));
    }
    let html = html_da_resposta(arvore.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&html).unwrap();
    let lida = ler_arvore(&html, &nup, &processo).unwrap();
    let destino = documental.interacao["response"]["url"].as_str().unwrap();
    let ofertas: Vec<_> = lida
        .documentos
        .iter()
        .filter_map(|doc| {
            let (url, relacao) = link(&instalacao, &html, &doc.id, &processo).ok()?;
            (url == destino).then_some((doc, relacao))
        })
        .collect();
    let [(doc, relacao)] = ofertas.as_slice() else {
        panic!("um nó documental deve publicar a URL observada");
    };
    assert!(doc.numero_sei.is_some());
    let url_da_arvore = arvore.interacao["response"]["url"].as_str().unwrap();
    for campo in ["infra_sistema", "infra_unidade_atual"] {
        use crate::consulta_do_controlador::id_decimal;
        let esperado = id_decimal(url_da_arvore, campo).expect("escopo da árvore");
        assert!(
            id_decimal(destino, campo) == Ok(esperado),
            "escopo entre árvore e oferta de comentários"
        );
    }
    assert!(gravacao::parametro(documental.interacao, RELACAO) == [relacao.as_str()]);
    let tela = HtmlServido::de_teste(&html_da_resposta(documental.interacao).unwrap());
    let lista = ler(&instalacao, &tela, &processo, relacao).expect("lista do documento legível");
    assert_eq!(lista.total_declarado, 1);
    assert!(!lista.itens[0].texto.is_empty());
    assert!(ler(&instalacao, &tela, &processo, "0").is_err());

    assert!(gravacao::parametro(processual.interacao, RELACAO).is_empty());
    let tela = HtmlServido::de_teste(&html_da_resposta(processual.interacao).unwrap());
    assert!(matches!(
        ler_tela(&tela).unwrap(),
        TelaDosComentarios::Lista(lista) if lista.visao == VisaoDosComentarios::Processo && lista.total_declarado == 1
    ));
    assert!(ler(&instalacao, &tela, &processo, relacao).is_err());
}

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_comentarios_documentais_vazios_ufrj_no_acervo() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/comentarios-ciclo-ufrj--6a443c99186b.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [arvore, redirecionamento, cadastro] = [25, 26, 27].map(|n| &respostas[n - 1]);
    for (resposta, acao, status) in [
        (arvore, "procedimento_visualizar", 200),
        (redirecionamento, "comentario_listar", 302),
        (cadastro, "comentario_cadastrar", 200),
    ] {
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            ("GET", acao, status)
        );
    }
    let processo = gravacao::id_procedimento(arvore.interacao).unwrap();
    let html = html_da_resposta(arvore.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&html).unwrap();
    let lida = ler_arvore(&html, &nup, &processo).unwrap();
    let lista = redirecionamento.interacao["response"]["url"]
        .as_str()
        .unwrap();
    let ofertas: Vec<_> = lida
        .documentos
        .iter()
        .filter_map(|doc| {
            let (url, relacao) = link(&instalacao, &html, &doc.id, &processo).ok()?;
            (url == lista).then_some(relacao)
        })
        .collect();
    let [relacao] = ofertas.as_slice() else {
        panic!("o nó documental deve publicar um link para a lista");
    };
    assert!(gravacao::corpo(redirecionamento.interacao).is_empty());
    let location = gravacao::localizacao(redirecionamento.interacao);
    let url = url_do_cadastro(&instalacao, location, lista, &processo, relacao).unwrap();
    assert!(cadastro.interacao["response"]["url"].as_str() == Some(url.as_str()));
    assert!(url_do_cadastro(&instalacao, location, lista, &processo, "0").is_err());
    assert!(url_do_cadastro(&instalacao, location, lista, "0", relacao).is_err());
    let outro_host = url.replacen(instalacao.url_base().as_str(), "https://outra.test/sei", 1);
    assert!(url_do_cadastro(&instalacao, Some(&outro_host), lista, &processo, relacao).is_err());

    let tela = HtmlServido::de_teste(&html_da_resposta(cadastro.interacao).unwrap());
    let lida = ler_cadastro_vazio(&instalacao, &tela, &processo, relacao).unwrap();
    assert_eq!(lida.visao, VisaoDosComentarios::Protocolo);
    assert_eq!(lida.total_declarado, 0);
    assert!(lida.itens.is_empty());
    assert!(ler_cadastro_vazio(&instalacao, &tela, &processo, "0").is_err());
    assert!(ler_cadastro_vazio(&instalacao, &tela, "0", relacao).is_err());
    assert!(
        ler_cadastro_vazio(
            &instalacao,
            &HtmlServido::de_teste("<body></body>"),
            &processo,
            relacao
        )
        .is_err()
    );
}

#[derive(Default)]
struct EscopoDocumental {
    listas: usize,
    redirecionamentos: usize,
    cadastros: usize,
    url_com_unidade: usize,
    formulario_confere: usize,
    redirecionamento_confere: usize,
}

#[test]
#[ignore = "requer o acervo original em IES_ACERVO_CACHE"]
fn replay_escopo_de_comentarios_documentais() {
    use crate::consulta_do_controlador::id_decimal;
    use std::collections::BTreeMap;

    let mut contagens = BTreeMap::<String, EscopoDocumental>::new();
    let lidos = crate::cassette::acervo::percorrer(
        &["comentario_listar", "comentario_cadastrar"],
        |_, nome, json| {
            let instalacao = gravacao::instalacao(json).expect("instalação do acervo");
            for r in gravacao::respostas(json) {
                let formulario = match (r.metodo, r.operacao, r.status) {
                    ("GET", "comentario_listar", 200) => Some("frmComentarioLista"),
                    ("GET", "comentario_listar", 302) => None,
                    ("GET", "comentario_cadastrar", 200) => Some("frmComentarioCadastro"),
                    _ => continue,
                };
                let url = r.interacao["response"]["url"]
                    .as_str()
                    .expect("URL observada");
                let Ok(relacao) = id_decimal(url, RELACAO) else {
                    continue;
                };
                let processo = id_decimal(url, "id_procedimento").expect("processo da consulta");
                let contagem = contagens.entry(nome.to_owned()).or_default();
                match formulario {
                    Some("frmComentarioLista") => contagem.listas += 1,
                    Some(_) => contagem.cadastros += 1,
                    None => contagem.redirecionamentos += 1,
                }
                let Ok(unidade) = id_decimal(url, "infra_unidade_atual") else {
                    continue;
                };
                contagem.url_com_unidade += 1;
                if let Some(formulario) = formulario {
                    let html = HtmlServido::de_teste(
                        &html_da_resposta(r.interacao).expect("HTML do comentário"),
                    );
                    let dom = crate::tela_html::arvore(&html);
                    let mut forms = dom.com_id(formulario);
                    let action = forms.next().and_then(|form| form.atributo("action"));
                    if forms.next().is_none()
                        && action.is_some_and(|action| {
                            id_decimal(action, "id_procedimento") == Ok(processo)
                                && id_decimal(action, RELACAO) == Ok(relacao)
                                && id_decimal(action, "infra_unidade_atual") == Ok(unidade)
                        })
                    {
                        contagem.formulario_confere += 1;
                    }
                } else if gravacao::corpo(r.interacao).is_empty()
                    && url_do_cadastro(
                        &instalacao,
                        gravacao::localizacao(r.interacao),
                        url,
                        processo,
                        relacao,
                    )
                    .is_ok_and(|destino| id_decimal(&destino, "infra_unidade_atual") == Ok(unidade))
                {
                    contagem.redirecionamento_confere += 1;
                }
            }
        },
    );

    assert!(
        lidos > 0 && !contagens.is_empty(),
        "nenhuma gravação documental verificada"
    );
    println!("{lidos} cassettes conferidas");
    println!(
        "instalação | listas 200 | listas 302 | cadastros 200 | URL com unidade | formulário confere processo/relação/unidade | 302 confere processo/relação/unidade"
    );
    for (instalacao, c) in contagens {
        println!(
            "{instalacao} | {} | {} | {} | {} | {} | {}",
            c.listas,
            c.redirecionamentos,
            c.cadastros,
            c.url_com_unidade,
            c.formulario_confere,
            c.redirecionamento_confere,
        );
    }
}
