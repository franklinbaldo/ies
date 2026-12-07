//! Evidência original de oferta, aceite e registro de envio no PEN1.
use super::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    barra_do_no, endereco::conferir_endereco_relativo_por, nup_declarado_na_arvore,
};
use crate::cassette::acervo::gravacao;
use crate::formulario_web::localizar_formulario;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

const ACAO: AcaoDoSei = AcaoDoSei::DocumentoEnviarEmail;
const ACEITE: &str =
    r"alert('E-mail enviado.\n\nVerifique posteriormente a caixa postal da unidade";

fn html(interacao: &serde_json::Value) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(interacao).expect("HTML gravado"))
}

fn conferir_endereco(
    instalacao: &Instalacao,
    url: &str,
    processo: &str,
    documento: &str,
) -> String {
    conferir_endereco_relativo_por(instalacao, url, ACAO, "id_procedimento", processo)
        .unwrap_or_else(|_| panic!("o link de e-mail deve pertencer ao processo"));
    conferir_endereco_relativo_por(instalacao, url, ACAO, "id_documento", documento)
        .unwrap_or_else(|_| panic!("o link de e-mail deve pertencer ao documento"))
}

fn link_da_janela(tela: &HtmlServido) -> String {
    let dom = arvore(tela);
    let chamadas: Vec<_> = dom
        .elementos("script")
        .filter_map(|n| {
            let texto = n.texto();
            let (_, funcao) = texto.split_once("function enviarEmailDocumento(){")?;
            let linha = funcao.trim_start().lines().next()?;
            let args = linha.strip_prefix("abrirJanela('")?;
            let (_, url) = args.split_once("','")?;
            let (href, _) = url.split_once('\'')?;
            Some(href.to_owned())
        })
        .collect();
    let [href] = chamadas.as_slice() else {
        panic!("uma única URL na função explicitamente publicada")
    };
    href.clone()
}

fn aceito(tela: &HtmlServido) -> bool {
    arvore(tela)
        .elementos("script")
        .any(|script| script.texto().contains(ACEITE))
}

#[test]
#[ignore = "requer a cassette PEN1 verificada em IES_ACERVO_CACHE"]
fn replay_documento_enviar_email_pen1_aceite_e_historico() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen1/documento-enviar-email-pen1--9d67c3f5a210.md");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let passo = |numero: usize, metodo, acao| {
        let r = respostas.get(numero - 1).expect("passo gravado");
        assert_eq!((r.metodo, r.operacao, r.status), (metodo, acao, 200));
        r.interacao
    };
    let rejeitado = passo(21, "POST", ACAO.como_na_url());
    let arvore_antes = passo(31, "GET", "procedimento_visualizar");
    let janela = passo(32, "GET", "arvore_visualizar");
    let formulario = passo(33, "GET", ACAO.como_na_url());
    let historico_antes = passo(35, "GET", "procedimento_consultar_historico");
    let resposta = passo(36, "POST", ACAO.como_na_url());
    let historico_apos = passo(38, "GET", "procedimento_consultar_historico");

    let processo = gravacao::id_procedimento(formulario).expect("ID do processo na oferta");
    let ids = gravacao::parametro(formulario, "id_documento");
    let [documento] = ids.as_slice() else {
        panic!("ID único na oferta de e-mail");
    };
    for r in [janela, resposta, rejeitado] {
        assert!(gravacao::id_procedimento(r).as_deref() == Some(processo.as_str()));
        assert!(gravacao::parametro(r, "id_documento") == [*documento]);
    }
    for r in [historico_antes, historico_apos] {
        assert!(gravacao::id_procedimento(r).as_deref() == Some(processo.as_str()));
    }

    let arvore_antes = html(arvore_antes);
    let barra = barra_do_no(arvore_antes.as_str(), documento)
        .unwrap_or_else(|_| panic!("barra documental ambígua"))
        .expect("barra do documento");
    let barra = arvore(&barra);
    assert_eq!(
        barra
            .elementos("a")
            .filter(|n| n.atributo("onclick") == Some("enviarEmailDocumento();"))
            .count(),
        1
    );
    let link = link_da_janela(&html(janela));
    let oferecido = conferir_endereco(&instalacao, &link, &processo, documento);
    assert!(formulario["response"]["url"].as_str() == Some(oferecido.as_str()));

    let tela = html(formulario);
    let dom = arvore(&tela);
    let form = localizar_formulario(&dom, "frmEmail").expect("formulário de e-mail original");
    assert!(
        form.atributo("method")
            .is_some_and(|m| m.eq_ignore_ascii_case("post"))
    );
    let post = conferir_endereco(
        &instalacao,
        form.atributo("action").expect("formulário sem action"),
        &processo,
        documento,
    );
    assert!(resposta["response"]["url"].as_str() == Some(post.as_str()));
    assert!(rejeitado["response"]["url"].as_str() == Some(post.as_str()));
    for campo in [
        "hdnDestinatario",
        "txtAssunto",
        "txaMensagem",
        "hdnFlagEmail",
    ] {
        assert_eq!(
            form.descendentes()
                .filter(|n| n.atributo("name") == Some(campo))
                .count(),
            1
        );
    }
    assert!(form.elementos("button").any(|botao| {
        botao.atributo("name") == Some("btnEnviar")
            && botao.atributo("type") == Some("button")
            && botao.atributo("onclick") == Some("submeterFormulario();")
            && !botao.presente("disabled")
    }));
    let remetentes: Vec<_> = form.com_id("selDe").collect();
    let [remetentes] = remetentes.as_slice() else {
        panic!("seletor único de remetentes");
    };
    assert!(remetentes.elementos("option").any(|opcao| {
        !opcao.presente("disabled") && opcao.atributo("value").is_some_and(|v| v.contains('@'))
    }));
    let recusado = html(rejeitado);
    assert!(!aceito(&recusado));
    assert!(arvore(&recusado).elementos("div").any(|n| {
        n.atributo("class")
            .is_some_and(|c| c.split_whitespace().any(|classe| classe == "alert-danger"))
    }));
    assert!(aceito(&html(resposta)));
    assert!(resposta["request"].get("body").is_none());

    let nup = nup_declarado_na_arvore(arvore_antes.as_str()).expect("NUP da árvore");
    let antes = crate::historico_processo::ler_andamentos(&html(historico_antes), &nup).unwrap();
    let apos = crate::historico_processo::ler_andamentos(&html(historico_apos), &nup).unwrap();
    assert_eq!(apos.tipo, antes.tipo);
    assert_eq!(apos.total_declarado, antes.total_declarado + 1);
    let mut novos = apos.itens;
    for anterior in antes.itens {
        let indice = novos
            .iter()
            .position(|n| n == &anterior)
            .expect("andamento original preservado");
        novos.remove(indice);
    }
    let [novo] = novos.as_slice() else {
        panic!("um novo andamento no histórico do mesmo processo");
    };
    let correspondencia = novo
        .descricao
        .strip_prefix("Envio de correspondência eletrônica ")
        .and_then(|d| d.strip_suffix(" (E-mail)"))
        .expect("andamento de envio de correspondência");
    assert!(!correspondencia.is_empty() && correspondencia.bytes().all(|b| b.is_ascii_digit()));
}
