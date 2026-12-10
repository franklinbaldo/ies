use super::*;
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige o ZIP original em IES_ACERVO_CACHE"]
fn replay_original_agendamento_de_publicacao_unb() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/documento-publicacao-unb--5ea56c71de51.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&original.json).unwrap();
    let respostas = gravacao::respostas(&original.json);
    let [antes, form, post, depois, lista] = &respostas[24..29] else {
        panic!("ciclo de agendamento incompleto");
    };
    for (passo, esperado) in [
        (antes, ("GET", "procedimento_visualizar", 200)),
        (form, ("GET", AGENDAR.como_na_url(), 200)),
        (post, ("POST", AGENDAR.como_na_url(), 302)),
        (depois, ("GET", "procedimento_visualizar", 200)),
        (lista, ("GET", "publicacao_listar", 200)),
    ] {
        assert_eq!((passo.metodo, passo.operacao, passo.status), esperado);
    }
    let arvore_antes_url = antes.interacao["response"]["url"].as_str().unwrap();
    let arvore_depois_url = depois.interacao["response"]["url"].as_str().unwrap();
    assert!(
        arvore_antes_url == arvore_depois_url,
        "o agendamento relê a mesma URL assinada da árvore"
    );
    let processo = gravacao::id_procedimento(antes.interacao).unwrap();
    let ids = gravacao::parametro(form.interacao, "id_documento");
    let [id] = ids.as_slice() else {
        panic!("identidade do documento ambígua")
    };
    let arvore_antes = html_da_resposta(antes.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&arvore_antes).unwrap();
    let estrutura = ler_arvore(&arvore_antes, &nup, &processo).unwrap();
    let numero = estrutura
        .documentos
        .iter()
        .find(|d| d.id == *id)
        .unwrap()
        .numero_sei
        .as_deref()
        .unwrap();
    let doc = Documento {
        processo: &processo,
        id,
        numero,
    };
    let uri = oferta(&instalacao, &arvore_antes, doc).expect("oferta de agendamento");
    assert!(form.interacao["response"]["url"].as_str() == Some(uri.as_str()));

    let arvore_depois = html_da_resposta(depois.interacao).unwrap();
    let url_lista = link(&instalacao, &arvore_depois, doc.id, doc.processo).unwrap();
    assert!(lista.interacao["response"]["url"].as_str() == Some(url_lista.as_str()));
    assert!(oferta(&instalacao, &arvore_depois, doc).is_err());
    let html_lista = HtmlServido::de_teste(&html_da_resposta(lista.interacao).unwrap());
    let resultado = ler(&instalacao, &html_lista, (doc.id, doc.processo), doc.numero).unwrap();
    let [observado] = resultado.as_slice() else {
        panic!("a lista deve publicar uma única nova linha");
    };
    let pedido = Pedido {
        data: data_da_publicacao(&observado.data).unwrap().to_string(),
        resumo: &observado.resumo,
        veiculo: Some(&observado.veiculo),
        motivo: &observado.motivo,
    };
    let html = HtmlServido::de_teste(&html_da_resposta(form.interacao).unwrap());
    let unidade_arvore =
        gravacao::unidade_numerica_unica(antes.interacao["response"]["url"].as_str().unwrap());
    let dom_form = crate::tela_html::arvore(&html);
    let action_agendamento = localizar_formulario(&dom_form, "frmPublicacaoCadastro")
        .unwrap()
        .atributo("action")
        .unwrap();
    assert!(
        matches!(
            (
                unidade_arvore,
                gravacao::unidade_numerica_unica(action_agendamento)
            ),
            (Some(arvore), Some(formulario)) if arvore == formulario
        ),
        "unidade numérica da árvore e do formulário de agendamento deve coincidir"
    );

    let dom_lista = crate::tela_html::arvore(&html_lista);
    let action_lista = localizar_formulario(&dom_lista, "frmPublicacaoLista")
        .unwrap()
        .atributo("action")
        .unwrap();
    assert!(
        matches!(
            (
                gravacao::unidade_numerica_unica(
                    depois.interacao["response"]["url"].as_str().unwrap()
                ),
                gravacao::unidade_numerica_unica(action_lista),
                gravacao::unidade_numerica_unica(lista.interacao["response"]["url"].as_str().unwrap())
            ),
            (Some(arvore), Some(formulario), Some(get)) if arvore == formulario && formulario == get
        ),
        "unidade numérica da árvore, do formulário e do GET de lista deve coincidir"
    );

    let mime = gravacao::mime(form.interacao);
    let tela = TelaServida {
        url: &uri,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    let plano = preparar(&instalacao, &tela, doc, None, &pedido).unwrap();
    assert!(post.interacao["response"]["url"].as_str() == Some(plano.submissao.url()));
    let corpo = std::str::from_utf8(plano.submissao.corpo()).unwrap();
    assert!(
        corpo
            .split('&')
            .any(|p| p == "sbmCadastrarPublicacao=Salvar")
    );
    for (controle, oculto) in [
        ("txtDisponibilizacao=", "hdnDtaDisponibilizacao="),
        ("selVeiculoPublicacao=", "hdnIdVeiculoPublicacao="),
        ("selStaMotivo=", "hdnStaMotivo="),
    ] {
        let publicado = corpo
            .split('&')
            .find_map(|p| p.strip_prefix(controle))
            .unwrap();
        assert!(!publicado.is_empty());
        assert!(
            corpo
                .split('&')
                .any(|p| p.strip_prefix(oculto) == Some(publicado))
        );
    }
    aceite(
        gravacao::localizacao(post.interacao).unwrap(),
        plano.submissao.url(),
        doc,
    )
    .unwrap();
    conferir_lista(
        &instalacao,
        &html_lista,
        doc,
        &plano.veiculo,
        &plano.motivo,
        &pedido,
    )
    .unwrap();
}
