use super::tests::{Roteiro, controle_com_menu, cookie, ok};
use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::IndiceLocal;
use crate::pesquisa_web::tests_fixtures::{
    ORIGEM, numero, resultado, tela_de_pesquisa, url_controle,
};
use crate::tela_html::HtmlServido;

#[test]
fn pagina_dois_colhe_os_links_de_processo_das_duas_respostas_sem_get_extra() {
    let (_pasta, arquivo) = cookie();
    let indice = IndiceLocal::em(arquivo.with_file_name("indice").join("ies.sqlite3"));
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let url = url_controle();
    let colheita = Colheita::do_cookie(&indice, &instalacao, "PHPSESSID=SINTETICO", &url);
    colheita.colher(&HtmlServido::de_teste(&controle_com_menu()), None);
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: ORIGEM,
        cookie: &CookieDaSessao::ler(&arquivo),
        controle_do_relogin: None,
    };
    let pedido = PedidoDeBusca {
        termo: "00001",
        pagina: Some(2),
        unidade: None,
    };
    let mut rede = Roteiro::novo(vec![
        ok(tela_de_pesquisa()),
        ok(resultado("00001", 1, 10, "20").replace(
            "id_procedimento=1002",
            "id_procedimento=1002&id_documento=42",
        )),
        ok(resultado("00001", 11, 20, "20").replace(
            "id_procedimento=1012&infra_sistema=100000100",
            "id_procedimento=1012&infra_sistema=2",
        )),
    ]);
    let busca = buscar_colhendo::<EmProcessos, _>(&sessao, &pedido, &colheita, &mut rede).unwrap();
    assert_eq!(busca.requisicoes, 3);
    for (linha, id) in [(1, "1001"), (11, "1011")] {
        assert_eq!(
            indice.id_por_nup(&instalacao, &numero(linha)).as_deref(),
            Some(id)
        );
        assert!(
            colheita
                .link(AcaoDoSei::ProcedimentoTrabalhar, id)
                .is_some()
        );
    }
    for (linha, id) in [(2, "1002"), (12, "1012")] {
        assert!(indice.id_por_nup(&instalacao, &numero(linha)).is_none());
        assert!(
            colheita
                .link(AcaoDoSei::ProcedimentoTrabalhar, id)
                .is_none()
        );
    }
    let outra_geracao = Colheita::do_cookie(&indice, &instalacao, "PHPSESSID=OUTRO", &url);
    assert!(
        outra_geracao
            .link(AcaoDoSei::ProcedimentoTrabalhar, "1011")
            .is_none()
    );
}
