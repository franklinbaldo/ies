//! Replay focal do documento relacionado a partir da oferta publicada no nó.
use super::relacionada::{ACAO, cadastro, oferta, submissao};
use super::{conferir_criacao, redirecionamento_do_mesmo_controlador};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    endereco::conferir_endereco_relativo_por, ler_arvore, nup_declarado_na_arvore,
};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{TelaServida, consulta_do_controlador};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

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
    assert!(oferta(&sem_publicar, origem).unwrap().is_none());
    let href = oferta(&html_antes, origem)
        .unwrap()
        .expect("oferta após publicação original");
    conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_procedimento", &processo).unwrap();
    let url =
        conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_documento", origem).unwrap();
    assert!(formulario.interacao["response"]["url"].as_str() == Some(url.as_str()));

    let html = HtmlServido::de_teste(&html_da_resposta(formulario.interacao).unwrap());
    let (tipo, descricao) = cadastro(&instalacao, &html, &processo, origem).unwrap();
    assert!(
        descricao.is_empty(),
        "a UnB publicou a descrição inicial vazia"
    );
    assert!(cadastro(&instalacao, &html, &processo, "0").is_err());

    let mime = gravacao::mime(formulario.interacao);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    let submissao = submissao(&instalacao, &tela, None, &descricao).unwrap();
    assert!(post.interacao["response"]["url"].as_str() == Some(submissao.url()));
    let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
    for (nome, esperado) in [
        ("hdnFlagDocumentoCadastro", "2"),
        ("rdoTextoInicial", "N"),
        ("rdoNivelAcesso", "0"),
        ("hdnIdDocumento", *origem),
        ("hdnIdProcedimento", processo.as_str()),
    ] {
        assert!(
            corpo
                .split('&')
                .any(|par| par.split_once('=') == Some((nome, esperado))),
            "Campo {nome} divergente no corpo derivado"
        );
    }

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
