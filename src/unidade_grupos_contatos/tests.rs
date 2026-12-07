use super::*;

const CONTROLE: &str = "https://sei.test/sei/controlador.php?acao=procedimento_controlar&infra_sistema=10&infra_unidade_atual=20";

fn menu() -> String {
    format!(
        "controlador.php?acao=grupo_contato_listar&amp;infra_sistema=10&amp;infra_unidade_atual=20&amp;infra_hash={}",
        "a".repeat(64)
    )
}

fn controle(link: &str) -> HtmlServido {
    HtmlServido::de_teste(&format!(
        "<a id='lnkInfraUnidade'>TESTE</a><input id='hdnTipoVisualizacao' value='R'>
        <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>
        <table id='tblProcessosGerados'><caption>0 registros:</caption></table>
        <a href='{link}'>Grupos de Contatos</a>"
    ))
}

fn lista(area: &str) -> HtmlServido {
    HtmlServido::de_teste(&format!(
        "<a id='lnkInfraUnidade'>TESTE</a><div id='divInfraBarraLocalizacao'>{TITULO}</div>
        <form id='{FORM}' action='{}'>
        <div id='divInfraAreaTabela'>{area}</div></form>",
        menu()
    ))
}

fn tabela(caption: &str, id_detalhe: &str) -> String {
    format!("<input type='hidden' id='hdnInfraNroItens' value='1'>
        <table summary='{TABELA}'><caption>{caption}</caption>
        <tr><th></th><th>Nome</th><th>Ações</th></tr>
        <tr><td><input type='checkbox' value='007'></td><td>Gestão &amp; Cadastro</td>
        <td><a href='controlador.php?acao=grupo_contato_consultar&amp;id_grupo_contato={id_detalhe}&amp;infra_hash={}'>Consultar</a></td></tr></table>", "c".repeat(64))
}

#[test]
fn lista_em_um_get_preserva_id_lexical_e_nome() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let (unidade, lida) = web::ler_com(
        &instalacao,
        CONTROLE,
        &controle(&menu()),
        Some("TESTE"),
        |url| {
            assert!(url == format!("https://sei.test/sei/{}", menu().replace("&amp;", "&")));
            Ok(lista(&tabela(
                "Lista de Grupos de Contatos (1 registro):",
                "007",
            )))
        },
    )
    .unwrap();
    assert_eq!(unidade, "TESTE");
    assert_eq!(
        serde_json::to_value(lida).unwrap(),
        serde_json::json!({
            "total_declarado": 1, "total_observado": 1, "faixa_observada": {"inicio": 1, "fim": 1},
            "grupos": [{"id": "007", "nome": "Gestão & Cadastro"}]
        })
    );
}

#[test]
fn paginacao_e_id_divergente_sao_recusados() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = web::Contexto::do_controle(&instalacao, CONTROLE).unwrap();
    let ler_area = |area: &str| ler(&instalacao, &lista(area), "TESTE", &contexto);
    assert!(matches!(
        ler_area(&tabela("Lista de Grupos de Contatos (1 registro):", "008")),
        Err(ErroLista::LinhaNaoReconhecida)
    ));
    assert!(matches!(
        ler_area(&tabela(
            "Lista de Grupos de Contatos (2 registros - 1 a 1):",
            "007"
        )),
        Err(ErroLista::PaginacaoNaoSuportada)
    ));
}

#[test]
fn menu_ausente_ou_de_outra_unidade_recusa_antes_de_consultar() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let consultar = |_: &str| panic!("a recusa deve acontecer no Controle");
    let ausente = web::ler_com(&instalacao, CONTROLE, &controle("#"), None, consultar);
    assert!(matches!(ausente, Err(web::ErroLeitura::MenuNaoOferecido)));
    let outro = menu().replace("infra_unidade_atual=20", "infra_unidade_atual=30");
    let divergente = web::ler_com(&instalacao, CONTROLE, &controle(&outro), None, consultar);
    assert!(matches!(
        divergente,
        Err(web::ErroLeitura::MenuNaoReconhecido)
    ));
}

#[test]
fn consulta_recusa_link_de_outra_unidade_antes_do_get_de_detalhes() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let tabela = tabela("Lista de Grupos de Contatos (1 registro):", "007").replace(
        "id_grupo_contato=007",
        "id_grupo_contato=007&amp;infra_sistema=10&amp;infra_unidade_atual=30",
    );
    let mut chamadas = 0;
    let resultado = consulta::obter_com(
        &instalacao,
        CONTROLE,
        &controle(&menu()),
        None,
        "007",
        |_| {
            chamadas += 1;
            assert_eq!(chamadas, 1, "só o GET da lista");
            Ok(lista(&tabela))
        },
    );
    assert_eq!(chamadas, 1);
    assert_eq!(
        resultado.err().unwrap().to_string(),
        "Link de consulta publicado para outro contexto de unidade"
    );
}

#[test]
fn catalogo_vazio_sem_contador_preserva_zero_e_nao_inventa_faixa() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = web::Contexto::do_controle(&instalacao, CONTROLE).unwrap();
    let ler_html = |html: &HtmlServido| ler(&instalacao, html, "TESTE", &contexto);
    let lida = ler_html(&lista(" \n ")).unwrap();
    assert_eq!(
        serde_json::to_value(lida).unwrap(),
        serde_json::json!({
            "total_declarado": 0, "total_observado": 0,
            "faixa_observada": null, "grupos": []
        })
    );
    for extra in [
        "<input type='hidden' id='hdnInfraNroItens' value='0'>",
        "<input type='hidden' name='hdnInfraNroItens' value='3'>",
        "<input type='hidden' id='hdnInfraNroItens' value='3' disabled>",
        "<table summary='Tabela de Grupos de Contatos.'></table>",
    ] {
        let html = format!(
            "<a id='lnkInfraUnidade'>TESTE</a><div id='divInfraBarraLocalizacao'>{TITULO}</div>
             <form id='{FORM}' action='{}'><div id='divInfraAreaTabela'></div>{extra}</form>",
            menu()
        );
        assert!(matches!(
            ler_html(&HtmlServido::de_teste(&html)),
            Err(ErroLista::VazioNaoComprovado)
        ));
    }
    assert!(matches!(
        ler_html(&lista("<span></span>")),
        Err(ErroLista::TabelaNaoReconhecida)
    ));
    assert!(matches!(
        ler_html(&lista("</div><div id='divInfraAreaTabela'>")),
        Err(ErroLista::TelaNaoReconhecida)
    ));
    assert!(matches!(
        ler_html(&lista("</div><div id='hdnInfraPaginaAtual'>")),
        Err(ErroLista::PaginacaoNaoSuportada)
    ));
}
