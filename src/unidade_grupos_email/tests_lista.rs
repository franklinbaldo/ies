use super::*;
use crate::tela_html::HtmlServido;
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};

const ORIGEM: &str = "https://sei.exemplo.gov.br/sei";
const COOKIE: &str = "PHPSESSID=SINTETICO";

fn controle() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>\
         <a href='controlador.php?acao=grupo_email_listar&amp;infra_sistema=100000100\
         &amp;infra_unidade_atual=110000001&amp;infra_hash={}'>Grupos de e-mail</a>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         </body></html>",
        "a".repeat(64)
    )
}

fn pagina(unidade: &str) -> String {
    format!(
        "<a id='lnkInfraUnidade'>{unidade}</a>\
         <form id='frmGrupoEmailLista'><table summary='Tabela de Grupos de E-mail.'>\
         <caption>Lista de Grupos de E-mail. (1 registro):</caption>\
         <tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>\
         <tr><td><input type='checkbox' value='007'></td><td>Grupo A</td>\
         <td>Envios internos</td><td></td></tr></table></form>"
    )
}

fn resposta(html: String) -> RespostaWeb<Cursor<Vec<u8>>> {
    RespostaWeb {
        status_code: 200,
        mime: "text/html; charset=utf-8".into(),
        content_length: None,
        localizacao: None,
        corpo: Cursor::new(html.into_bytes()),
    }
}

fn preparar_indice() -> (std::path::PathBuf, IndiceLocal, String) {
    static SEQUENCIA: AtomicUsize = AtomicUsize::new(0);
    let pasta = std::env::temp_dir().join(format!(
        "ies-grupo-email-{}-{}",
        std::process::id(),
        SEQUENCIA.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let indice = IndiceLocal::em(pasta.join("indice/links.sqlite3"));
    let controle_url = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "b".repeat(64)
    );
    (pasta, indice, controle_url)
}

fn comando(indice: &IndiceLocal, controle_url: &str, telas: Vec<String>) -> Lista {
    let colheita = Colheita::do_cookie(
        indice,
        &crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap(),
        COOKIE,
        controle_url,
    );
    let mut telas = telas.into_iter();
    let mut pedidos = 0;
    let lista = ler_listagem_via(
        controle_url,
        ORIGEM,
        &CookieDaSessao::sintetico(COOKIE),
        None,
        &colheita,
        |_, _| {
            pedidos += 1;
            Ok(resposta(telas.next().expect("resposta prevista")))
        },
    )
    .unwrap();
    assert!(telas.next().is_none());
    assert_eq!(usize::from(lista.requisicoes), pedidos);
    lista
}

#[test]
fn lista_frio_quente_e_fallback_preservam_unidade_e_itens() {
    let (pasta, indice, controle_url) = preparar_indice();
    let fria = comando(&indice, &controle_url, vec![controle(), pagina("TESTE")]);
    assert_eq!(fria.requisicoes, 2);
    assert_eq!(fria.unidade, "TESTE");

    let quente = comando(&indice, &controle_url, vec![pagina("TESTE")]);
    assert_eq!(quente.requisicoes, 1);
    assert_eq!(quente.unidade, "TESTE");
    assert_eq!(quente.total_declarado, fria.total_declarado);
    assert_eq!(quente.itens.len(), fria.itens.len());
    assert_eq!(quente.itens[0].id, fria.itens[0].id);
    assert_eq!(quente.itens[0].nome, fria.itens[0].nome);
    assert_eq!(
        serde_json::to_value(&quente).unwrap(),
        serde_json::to_value(&fria).unwrap()
    );

    let fallback = comando(
        &indice,
        &controle_url,
        vec![pagina("OUTRA"), controle(), pagina("TESTE")],
    );
    assert_eq!(fallback.requisicoes, 3);
    assert_eq!(fallback.unidade, "TESTE");
    assert_eq!(fallback.total_declarado, fria.total_declarado);
    assert_eq!(fallback.itens[0].id, fria.itens[0].id);
    assert_eq!(
        serde_json::to_value(&fallback).unwrap(),
        serde_json::to_value(&fria).unwrap()
    );
    let _ = std::fs::remove_dir_all(pasta);
}

#[test]
fn resposta_quente_sem_unidade_publicada_e_descartada() {
    let (pasta, indice, controle_url) = preparar_indice();
    let _fria = comando(&indice, &controle_url, vec![controle(), pagina("TESTE")]);
    let colheita = Colheita::do_cookie(
        &indice,
        &crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap(),
        COOKIE,
        &controle_url,
    );
    assert!(
        colheita
            .link_da_unidade(AcaoDoSei::GrupoEmailListar, Some("TESTE"))
            .is_some()
    );
    let hot = HtmlServido::de_teste(&pagina("OUTRA"));
    assert!(lista_na_unidade(&hot, "TESTE".into()).is_err());
    let _ = std::fs::remove_dir_all(pasta);
}
