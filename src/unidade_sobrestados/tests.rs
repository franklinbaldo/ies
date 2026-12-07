use super::*;

fn tela(total: usize, area: &str) -> HtmlServido {
    HtmlServido::de_teste(&format!(
        "<a id='lnkInfraUnidade'>TESTE</a>
         <div id='divInfraBarraLocalizacao'><h1>Processos Sobrestados</h1></div>
         <form id='{FORMULARIO}'>
         <input id='hdnInfraPaginaAtual' value='0'>
         <input id='hdnInfraNroItens' value='{total}'>
         <div id='divInfraAreaPaginacaoSuperior'></div>
         <div id='{AREA}'>{area}</div>
         <div id='divInfraAreaPaginacaoInferior'></div></form>"
    ))
}

fn tabela(legenda: &str, id: &str) -> String {
    let titulos = COLUNAS.map(|coluna| format!("<th>{coluna}</th>")).join("");
    format!(
        "<table summary='Tabela de Processos.'><caption>{legenda}</caption><tr>{titulos}</tr>
         <tr><td><input type='checkbox' value='{id}'></td>
         <td><a onclick=\"abrirProcesso('controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_sobrestado_listar&amp;id_procedimento=007');\">00001.000001/2026-01</a></td>
         <td>usuário-teste</td><td>21/10/2026 09:15:00</td><td>Revisão &amp; instrução</td>
         <td>&nbsp;</td><td></td></tr></table>"
    )
}

#[test]
fn le_os_campos_e_confere_a_contagem_e_a_identidade_da_linha() {
    let html = tabela("Lista de Processos (1 registro):", "007");
    let lista = ler(&tela(1, &html), "TESTE").unwrap();
    assert_eq!(
        serde_json::to_value(lista).unwrap(),
        serde_json::json!({
            "total_declarado": 1,
            "total_observado": 1,
            "faixa_observada": {"inicio": 1, "fim": 1},
            "sobrestados": [{
                "id": "007", "numero": "00001.000001/2026-01", "usuario": "usuário-teste",
                "data_sobrestamento": "21/10/2026 09:15:00", "motivo": "Revisão & instrução",
                "vinculacao": null
            }]
        })
    );
    assert!(matches!(
        ler(&tela(2, &html), "TESTE"),
        Err(ErroLista::ContagemDivergente)
    ));
    let outro = tabela("Lista de Processos (1 registro):", "008");
    assert!(matches!(
        ler(&tela(1, &outro), "TESTE"),
        Err(ErroLista::LinhaNaoReconhecida)
    ));
    let pagina = tabela("Lista de Processos (2 registros - 1 a 1):", "007");
    assert!(matches!(
        ler(&tela(1, &pagina), "TESTE"),
        Err(ErroLista::PaginacaoNaoSuportada)
    ));
}

#[test]
fn zero_exige_a_mensagem_original_dentro_do_formulario_da_unidade() {
    for rotulo in [
        format!("<label>{VAZIO}</label>"),
        format!("<label class='infraLabelTabelaNenhumRegistro'>{VAZIO}</label>"),
    ] {
        let lista = ler(&tela(0, &rotulo), "TESTE").unwrap();
        assert_eq!(lista.total_declarado, 0);
        assert_eq!(lista.faixa_observada, None);
        assert!(lista.sobrestados.is_empty());
        assert!(matches!(
            ler(&tela(0, &rotulo), "OUTRA"),
            Err(ErroLista::UnidadeDivergente)
        ));
        assert!(matches!(
            ler(&tela(1, &rotulo), "TESTE"),
            Err(ErroLista::TabelaOuVazioNaoConfirmados)
        ));
    }
    for sem_prova in [
        String::new(),
        format!("<span>{VAZIO}</span>"),
        format!("<label>{VAZIO}</label><table></table>"),
    ] {
        assert!(matches!(
            ler(&tela(0, &sem_prova), "TESTE"),
            Err(ErroLista::TabelaOuVazioNaoConfirmados)
        ));
    }
}

#[test]
fn recusa_menu_de_outra_origem_ou_unidade_antes_do_get_da_lista() {
    let origem = crate::instalacao::Instalacao::interpretar("https://sei.test/sei").unwrap();
    let url_controle = "https://sei.test/sei/controlador.php?acao=procedimento_controlar&infra_sistema=12&infra_unidade_atual=34";
    let hash = "b".repeat(64);
    for (prefixo, id_unidade) in [("https://outra.test/sei/", "34"), ("", "56")] {
        let controle = HtmlServido::de_teste(&format!(
            "<a id='lnkInfraUnidade'>TESTE</a>
             <input id='hdnTipoVisualizacao' value='R'>
             <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>
             <table id='tblProcessosGerados'><caption>0 registros:</caption></table>
             <a href='{prefixo}controlador.php?acao=procedimento_sobrestado_listar&amp;infra_sistema=12&amp;infra_unidade_atual={id_unidade}&amp;infra_hash={hash}'>Processos Sobrestados</a>"
        ));
        let erro = web::ler_com(&origem, url_controle, &controle, Some("TESTE"), |_| {
            panic!("o href divergente não pode ser consultado")
        })
        .unwrap_err();
        assert!(matches!(erro, web::ErroLeitura::LinkNaoReconhecido));
    }
}
