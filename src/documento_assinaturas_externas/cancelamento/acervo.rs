use super::*;
use crate::cassette::{
    ZipDoAcervo, acervo::gravacao, archive_filename, conferir_cassette_ate, html_da_resposta,
};
use crate::formulario_web::CodificacaoDaTela;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_cancelamento_de_assinatura_externa_ufrj_no_acervo() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [lista, modal, post, releitura, nova_releitura] =
        [32, 33, 34, 35, 37].map(|passo| respostas.get(passo - 1).expect("passo"));
    for (resposta, esperado) in [
        (lista, ("GET", "assinatura_externa_gerenciar", 200)),
        (modal, ("GET", "assinatura_externa_cancelar", 200)),
        (post, ("POST", "assinatura_externa_cancelar", 200)),
        (releitura, ("GET", "assinatura_externa_gerenciar", 200)),
        (nova_releitura, ("GET", "assinatura_externa_gerenciar", 200)),
    ] {
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            esperado
        );
    }
    let documentos = gravacao::parametro(modal.interacao, "id_documento");
    let processos = gravacao::parametro(modal.interacao, "id_procedimento");
    let acessos = gravacao::parametro(modal.interacao, "id_acesso_externo");
    let ([documento], [processo], [acesso]) = (
        documentos.as_slice(),
        processos.as_slice(),
        acessos.as_slice(),
    ) else {
        panic!("identidades de cancelamento ausentes");
    };
    let alvo = Alvo {
        documento,
        processo,
        acesso,
    };
    let html = |resposta: &gravacao::Resposta<'_>| {
        HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML do acervo"))
    };
    let anterior = html(lista);
    let itens =
        super::super::ler(&instalacao, &anterior, alvo.identidade()).expect("lista inicial");
    assert!(alvo.selecionar(&itens).unwrap().cancelamento.is_empty());
    let url = alvo
        .oferta(&instalacao, &anterior)
        .unwrap()
        .expect("oferta do modal");
    assert!(modal.interacao["response"]["url"].as_str() == Some(url.as_str()));
    let html_modal = html(modal);
    let tela = TelaServida {
        url: &url,
        html: &html_modal,
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let envio = alvo
        .derivar(&instalacao, &tela, "Correção de ensaio")
        .expect("formulário de cancelamento");
    assert!(post.interacao["response"]["url"].as_str() == Some(envio.url()));
    let url_lista = lista.interacao["response"]["url"].as_str().unwrap();
    assert!(releitura.interacao["response"]["url"].as_str() == Some(url_lista));
    for campo in ["infra_sistema", "infra_unidade_atual"] {
        let esperado = crate::consulta_do_controlador::id_decimal(url_lista, campo)
            .expect("escopo numérico do gerenciador");
        assert!(
            [&url, envio.url()].iter().all(|endereco| {
                crate::consulta_do_controlador::id_decimal(endereco, campo) == Ok(esperado)
            }),
            "{campo} deve coincidir no gerenciador, no modal e na submissão"
        );
    }
    // O acervo preservou o formulário e a resposta do POST. O corpo é derivado do formulário.
    let corpo = std::str::from_utf8(envio.corpo()).expect("formulário codificado");
    let pares: Vec<_> = corpo.split('&').collect();
    assert!(pares.contains(&"txaMotivo=Corre%E7%E3o+de+ensaio"));
    assert!(pares.contains(&"sbmSalvar=Salvar"));
    assert_eq!(pares.len(), 2);
    alvo.conferir_resposta(&instalacao, &html(post))
        .expect("janela de retorno gravada");
    let primeiro = alvo
        .releitura(&instalacao, &itens, &html(releitura), Some(url_lista))
        .expect("releitura gravada");
    let depois = alvo
        .releitura(&instalacao, &itens, &html(nova_releitura), Some(url_lista))
        .expect("releitura após nova árvore");
    assert!(primeiro == depois);
    assert!(
        alvo.releitura(&instalacao, &itens, &anterior, Some(url_lista))
            .is_err()
    );
    assert!(
        Alvo {
            acesso: "0",
            ..alvo
        }
        .conferir_resposta(&instalacao, &html(post))
        .is_err()
    );
}
