//! Replay ponta a ponta do leitor, com três GETs gravados em Goiás.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIP público de Goiás conferido em IES_ACERVO_CACHE"]
fn replay_grupos_bloco_go() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let card = raiz.join("cassettes/go/grupo-bloco-ciclo-go--d36dfa53eaf9.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let zip = ZipDoAcervo::ler(&cache.join("lote-c7a4af8d9d70ddc3.zip")).unwrap();
    let verificada = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    assert_eq!(verificada.instalacao, "go");
    let instalacao = gravacao::instalacao(&verificada.json).unwrap();
    let respostas = gravacao::respostas(&verificada.json);
    let controle = respostas.iter().find(|r| r.passo == 2).unwrap();
    let url = format!(
        "{}?acao=procedimento_controlar&infra_hash={}",
        gravacao::url_sem_consulta(&verificada.json, controle.interacao),
        "a".repeat(64)
    );
    let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
    let mut roteiro = [2, 3, 4].into_iter().zip([
        "procedimento_controlar",
        "bloco_assinatura_listar",
        "grupo_bloco_listar",
    ]);
    let lista = ler_via(&url, &instalacao.url_base(), &cookie, None, |alvo, _| {
        let (indice, acao) = roteiro.next().expect("somente os três GETs observados");
        let passo = respostas.iter().find(|r| r.passo == indice).unwrap();
        assert_eq!(
            (passo.operacao, passo.metodo, passo.status),
            (acao, "GET", 200)
        );
        let (caminho, query) = alvo.split_once('?').unwrap();
        assert_eq!(
            caminho,
            gravacao::url_sem_consulta(&verificada.json, passo.interacao)
        );
        let parametros = crate::consulta_do_controlador::ConsultaDoControlador::ler(query).unwrap();
        assert_eq!(parametros.acao().unwrap(), acao);
        Ok(RespostaWeb {
            status_code: i32::try_from(passo.status).unwrap(),
            mime: gravacao::mime(passo.interacao),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(gravacao::corpo(passo.interacao)),
        })
    })
    .unwrap();
    assert!(roteiro.next().is_none());
    assert!(!lista.unidade.is_empty());
    assert_eq!((lista.total_declarado, lista.itens.len()), (10, 10));
    assert_eq!(lista.faixa_observada, None);

    for (indice, total) in [(12, 11), (30, 10)] {
        let passo = respostas.iter().find(|r| r.passo == indice).unwrap();
        assert_eq!(
            (passo.operacao, passo.metodo, passo.status),
            ("grupo_bloco_listar", "GET", 200)
        );
        let html =
            HtmlServido::de_teste(&crate::cassette::html_da_resposta(passo.interacao).unwrap());
        conferir_unidade(&html, &lista.unidade).unwrap();
        let (legenda, itens) = ler_pagina(&html).unwrap();
        assert_eq!((legenda.total, itens.len()), (total, total));
    }
}

#[test]
fn recusa_identidade_duplicada_ou_contagem_parcial() {
    let id =
        "<tr><td><input type='checkbox' value='007'></td><td data-label='Nome'>Grupo A</td></tr>";
    for linhas in [id.to_owned(), format!("{id}{id}")] {
        let html = HtmlServido::de_teste(&format!(
            "<form id='frmGrupoBlocoLista'><table><caption>Lista de Grupos de Blocos (2 registros):</caption>{linhas}</table></form>"
        ));
        assert!(ler_pagina(&html).is_err());
    }
}

#[test]
fn area_vazia_sem_contador_declarado_nao_e_catalogo_vazio() {
    let html = HtmlServido::de_teste(
        "<form id='frmGrupoBlocoLista' method='post'>\
        <div id='divInfraAreaTabela'></div><input type='hidden' name='hdnInfraTipoPagina' value='1'>\
        <input type='hidden' name='hdnInfraItens' value=''>\
        <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
        <input type='hidden' name='hdnInfraItemId' value=''></form>",
    );
    assert!(ler_pagina(&html).is_err());
}

#[test]
fn pagina_parcial_valida_nao_prova_ausencia_no_catalogo() {
    let html = HtmlServido::de_teste(
        "<form id='frmGrupoBlocoLista'><table>\
         <caption>Lista de Grupos de Blocos (3 registros - 2 a 3):</caption>\
         <tr><td><input type='checkbox' value='007'></td><td data-label='Nome'>Grupo A</td></tr>\
         <tr><td><input type='checkbox' value='7'></td><td data-label='Nome'>Grupo  A</td></tr>\
         </table></form>",
    );
    let (legenda, itens) = ler_pagina(&html).unwrap();
    assert_eq!(legenda.total, 3);
    assert_eq!(
        legenda.faixa,
        Some(crate::legenda::Faixa { inicio: 2, fim: 3 })
    );
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0].id, "007");
    assert_eq!(itens[1].id, "7");
    assert_eq!(itens[0].nome, itens[1].nome);
}
