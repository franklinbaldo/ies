use super::tests::{COOKIE, ORIGEM, UNIDADE_ID, hash, indice, instalacao, pagina_r, url_controle};
use super::*;
use crate::tela_html::HtmlServido;

#[test]
fn listas_reusam_oferta_da_mesma_unidade_e_descartam_link_desmentido() {
    let (_pasta, indice) = indice();
    let origem = instalacao();
    let controle = url_controle();
    let colheita = Colheita::do_cookie(&indice, &origem, COOKIE, &controle);
    for acao in [
        AcaoDoSei::LixeiraListar,
        AcaoDoSei::ProcedimentoSobrestadoListar,
        AcaoDoSei::MarcadorListar,
    ] {
        let destino = |sistema: &str| {
            format!(
                "controlador.php?acao={}&infra_sistema={sistema}&infra_unidade_atual={UNIDADE_ID}&infra_hash={}",
                acao.como_na_url(),
                hash('c')
            )
        };
        let com_menu = |href: &str| {
            HtmlServido::de_teste(&pagina_r(&[], &[]).replace(
                "</body>",
                &format!("<a href='{}'>Lista</a></body>", href.replace('&', "&amp;")),
            ))
        };

        colheita.colher(&com_menu(&destino("99")), None);
        assert!(colheita.link_da_unidade(acao, None).is_none());
        let href = destino("100000100");
        colheita.colher(&com_menu(&href), None);
        let link = format!("{ORIGEM}/{href}");
        assert!(colheita.link_da_unidade(acao, Some("OUTRA")).is_none());
        assert!(
            Colheita::do_cookie(&indice, &origem, "PHPSESSID=NOVO", &controle)
                .link_da_unidade(acao, None)
                .is_none()
        );
        let mut gets = 0;
        let atendida = colheita
            .tentar_lista(
                acao,
                None,
                |url| {
                    gets += 1;
                    assert_eq!(url, link);
                    Ok(HtmlServido::de_teste(
                        "<a id='lnkInfraUnidade'>UNIDADE TESTE</a>",
                    ))
                },
                |html, nome| {
                    let dom = crate::tela_html::arvore(&html);
                    (crate::controle_contexto::unidade_html(&dom)
                        .unwrap()
                        .as_deref()
                        == Some(nome))
                    .then_some(0)
                },
            )
            .unwrap();
        assert_eq!(gets, 1);
        assert_eq!(atendida, Some(("UNIDADE TESTE".to_owned(), 0)));
        let atualizada = link.replace(&hash('c'), &hash('d'));
        let consulta_atrasada = colheita
            .tentar_lista::<_, ()>(
                acao,
                None,
                |url| {
                    assert!(url == link, "a consulta partiu da oferta anterior");
                    colheita.guardar_menu_contextual(acao, &atualizada, "UNIDADE TESTE");
                    Ok(HtmlServido::de_teste(""))
                },
                |_, _| None,
            )
            .unwrap();
        assert!(consulta_atrasada.is_none());
        assert!(
            colheita
                .link_da_unidade(acao, None)
                .is_some_and(|(url, _)| url == atualizada),
            "a falha da oferta anterior deve preservar a oferta atualizada"
        );

        let desmentida = colheita
            .tentar_lista::<_, ()>(acao, None, |_| Ok(HtmlServido::de_teste("")), |_, _| None)
            .unwrap();
        assert!(desmentida.is_none());
        assert!(colheita.link_da_unidade(acao, None).is_none());
    }
}
