//! O GET autenticado inicial e a lista observada usam o fluxo do binário.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
fn catalogo_vazio_do_pen3_exige_area_sem_conteudo_e_contador_zero() {
    let html = "<form id='frmControlePrazoLista' method='post'>\
        <div id='divInfraAreaTabela'></div>\
        <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
        <input type='hidden' name='hdnInfraNroItens' value='0'>\
        <input type='hidden' name='hdnInfraItemId' value=''>\
        <input type='hidden' name='hdnInfraItens' value=''>\
        <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
        </form>";
    let (legenda, itens) = ler_pagina(&HtmlServido::de_teste(html)).unwrap();
    assert_eq!(legenda.total, 0);
    assert!(legenda.faixa.is_none());
    assert!(itens.is_empty());
    for divergente in [
        html.replace("value='0'", "value='2'"),
        html.replace(
            "id='divInfraAreaTabela'></div>",
            "id='divInfraAreaTabela'>Erro</div>",
        ),
        html.replace("name='hdnInfraNroItens'", "name='contador_ausente'"),
    ] {
        assert!(ler_pagina(&HtmlServido::de_teste(&divergente)).is_err());
    }
}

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
        let parametro = |chave| {
            let mut valores = gravacao::parametro(controle.interacao, chave).into_iter();
            let valor = valores.next().expect("contexto do Controle");
            assert!(valores.next().is_none());
            assert!(valor.bytes().all(|c| c.is_ascii_digit()));
            valor
        };
        let url = format!(
            "{}?acao=procedimento_controlar&infra_sistema={}&infra_unidade_atual={}&infra_hash={}",
            gravacao::url_sem_consulta(&verificada.json, controle.interacao),
            parametro("infra_sistema"),
            parametro("infra_unidade_atual"),
            "a".repeat(64)
        );
        let (_pasta, arquivo) = crate::pesquisa_web::fluxo::tests::cookie();
        let indice = crate::indice_local::IndiceLocal::em(
            arquivo.with_file_name("indice").join("ies.sqlite3"),
        );
        let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
        let colheita = Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), &url);
        let ler = |passos: &[(usize, u64)]| {
            let mut roteiro = passos.iter();
            let lista = ler_via(
                &url,
                &instalacao.url_base(),
                &cookie,
                None,
                &colheita,
                |alvo, _| {
                    let &(indice, status) = roteiro.next().expect("GET fora do orçamento");
                    let passo = respostas.iter().find(|r| r.passo == indice).unwrap();
                    assert_eq!((passo.metodo, passo.status), ("GET", 200));
                    let (caminho, query) = alvo.split_once('?').unwrap();
                    assert_eq!(
                        caminho,
                        gravacao::url_sem_consulta(&verificada.json, passo.interacao)
                    );
                    let parametros =
                        crate::consulta_do_controlador::ConsultaDoControlador::ler(query).unwrap();
                    assert_eq!(parametros.acao().unwrap(), passo.operacao);
                    Ok(RespostaWeb {
                        status_code: i32::try_from(status).unwrap(),
                        mime: gravacao::mime(passo.interacao),
                        content_length: None,
                        localizacao: None,
                        corpo: Cursor::new(gravacao::corpo(passo.interacao)),
                    })
                },
            )
            .unwrap();
            assert!(roteiro.next().is_none());
            assert_eq!(lista.requisicoes, passos.len());
            lista
        };
        let lista = ler(&[(0, 200), (passo_lista, 200)]);
        for passos in [
            &[(passo_lista, 200)][..],
            &[(passo_lista, 410), (0, 200), (passo_lista, 200)][..],
        ] {
            let reaproveitada = ler(passos);
            assert!(reaproveitada.unidade == lista.unidade);
            assert!(reaproveitada.itens == lista.itens);
            assert_eq!(reaproveitada.total_declarado, lista.total_declarado);
            assert_eq!(reaproveitada.faixa_observada, lista.faixa_observada);
        }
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
