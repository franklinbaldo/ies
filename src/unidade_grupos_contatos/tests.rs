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
fn lista_reaproveita_o_menu_e_recupera_oferta_de_unidade_divergente() {
    use crate::colheita_do_controle::Colheita;
    use crate::indice_local::IndiceLocal;
    use crate::transporte::{RespostaWeb, sessao::CookieDaSessao};
    use std::io::Cursor;

    let origem = "https://sei.test/sei";
    let instalacao = Instalacao::interpretar(origem).unwrap();
    let url = format!("{CONTROLE}&infra_hash={}", "b".repeat(64));
    let cookie = CookieDaSessao::sintetico("PHPSESSID=SINTETICO");
    let (_pasta, arquivo) = crate::pesquisa_web::fluxo::tests::cookie();
    let indice = IndiceLocal::em(arquivo.with_file_name("indice").join("ies.sqlite3"));
    let colheita = Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), &url);
    let ctrl = controle(&menu());
    let catalogo = lista(&tabela("Lista de Grupos de Contatos (1 registro):", "007"));
    let outro = HtmlServido::de_teste(&catalogo.as_str().replace("TESTE", "OUTRA"));
    let lista_url = format!("{origem}/{}", menu().replace("&amp;", "&"));
    let comparar = |roteiro: &[(&str, &HtmlServido)]| {
        let mut passos = roteiro.iter();
        let (unidade, lista, requisicoes) = web::ler_listagem_via(
            &url,
            origem,
            &cookie,
            Some("TESTE"),
            &colheita,
            |alvo, _| {
                let &(prevista, tela) = passos.next().expect("GET fora do orçamento");
                assert_eq!(alvo, prevista);
                Ok(RespostaWeb {
                    status_code: 200,
                    mime: "text/html; charset=utf-8".to_owned(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(tela.as_str().as_bytes().to_vec()),
                })
            },
        )
        .unwrap();
        assert!(passos.next().is_none());
        assert_eq!(usize::from(requisicoes), roteiro.len());
        (unidade, serde_json::to_value(lista).unwrap())
    };
    let fria = comparar(&[(&url, &ctrl), (&lista_url, &catalogo)]);
    assert_eq!(fria, comparar(&[(&lista_url, &catalogo)]));
    assert_eq!(
        fria,
        comparar(&[(&lista_url, &outro), (&url, &ctrl), (&lista_url, &catalogo)])
    );
}

#[test]
fn area_vazia_paginacao_e_id_divergente_sao_recusados() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = web::Contexto::do_controle(&instalacao, CONTROLE).unwrap();
    let ler_area = |area: &str| ler(&instalacao, &lista(area), "TESTE", &contexto);
    assert!(matches!(ler_area(""), Err(ErroLista::VazioNaoComprovado)));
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
fn lista_vazia_exige_formulario_e_comandos_no_mesmo_contexto() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = web::Contexto::do_controle(&instalacao, CONTROLE).unwrap();
    let base = menu();
    let novo = base.replace("grupo_contato_listar&amp;", "grupo_contato_cadastrar&amp;");
    let fechar = base.replace("grupo_contato_listar&amp;", "principal&amp;");
    let pagina = |botao_fechar: &str, campo_extra: &str| {
        format!(
            r#"<a id="lnkInfraUnidade">TESTE</a><div id="divInfraBarraLocalizacao">{TITULO}</div>
        <form id="{FORM}" method="post" action="{base}">
          <input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="1">
          <div id="divInfraBarraComandosSuperior">
            <button type="button" id="btnNovo" value="Novo" onclick="location.href='{novo}'">Novo</button>
            {botao_fechar}
          </div>
          <div id="divInfraAreaTabela"></div>
          <input type="hidden" id="hdnInfraSelecoes" name="hdnInfraSelecoes" value="Infra">
          {campo_extra}
        </form>"#
        )
    };
    let botao = format!(
        r#"<button type="button" id="btnFechar" value="Fechar" onclick="location.href='{fechar}'">Fechar</button>"#
    );
    let ler_pagina = |texto: &str| {
        ler(
            &instalacao,
            &HtmlServido::de_teste(texto),
            "TESTE",
            &contexto,
        )
    };
    let lista = ler_pagina(&pagina(&botao, "")).unwrap();
    assert_eq!(
        serde_json::to_value(lista).unwrap(),
        serde_json::json!({"total_declarado":0,"total_observado":0,"faixa_observada":null,"grupos":[]})
    );
    for pagina in [
        pagina("", ""),
        pagina(
            &botao.replace("infra_unidade_atual=20", "infra_unidade_atual=21"),
            "",
        ),
        pagina(
            &botao,
            r#"<input type="hidden" id="hdnInfraNroItens" name="hdnInfraNroItens" value="0">"#,
        ),
        pagina(&botao, "<table></table>"),
    ] {
        assert!(matches!(
            ler_pagina(&pagina),
            Err(ErroLista::VazioNaoComprovado)
        ));
    }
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
