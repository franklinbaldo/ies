use super::{FLAG, FORMULARIO, SELECAO, aceitar, conferir_copia, controle, derivar};
use crate::arvore_processo::{ler_tela_do_processo, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::{TelaServida, localizar_formulario};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_duplicar::ler_oferta;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("HTML original")
}

#[test]
#[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
fn replay_confirmacao_seletiva_duplicar_processo_pen1() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [origem, get, envio, trabalho, destino] = [22, 26, 27, 28, 29].map(|n| &respostas[n - 1]);
    for (r, metodo, acao) in [
        (origem, "GET", "procedimento_visualizar"),
        (get, "GET", "procedimento_duplicar"),
        (envio, "POST", "procedimento_duplicar"),
        (trabalho, "GET", "procedimento_trabalhar"),
        (destino, "GET", "procedimento_visualizar"),
    ] {
        assert_eq!((r.metodo, r.operacao, r.status), (metodo, acao, 200));
    }
    let id = gravacao::id_procedimento(origem.interacao).unwrap();
    let origem = html(origem);
    let nup = nup_declarado_na_arvore(origem.as_str()).unwrap();
    let aceite = html(envio);
    let oferta = html(get);
    let documentos = ler_oferta(&oferta).unwrap();
    assert_eq!(documentos.len(), 2);
    let dom = arvore(&aceite);
    let form = localizar_formulario(&dom, FORMULARIO).unwrap();
    let selecionado = controle(form, SELECAO).unwrap().atributo("value").unwrap();
    let escolhido = documentos.iter().find(|doc| doc.id == selecionado).unwrap();
    let unidade = crate::controle_contexto::unidade_html(&arvore(&oferta)).unwrap();
    let tela = TelaServida {
        url: get.interacao["response"]["url"].as_str().unwrap(),
        html: &oferta,
        codificacao: codificacao_da_tela(&gravacao::mime(get.interacao)).unwrap(),
    };
    let derivado = derivar(&instalacao, &tela, &id, escolhido, unidade.as_deref()).unwrap();
    assert!(envio.interacao["response"]["url"].as_str() == Some(derivado.url()));
    let campos = derivado
        .nomes_dos_campos()
        .iter()
        .filter(|nome| nome.starts_with("chkInfraItem"));
    assert!(campos.eq([&escolhido.campo]));
    let corpo = std::str::from_utf8(derivado.corpo()).unwrap();
    for (nome, valor) in [
        (FLAG, "1"),
        (SELECAO, selecionado),
        (&escolhido.campo, selecionado),
    ] {
        let pares = corpo.split('&').filter_map(|par| par.split_once('='));
        assert!(
            pares
                .filter(|(chave, _)| *chave == nome)
                .map(|(_, dado)| dado)
                .eq([valor])
        );
    }
    let aceito = aceitar(&instalacao, &aceite, &id, escolhido).unwrap();
    assert!(trabalho.interacao["response"]["url"].as_str() == Some(aceito.url.as_str()));
    let tela_nova =
        ler_tela_do_processo(&instalacao, &html(trabalho), &aceito.id, unidade.as_deref()).unwrap();
    assert!(destino.interacao["response"]["url"].as_str() == Some(tela_nova.arvore.as_str()));
    assert!(conferir_copia(&html(destino), &aceito.id, &nup, &documentos, escolhido).is_ok());
    let outro = documentos
        .iter()
        .find(|doc| doc.id != escolhido.id)
        .unwrap();
    assert!(aceitar(&instalacao, &aceite, &id, outro).is_err());
}
