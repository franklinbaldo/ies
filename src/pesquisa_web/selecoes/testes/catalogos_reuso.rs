use super::*;

#[test]
#[ignore = "exige o ZIP público do PEN3 no cache do acervo"]
fn replay_catalogos_reusam_as_duas_ofertas_do_mesmo_formulario() {
    use crate::colheita_do_controle::Colheita;
    use crate::indice_local::IndiceLocal;

    let dados = cassette(
        "pen3",
        "cassettes/pen3/cadastro-busca-pen3--ed36615e4ba4.md",
    );
    let passos = gravacao::respostas(&dados);
    let [
        controle,
        form_assunto,
        assunto,
        form_contato,
        contato,
        form_vazio,
        vazio,
    ] = passos.as_slice()
    else {
        panic!("sequência do cadastro de pesquisa");
    };
    let (_pasta, arquivo) = cookie();
    let cookie = CookieDaSessao::ler(&arquivo);
    let instalacao = gravacao::instalacao(&dados).unwrap();
    let origem = instalacao.url_base();
    let url = controle.interacao["response"]["url"].as_str().unwrap();
    let sessao = SessaoDaBusca {
        url_do_controle: url,
        origem: &origem,
        cookie: &cookie,
        controle_do_relogin: None,
    };
    let indice = IndiceLocal::em(arquivo.parent().unwrap().join("indice/ies.sqlite3"));
    for guardar in [false, true] {
        let colheita = if guardar {
            Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), url)
        } else {
            Colheita::nenhuma()
        };
        let mut unidade = None;
        let mut total = 0;
        for (catalogo, form, resposta, multiplo, indice_inicial) in [
            (
                CatalogoDaPesquisa::Assunto,
                form_assunto,
                assunto,
                false,
                true,
            ),
            (
                CatalogoDaPesquisa::Contato,
                form_contato,
                contato,
                true,
                false,
            ),
            (CatalogoDaPesquisa::Contato, form_vazio, vazio, true, false),
        ] {
            let quente = guardar && !indice_inicial;
            let respostas = if quente {
                [resposta].into_iter().collect()
            } else {
                [controle, form, resposta].into()
            };
            let mut roteiro = Roteiro {
                respostas,
                multiplo,
            };
            let obtido = buscar_sugestoes(
                &sessao,
                unidade.as_deref(),
                catalogo,
                TERMO,
                &colheita,
                &mut roteiro,
            )
            .unwrap();
            assert!(roteiro.respostas.is_empty());
            assert_eq!(obtido.requisicoes, if quente { 1 } else { 3 });
            assert!(
                obtido.sugestoes == crate::pesquisa_web::contato::itens(&html(resposta)).unwrap()
            );
            total += obtido.requisicoes;
            unidade = Some(obtido.unidade);
        }
        assert_eq!(total, if guardar { 5 } else { 9 });
        eprintln!("indice={guardar}: {total} requisições em assunto, contato e contato");
    }
}
