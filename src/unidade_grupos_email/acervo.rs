//! O GET autenticado inicial e a lista observada usam o fluxo do binário.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIPs públicos PEN1, UFRJ e lote GO conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_grupos_email() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (origem, card, arquivo, total) in [
        (
            "pen1",
            "grupo-email-obter-pen1--1cac91db77f7",
            "todos-sei-cassettes-pen1.zip",
            1,
        ),
        (
            "ufrj",
            "grupo-email-obter-ufrj--b0f54cadb77d",
            "todos-sei-cassettes-ufrj.zip",
            2,
        ),
        (
            "go",
            "grupo-email-ciclo-go--4c17b6f4a7a8",
            "lote-c7a4af8d9d70ddc3.zip",
            0,
        ),
    ] {
        let card =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("cassettes/{origem}/{card}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(arquivo)).unwrap();
        let verificada = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(verificada.instalacao, origem);
        let instalacao = gravacao::instalacao(&verificada.json).unwrap();
        let respostas = gravacao::respostas(&verificada.json);
        let controle = respostas.iter().find(|r| r.passo == 0).unwrap();
        let url = format!(
            "{}?acao=procedimento_controlar&infra_hash={}",
            gravacao::url_sem_consulta(&verificada.json, controle.interacao),
            "a".repeat(64)
        );
        let mut roteiro = [0, 1]
            .into_iter()
            .zip(["procedimento_controlar", "grupo_email_listar"]);
        let lista = ler_via(
            &url,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            |alvo, _| {
                let (indice, acao) = roteiro.next().expect("dois GETs");
                let passo = respostas.iter().find(|r| r.passo == indice).unwrap();
                assert_eq!(
                    (passo.operacao, passo.metodo, passo.status),
                    (acao, "GET", 200)
                );
                let (caminho, query) = alvo.split_once('?').unwrap();
                assert_eq!(
                    caminho,
                    gravacao::url_sem_consulta(&verificada.json, passo.interacao)
                );
                let parametros =
                    crate::consulta_do_controlador::ConsultaDoControlador::ler(query).unwrap();
                assert_eq!(parametros.acao().unwrap(), acao);
                Ok(RespostaWeb {
                    status_code: i32::try_from(passo.status).unwrap(),
                    mime: gravacao::mime(passo.interacao),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(gravacao::corpo(passo.interacao)),
                })
            },
        )
        .unwrap();
        assert!(roteiro.next().is_none());
        assert!(!lista.unidade.is_empty());
        assert_eq!((lista.total_declarado, lista.itens.len()), (total, total));
        assert_eq!(lista.faixa_observada, None);
        match origem {
            "pen1" => assert!(lista.itens[0].descricao.is_empty()),
            "ufrj" => assert!(lista.itens.iter().any(|item| !item.descricao.is_empty())),
            _ => {}
        }
    }
}
