//! O leitor da CLI percorre as cinco respostas originais da UnB, sem HTTP externo.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate, html_da_resposta};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIP público UnB conferido em IES_ACERVO_CACHE"]
fn replay_original_caixa_marcador_unb() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let card = raiz.join("cassettes/unb/marcador-listar-processos-unb--c1e9af3ecd35.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let zip = ZipDoAcervo::ler(&cache.join("todos-sei-cassettes-unb.zip")).unwrap();
    let conferida = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    assert_eq!(conferida.instalacao, "unb");
    let instalacao = gravacao::instalacao(&conferida.json).unwrap();
    let respostas = gravacao::respostas(&conferida.json);
    assert_eq!(respostas.len(), 5);
    let telas: Vec<_> = respostas
        .iter()
        .zip(["GET", "GET", "POST", "POST", "GET"])
        .map(|(passo, metodo)| {
            assert_eq!(
                (passo.metodo, passo.operacao, passo.status),
                (metodo, "procedimento_controlar", 200)
            );
            HtmlServido::de_teste(&html_da_resposta(passo.interacao).unwrap())
        })
        .collect();
    let [inicio, por_marcadores, filtrada, retorno, releitura] = telas.as_slice() else {
        panic!("sequência original da UnB")
    };
    let atual = unidade(inicio, None).unwrap();
    for tela in [por_marcadores, filtrada, retorno, releitura] {
        unidade(tela, Some(&atual)).unwrap();
    }
    let inicial = filtro(inicio).unwrap();
    let menu = filtro(por_marcadores).unwrap();
    assert_eq!(menu.campo, inicial.campo);
    assert!(inicial.anterior.is_empty());
    assert_eq!(menu.anterior, inicial.anterior);
    let id = valor(filtrada, &menu.campo).unwrap();
    let item = marcador(por_marcadores, &id).unwrap();
    let leitura = ler_filtrada(filtrada, &atual, &menu.campo, &item).unwrap();
    assert!(leitura.completa);
    assert_eq!(item.processos_declarados, 2);
    assert_eq!(leitura.recebidos.total_declarado, 1);
    assert_eq!(leitura.gerados.total_declarado, 1);
    for tela in [retorno, releitura] {
        confirmar_visao_por_marcadores(tela).unwrap();
        assert_eq!(valor(tela, &menu.campo).unwrap(), inicial.anterior);
    }
    let resposta_menu = respostas[1].interacao;
    let url = gravacao::url_sem_consulta(&conferida.json, resposta_menu);
    let mime = gravacao::mime(resposta_menu);
    let tela = TelaServida {
        url: &url,
        html: por_marcadores,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    for (acao, valor, tipo_esperado) in [
        (&menu.filtrar, id.as_str(), false),
        (&menu.limpar, "", true),
    ] {
        let envio = derivar_submissao_com_action(
            &OPERACAO,
            &instalacao,
            &tela,
            Some(&atual),
            &[(&menu.campo, valor)],
            Some(acao),
        )
        .unwrap();
        assert!(envio.nomes_dos_campos().contains(&menu.campo));
        assert_eq!(envio.url().contains("tipo_filtro=M"), tipo_esperado);
        let corpo = std::str::from_utf8(envio.corpo()).expect("formulário codificado em ASCII");
        assert!(
            corpo
                .split('&')
                .any(|campo| campo == format!("{}={valor}", menu.campo))
        );
    }
}
