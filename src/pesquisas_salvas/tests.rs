use super::*;

#[test]
fn lista_recusa_zero_sem_aviso_e_inconsistencia_de_contagem() {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = Contexto {
        sistema: "100",
        unidade: "007",
    };
    let hash = "a".repeat(64);
    let zero = format!(
        r#"<h1 id="divInfraBarraLocalizacao">Selecionar Pesquisa</h1>
           <form id="frmPesquisaLista" method="post" action="controlador.php?acao=pesquisa_selecionar&infra_sistema=100&infra_unidade_atual=007&infra_hash={hash}">
           <input type="hidden" id="hdnInfraNroItens" value="0">
           <div id="divInfraAreaTabela"><label class="infraLabelTabelaNenhumRegistro">Nenhum registro encontrado.</label></div></form>"#
    );
    let ler = |s: &str| ler_lista(&origem, contexto, &HtmlServido::de_teste(s));
    assert!(ler(&zero).unwrap().is_empty());
    assert!(matches!(
        ler(&zero.replace("Nenhum registro encontrado.", "")),
        Err(Erro::VazioNaoComprovado)
    ));
    assert!(matches!(
        ler(&zero.replace("value=\"0\"", "value=\"2\"")),
        Err(Erro::TabelaNaoReconhecida)
    ));
    assert!(matches!(
        ler(&zero.replace("infra_unidade_atual=007", "infra_unidade_atual=7")),
        Err(Erro::Endereco(_))
    ));
}

#[test]
fn seletor_exige_uma_acao_publicada_da_mesma_unidade() {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let contexto = Contexto {
        sistema: "100",
        unidade: "007",
    };
    let hash = "a".repeat(64);
    let bom = format!(
        r#"<button type="button" onclick="infraAbrirJanelaModal('controlador.php?acao=pesquisa_selecionar&tipo_selecao=1&infra_sistema=100&infra_unidade_atual=007&infra_hash={hash}',700,550)">Pesquisar</button>"#
    );
    let link = |html: &str| link_do_seletor(&origem, contexto, &HtmlServido::de_teste(html));
    assert!(link(&bom).is_ok());
    assert!(matches!(
        link(&format!("{bom}{bom}")),
        Err(Erro::SeletorAusenteOuAmbiguo)
    ));
    assert!(link(&bom.replace("tipo_selecao=1", "tipo_selecao=2")).is_err());
    assert!(link(&bom.replace("controlador.php", "https://outro.test/controlador.php")).is_err());
}
