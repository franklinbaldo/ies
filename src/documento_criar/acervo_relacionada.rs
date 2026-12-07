//! Replay focal do documento relacionado a partir da oferta publicada no nó.
use super::{
    cadastro_oferece_salvar, conferir_cadastro, conferir_criacao, fluxo::CADASTRAR,
    redirecionamento_do_mesmo_controlador,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    barra_do_no, endereco::conferir_endereco_relativo_por, ler_arvore, nup_declarado_na_arvore,
};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    OperacaoDeFormulario, TelaServida, consulta_do_controlador, derivar_submissao,
    localizar_formulario,
};
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

const ACAO: AcaoDoSei = AcaoDoSei::PublicacaoGerarRelacionada;

fn oferta(html: &str, documento: &str) -> Option<String> {
    let barra = barra_do_no(html, documento).unwrap()?;
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let url = links.next()?.to_owned();
    assert!(links.next().is_none(), "oferta relacionada ambígua");
    Some(url)
}

#[test]
#[ignore = "exige o ZIP original em IES_ACERVO_CACHE"]
fn replay_original_documento_criar_relacionada_unb() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/documento-publicacao-relacionada-unb--d5d4ce4596d1.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&original.json).unwrap();
    let respostas = gravacao::respostas(&original.json);
    let [antes, formulario, post, depois] = &respostas[29..33] else {
        panic!("ciclo original incompleto");
    };
    for (etapa, esperada) in [
        (antes, ("GET", "procedimento_visualizar", 200)),
        (formulario, ("GET", ACAO.como_na_url(), 200)),
        (post, ("POST", ACAO.como_na_url(), 302)),
        (depois, ("GET", "procedimento_visualizar", 200)),
    ] {
        assert_eq!((etapa.metodo, etapa.operacao, etapa.status), esperada);
    }
    let processo = gravacao::id_procedimento(antes.interacao).unwrap();
    let ids = gravacao::parametro(formulario.interacao, "id_documento");
    let [origem] = ids.as_slice() else {
        panic!("ID do documento de origem ambíguo");
    };
    let html_antes = html_da_resposta(antes.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&html_antes).unwrap();
    let arvore_antes = ler_arvore(&html_antes, &nup, &processo).unwrap();
    assert!(arvore_antes.documentos.iter().any(|d| d.id == *origem));
    let sem_publicar = html_da_resposta(respostas[22].interacao).unwrap();
    assert!(oferta(&sem_publicar, origem).is_none());
    let href = oferta(&html_antes, origem).expect("oferta após publicação original");
    conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_procedimento", &processo).unwrap();
    let url =
        conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_documento", origem).unwrap();
    assert!(formulario.interacao["response"]["url"].as_str() == Some(url.as_str()));

    let html = HtmlServido::de_teste(&html_da_resposta(formulario.interacao).unwrap());
    let dom = arvore(&html);
    let form = localizar_formulario(&dom, "frmDocumentoCadastro").unwrap();
    let tipo = super::nome_visivel(&dom.com_id("lblSerieTitulo").next().unwrap().texto());
    let descricao = form
        .com_id("txtDescricao")
        .next()
        .unwrap()
        .atributo("value")
        .unwrap();
    assert!(
        descricao.is_empty(),
        "a UnB publicou a descrição inicial vazia"
    );
    conferir_cadastro(
        &html,
        &tipo,
        Some(descricao),
        Some(crate::dominio::NivelDeAcesso::Publico),
    )
    .unwrap();
    assert!(cadastro_oferece_salvar(&html));
    let action = form.atributo("action").unwrap();
    assert!(
        conferir_endereco_relativo_por(&instalacao, action, ACAO, "id_procedimento", &processo)
            .is_ok()
    );
    let (_, consulta) = action.split_once('?').unwrap();
    let consulta = ConsultaDoControlador::ler(consulta).unwrap();
    assert!(
        consulta.unico("id_documento").is_err(),
        "a ação de criação não carrega id_documento"
    );
    assert_eq!(consulta.unico("arvore"), Ok("1"));

    let mime = gravacao::mime(formulario.interacao);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    let operacao = OperacaoDeFormulario {
        acao: ACAO,
        ..CADASTRAR
    };
    let submissao = derivar_submissao(
        &operacao,
        &instalacao,
        &tela,
        None,
        &[
            ("hdnFlagDocumentoCadastro", "2"),
            ("rdoNivelAcesso", "0"),
            ("txtDescricao", descricao),
        ],
    )
    .unwrap();
    assert!(post.interacao["response"]["url"].as_str() == Some(submissao.url()));
    assert!(
        std::str::from_utf8(submissao.corpo())
            .unwrap()
            .split('&')
            .any(|par| par == "hdnFlagDocumentoCadastro=2")
    );

    let location = gravacao::localizacao(post.interacao).unwrap();
    let consulta =
        ConsultaDoControlador::ler(consulta_do_controlador(location, submissao.url()).unwrap())
            .unwrap();
    assert_eq!(
        consulta.acao(),
        Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
    );
    assert_eq!(consulta.acao_de_origem(), Ok(ACAO.como_na_url()));
    assert!(consulta.unico("id_procedimento") == Ok(processo.as_str()));
    assert_eq!(consulta.unico("atualizar_arvore"), Ok("1"));
    let id_novo = consulta.unico("id_documento").unwrap();
    assert!(
        id_novo != *origem
            && redirecionamento_do_mesmo_controlador(location, submissao.url(), id_novo)
    );

    let html_depois = html_da_resposta(depois.interacao).unwrap();
    let arvore_depois = ler_arvore(&html_depois, &nup, &processo).unwrap();
    let numero_novo = conferir_criacao(&arvore_antes.documentos, &arvore_depois.documentos, &tipo)
        .expect("releitura mantém os anteriores e acrescenta um novo documento do tipo");
    assert!(
        arvore_depois
            .documentos
            .iter()
            .any(|d| d.id == id_novo && d.numero_sei.as_deref() == Some(numero_novo.as_str()))
    );
}
