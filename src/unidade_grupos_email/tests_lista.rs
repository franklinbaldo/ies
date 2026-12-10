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
         <td>Envios internos</td><td><a href='controlador.php?acao=grupo_email_consultar&amp;id_grupo_email=007&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'>Consultar</a></td></tr></table></form>",
        "c".repeat(64)
    )
}

fn detalhe() -> String {
    "<a id='lnkInfraUnidade'>TESTE</a><div id='divInfraBarraLocalizacao'>Consultar Grupo de E-mail</div>\
     <form id='frmGrupoCadastro' action='controlador.php?acao=grupo_email_consultar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001'><input type='hidden' name='hdnIdGrupoEmail' value='007'>\
     <input type='text' name='txtNome' value='Grupo A'><textarea name='txaDescricao'>Envios internos</textarea>\
     <input type='hidden' name='hdnEnderecosEletronicos' value='1±a@b.test±Equipe'></form>".into()
}

#[test]
fn consulta_por_id_reusa_a_oferta_de_listagem_e_rejeita_detalhe_de_outra_unidade() {
    let (pasta, indice, controle_url) = preparar_indice();
    let instalacao = crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap();
    let colheita = Colheita::do_cookie(&indice, &instalacao, COOKIE, &controle_url);
    let lista = comando(&indice, &controle_url, vec![controle(), pagina("TESTE")]);
    assert_eq!(lista.requisicoes, 2);
    let consultar = |telas: Vec<String>| {
        let mut telas = telas.into_iter();
        let mut acoes = Vec::new();
        let detalhes = super::consulta::obter_via(
            &controle_url,
            ORIGEM,
            &CookieDaSessao::sintetico(COOKIE),
            Some("TESTE"),
            "007",
            &colheita,
            |url, _| {
                let consulta = url.split_once('?').unwrap().1;
                let consulta =
                    crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta).unwrap();
                acoes.push(consulta.acao().unwrap().to_owned());
                Ok(resposta(telas.next().expect("tela prevista")))
            },
        )
        .unwrap();
        assert!(telas.next().is_none());
        (serde_json::to_value(detalhes).unwrap(), acoes)
    };
    let (antes, acoes) = consultar(vec![pagina("TESTE"), detalhe()]);
    assert_eq!(acoes, ["grupo_email_listar", "grupo_email_consultar"]);

    super::consulta::colher_ofertas(&lista, &instalacao, &colheita);
    let (depois, acoes) = consultar(vec![detalhe()]);
    assert_eq!(depois, antes);
    assert_eq!(acoes, ["grupo_email_consultar"]);

    let divergente = detalhe().replace(
        "infra_unidade_atual=110000001",
        "infra_unidade_atual=110000002",
    );
    let (fallback, acoes) = consultar(vec![divergente, pagina("TESTE"), detalhe()]);
    assert_eq!(fallback, antes);
    assert_eq!(
        acoes,
        [
            "grupo_email_consultar",
            "grupo_email_listar",
            "grupo_email_consultar"
        ]
    );
    assert!(
        colheita
            .link(AcaoDoSei::GrupoEmailConsultar, "007")
            .is_none()
    );
    let _ = std::fs::remove_dir_all(pasta);
}

fn obter_sintetico(
    controle_url: &str,
    colheita: &Colheita<'_>,
    respostas: Vec<String>,
) -> (super::consulta::Detalhes, usize) {
    let mut respostas = respostas.into_iter();
    let mut pedidos = 0;
    let detalhes = super::consulta::obter_via(
        controle_url,
        ORIGEM,
        &CookieDaSessao::sintetico(COOKIE),
        None,
        "007",
        colheita,
        |url, _| {
            pedidos += 1;
            if url.contains("acao=grupo_email_consultar") {
                Ok(resposta(detalhe()))
            } else {
                Ok(resposta(respostas.next().expect("resposta prevista")))
            }
        },
    )
    .unwrap();
    assert!(respostas.next().is_none());
    (detalhes, pedidos)
}

#[test]
fn obter_cai_de_tres_para_dois_gets_e_descarta_lista_invalida() {
    let (pasta, indice, controle_url) = preparar_indice();
    let colheita = Colheita::do_cookie(
        &indice,
        &crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap(),
        COOKIE,
        &controle_url,
    );
    let (frio, gets_frios) =
        obter_sintetico(&controle_url, &colheita, vec![controle(), pagina("TESTE")]);
    assert_eq!(gets_frios, 3);
    let (quente, gets_quentes) = obter_sintetico(&controle_url, &colheita, vec![pagina("TESTE")]);
    assert_eq!(gets_quentes, 2);
    assert_eq!(
        serde_json::to_value(&quente).unwrap(),
        serde_json::to_value(&frio).unwrap()
    );

    let (fallback, gets_fallback) = obter_sintetico(
        &controle_url,
        &colheita,
        vec![pagina("OUTRA"), controle(), pagina("TESTE")],
    );
    assert_eq!(gets_fallback, 4);
    assert_eq!(
        serde_json::to_value(&fallback).unwrap(),
        serde_json::to_value(&frio).unwrap()
    );
    let _ = std::fs::remove_dir_all(pasta);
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
