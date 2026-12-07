use super::{
    Campo, FonteDasPropriedades, PropriedadesLidas, TelaServida, ler_propriedades, preparar,
};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::localizar_formulario;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("HTML publicado decodificável")
}

fn cadastro(
    resposta: &gravacao::Resposta<'_>,
    (nup, id): (&str, &str),
    metodo: &str,
) -> PropriedadesLidas {
    assert_eq!(
        (resposta.operacao, resposta.metodo, resposta.status),
        ("procedimento_alterar", metodo, 200)
    );
    assert!(gravacao::id_procedimento(resposta.interacao).as_deref() == Some(id));
    ler_propriedades(&html(resposta), nup, id, FonteDasPropriedades::Alterar)
        .expect("cadastro publicado legível")
}

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_tipo_alterar_pen1_no_acervo() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let card = raiz.join("cassettes/pen1/processo-alterar-tipo-pen1--ffba49819352.md");
    let cache =
        PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("diretório de cassettes"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let passo = |numero: usize| {
        respostas
            .iter()
            .find(|resposta| resposta.passo + 1 == numero)
            .unwrap()
    };
    let tela_inicial = passo(12);
    let recarga = passo(13);
    let redirecionamento = passo(14);
    let id = gravacao::id_procedimento(tela_inicial.interacao).unwrap();
    let html_inicial = html(tela_inicial);
    let dom = arvore(&html_inicial);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro").unwrap();
    let nup = form
        .com_id("hdnProtocoloFormatado")
        .next()
        .and_then(|campo| campo.atributo("value"))
        .expect("NUP no formulário");
    let identidade = (nup, id.as_str());
    let antes = cadastro(tela_inicial, identidade, "GET");
    let recarregado = cadastro(recarga, identidade, "POST");
    assert!(antes.id_tipo != recarregado.id_tipo);
    let mut esperado = antes.clone();
    esperado.id_tipo.clone_from(&recarregado.id_tipo);
    esperado.tipo.clone_from(&recarregado.tipo);
    assert!(recarregado == esperado);
    let html_recarga = html(recarga);
    let dom = arvore(&html_recarga);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro").unwrap();
    assert!(
        form.com_id("hdnFlagProcedimentoCadastro")
            .next()
            .and_then(|campo| campo.atributo("value"))
            == Some("1")
    );
    assert_eq!(
        (
            redirecionamento.operacao,
            redirecionamento.metodo,
            redirecionamento.status
        ),
        ("procedimento_alterar", "POST", 302)
    );
    assert!(gravacao::id_procedimento(redirecionamento.interacao).as_deref() == Some(id.as_str()));
    let location = gravacao::localizacao(redirecionamento.interacao).expect("Location publicado");
    let (_, consulta) = location.split_once('?').expect("consulta no Location");
    let alvo = ConsultaDoControlador::ler(consulta).expect("consulta válida");
    assert!(alvo.unico("acao") == Ok("arvore_visualizar"));
    assert!(alvo.unico("id_procedimento") == Ok(id.as_str()));
    assert!(recarga.interacao["request"].get("body_base64").is_none());
    assert!(
        redirecionamento.interacao["request"]
            .get("body_base64")
            .is_none()
    );
    for numero in [15, 17, 19] {
        assert!(cadastro(passo(numero), identidade, "GET") == esperado);
    }

    // Deriva localmente a recarga. O corpo original do POST não integra o acervo.
    let mime = gravacao::mime(tela_inicial.interacao);
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap();
    let tela = TelaServida {
        url: tela_inicial.interacao["response"]["url"].as_str().unwrap(),
        html: &html_inicial,
        codificacao,
    };
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let tipo = format!("{}#{}", recarregado.id_tipo, recarregado.tipo);
    let (_, derivada) = preparar(&instalacao, &tela, nup, &id, Campo::Tipo, &tipo, None)
        .expect("derivação local da recarga");
    let corpo = std::str::from_utf8(derivada.corpo()).unwrap();
    assert!(
        corpo
            .split('&')
            .any(|par| par == "hdnFlagProcedimentoCadastro=1")
    );
    let seletor = format!("selTipoProcedimento={}", recarregado.id_tipo);
    assert!(corpo.split('&').any(|par| par == seletor));

    let tela = TelaServida {
        url: recarga.interacao["response"]["url"].as_str().unwrap(),
        html: &html_recarga,
        codificacao,
    };
    let (_, salvar) = preparar(
        &instalacao,
        &tela,
        nup,
        &id,
        Campo::Especificacao,
        &esperado.especificacao,
        None,
    )
    .expect("derivação local do salvar");
    let corpo = std::str::from_utf8(salvar.corpo()).unwrap();
    assert!(
        corpo
            .split('&')
            .any(|par| par == "hdnFlagProcedimentoCadastro=2")
    );
}
