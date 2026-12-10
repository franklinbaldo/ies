//! Evidência original de oferta, aceite e registro de envio no PEN1.
use super::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::arvore_processo::nup_declarado_na_arvore;
use crate::cassette::acervo::gravacao;
use crate::documento_email::web::{self, ACAO, Email};
use crate::formulario_web::{TelaServida, localizar_formulario};
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(interacao: &serde_json::Value) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(interacao).expect("HTML gravado"))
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
    let janela_gravada = passo(32, "GET", "arvore_visualizar");
    let formulario = passo(33, "GET", ACAO.como_na_url());
    let historico_antes = passo(35, "GET", "procedimento_consultar_historico");
    let resposta = passo(36, "POST", ACAO.como_na_url());
    let historico_apos = passo(38, "GET", "procedimento_consultar_historico");

    let processo = gravacao::id_procedimento(formulario).expect("ID do processo na oferta");
    let ids = gravacao::parametro(formulario, "id_documento");
    let [documento] = ids.as_slice() else {
        panic!("ID único na oferta de e-mail");
    };
    for r in [janela_gravada, resposta, rejeitado] {
        assert!(gravacao::id_procedimento(r).as_deref() == Some(processo.as_str()));
        assert!(gravacao::parametro(r, "id_documento") == [*documento]);
    }
    for r in [historico_antes, historico_apos] {
        assert!(gravacao::id_procedimento(r).as_deref() == Some(processo.as_str()));
    }

    let arvore_antes = html(arvore_antes);
    let alvo = (processo.as_str(), *documento);
    let janela = web::janela(&instalacao, &arvore_antes, alvo)
        .unwrap_or_else(|_| panic!("a oferta de envio deve selecionar o documento"));
    assert!(janela_gravada["response"]["url"].as_str() == Some(janela.as_str()));
    let oferecido = web::link_do_formulario(&instalacao, &html(janela_gravada), alvo)
        .unwrap_or_else(|_| panic!("a janela deve apontar o formulário"));
    assert!(formulario["response"]["url"].as_str() == Some(oferecido.as_str()));

    let tela = html(formulario);
    let dom = arvore(&tela);
    let form = localizar_formulario(&dom, "frmEmail").expect("formulário de e-mail original");
    assert!(
        form.atributo("method")
            .is_some_and(|m| m.eq_ignore_ascii_case("post"))
    );
    let post = web::conferir_endereco(
        &instalacao,
        form.atributo("action").expect("formulário sem action"),
        alvo,
    )
    .unwrap_or_else(|_| panic!("action de e-mail deve manter identidade"));
    assert!(resposta["response"]["url"].as_str() == Some(post.as_str()));
    assert!(rejeitado["response"]["url"].as_str() == Some(post.as_str()));
    let controle = respostas[0].interacao["response"]["url"]
        .as_str()
        .expect("URL do Controle original");
    for campo in ["infra_sistema", "infra_unidade_atual"] {
        use crate::consulta_do_controlador::id_decimal;
        let esperado = id_decimal(controle, campo).expect("escopo do Controle");
        assert!(
            id_decimal(&oferecido, campo) == Ok(esperado)
                && id_decimal(&post, campo) == Ok(esperado),
            "oferta e action do e-mail devem confirmar o escopo"
        );
    }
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
    let de = remetentes
        .elementos("option")
        .filter(|n| !n.presente("disabled"))
        .filter_map(|n| n.atributo("value"))
        .find(|v| v.contains('@'))
        .expect("remetente oferecido");
    let unidade =
        crate::controle_contexto::unidade_html(&arvore(&html(respostas[0].interacao))).unwrap();
    let submissao = web::derivar(
        &instalacao,
        &TelaServida {
            url: &oferecido,
            html: &tela,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(
                formulario,
            ))
            .unwrap(),
        },
        alvo,
        unidade.as_deref(),
        &Email {
            de,
            para: "ensaio@example.test",
            assunto: "Conferência",
            mensagem: "Mensagem de ensaio",
        },
    )
    .unwrap_or_else(|_| panic!("a CLI deve derivar o envio a partir da tela original"));
    assert!(submissao.url() == post);
    let campos = submissao.nomes_dos_campos();
    for necessario in [
        "selDe",
        "hdnDestinatario",
        "txtAssunto",
        "txaMensagem",
        "hdnFlagEmail",
        "hdnDocumentos",
    ] {
        assert_eq!(campos.iter().filter(|n| **n == necessario).count(), 1);
    }
    let recusado = html(rejeitado);
    assert!(!web::aceita(&recusado));
    assert!(arvore(&recusado).elementos("div").any(|n| {
        n.atributo("class")
            .is_some_and(|c| c.split_whitespace().any(|classe| classe == "alert-danger"))
    }));
    assert!(web::aceita(&html(resposta)));
    assert!(resposta["request"].get("body").is_none());

    let nup = nup_declarado_na_arvore(arvore_antes.as_str()).expect("NUP da árvore");
    let antes = crate::historico_processo::ler_andamentos(&html(historico_antes), &nup).unwrap();
    let apos = crate::historico_processo::ler_andamentos(&html(historico_apos), &nup).unwrap();
    assert!(web::novo_registro(antes, apos).is_ok());
}
