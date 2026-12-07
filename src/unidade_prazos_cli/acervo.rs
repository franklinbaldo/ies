//! O GET autenticado inicial e a lista observada usam o fluxo do binário.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIPs públicos GO e UnB conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_prazos() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (origem, revisao, passo_lista, total, concluidos) in [
        ("go", "2ea07a6d26ed", 146, 37, 6),
        ("unb", "c15f49b7d3c8", 9, 10, 5),
    ] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{origem}/unidade-listagens-{origem}--{revisao}.md"
        ));
        let zip =
            ZipDoAcervo::ler(&cache.join(format!("todos-sei-cassettes-{origem}.zip"))).unwrap();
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
        let mut roteiro = [0, passo_lista]
            .into_iter()
            .zip(["procedimento_controlar", "controle_prazo_listar"]);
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
        assert_eq!(
            lista
                .itens
                .iter()
                .filter(|p| p.data_conclusao.is_some())
                .count(),
            concluidos
        );
        assert!(lista.itens.iter().all(|prazo| prazo.prazo_restante < 0));
        assert_eq!(lista.itens[0].processo.contains('/'), origem == "unb");
    }
}
