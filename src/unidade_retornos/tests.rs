//! Testes estruturais de leitura mensal de retornos.
use super::*;

fn tabela(situacao: &str, numero: &str, unidade: &str) -> String {
    format!(
        "<table summary='{situacao}'><caption>1 registro:</caption><thead><tr><th>Processo</th><th>Unidade</th><th>Data Programada</th><th>Data de Retorno Efetiva</th><th>Prazo Restante</th></tr></thead><tbody><tr><td><a>{numero}</a></td><td>{unidade}</td><td>15/10/2026</td><td></td><td></td></tr></tbody></table>"
    )
}
#[test]
fn mes_com_duas_situacoes_preserva_linhas_e_ordem() {
    // Caso Todos tests/test_unidade_listar_retornos_010.py @323eb01.
    let html = crate::tela_html::HtmlServido::de_teste(&format!(
        "{}{}",
        tabela("Aguardando Retorno de Outras Unidades", "NUP-A", "U1"),
        tabela("Para Devolver", "NUP-B", "U2")
    ));
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0].situacao, "aguardando");
    assert_eq!(itens[0].numero, "NUP-A");
    assert_eq!(itens[1].situacao, "devolver");
    assert_eq!(itens[1].unidade, "U2");
}
#[test]
fn mes_vazio_exige_aviso_estrutural() {
    // Caso Todos tests/test_unidade_listar_retornos_010.py @323eb01.
    let html = crate::tela_html::HtmlServido::de_teste(
        "<div id='divAguardandoAreaTabela'>Nenhum registro encontrado.</div>",
    );
    assert_eq!(extrair_retornos(&html).unwrap(), Vec::<Retorno>::new());
    assert_eq!(
        extrair_retornos(&crate::tela_html::HtmlServido::de_teste(
            "<div>outra tela</div>"
        )),
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    );
}
#[test]
fn legenda_maior_que_as_linhas_nao_publica_resultado_parcial() {
    let html = crate::tela_html::HtmlServido::de_teste(
        &tabela("Aguardando Retorno de Outras Unidades", "NUP-A", "U1")
            .replace("1 registro:", "2 registros:"),
    );
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::ListaDeRetornosIncompleta)
    );
}
#[test]
fn tabelas_duplicadas_sao_recusadas() {
    let t = tabela("Para Devolver", "NUP-A", "U1");
    assert_eq!(
        extrair_retornos(&crate::tela_html::HtmlServido::de_teste(&format!("{t}{t}"))),
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    );
}
#[test]
fn pagina_apresenta_paginador_sem_replay_falha_fechado() {
    let html = crate::tela_html::HtmlServido::de_teste(
        &(tabela("Para Devolver", "NUP-A", "U1")
            + "<a id='lnkDevolverProximaPaginaSuperior'>proxima</a>"),
    );
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::ListaDeRetornosComMaisDeUmaPagina)
    );
}
#[test]
fn tabela_unica_sem_evidencia_da_outra_situacao_e_incompleta() {
    // Na UnB, as duas situacoes tem secoes independentes; nao publicar metade do mes.
    let html = crate::tela_html::HtmlServido::de_teste(&tabela(
        "Aguardando Retorno de Outras Unidades",
        "NUP-A",
        "U1",
    ));
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::ListaDeRetornosIncompleta)
    );
}
#[test]
fn area_mensal_observada_com_aguardando_nao_inventa_devolver() {
    // Replay UnB/GO/PEN3: o mes completo pode omitir a tabela Para Devolver.
    // Uma tabela solta sem a area mensal continua recusada.
    let html = crate::tela_html::HtmlServido::de_teste(&format!(
        "<div id='divAguardandoAreaTabela'>{}<table><tr><td>layout</td></tr></table></div>",
        tabela(
            "Tabela de processos aguardando retorno de outras unidades",
            "NUP-A",
            "U1"
        )
    ));
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].situacao, "aguardando");
}
#[test]
fn area_mensal_observada_com_devolver_nao_inventa_aguardando() {
    // Observado em GO 2026-11: com Aguardando=0, o SEI renderiza somente
    // "Tabela de processos para devolver" dentro de divAguardandoAreaTabela.
    let html = crate::tela_html::HtmlServido::de_teste(&format!(
        "<input type='hidden' name='hdnAguardandoNroItens' value='0'>\
         <input type='hidden' name='hdnDevolverNroItens' value='1'>\
         <div id='divAguardandoAreaTabela'>{}</div>",
        tabela("Tabela de processos para devolver", "NUP-B", "U2")
    ));
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].situacao, "devolver");
    assert_eq!(itens[0].numero, "NUP-B");
}
#[test]
fn area_mensal_com_contador_oculto_na_situacao_omitida_e_incompleta() {
    let html = crate::tela_html::HtmlServido::de_teste(&format!(
        "<input type='hidden' name='hdnAguardandoNroItens' value='1'>\
         <input type='hidden' name='hdnDevolverNroItens' value='1'>\
         <div id='divAguardandoAreaTabela'>{}</div>",
        tabela("Tabela de processos para devolver", "NUP-B", "U2")
    ));
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::ListaDeRetornosIncompleta)
    );
}
#[test]
fn tabela_unica_com_outra_area_explicitamente_vazia_pode_ser_lida() {
    // A ausencia da outra tabela so vale se a sua area disser que nao ha registros.
    let html = crate::tela_html::HtmlServido::de_teste(
        &(tabela("Aguardando Retorno de Outras Unidades", "NUP-A", "U1")
            + "<div id='divDevolverAreaTabela'>Nenhum registro encontrado.</div>"),
    );
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].situacao, "aguardando");
}
#[test]
fn area_aguardando_duplicada_nao_parece_mes_vazio_completo() {
    // Estrutura sintética: area repetida torna ambigua a completude do mes.
    let html = crate::tela_html::HtmlServido::de_teste(
        "<div id='divAguardandoAreaTabela'>Nenhum registro encontrado.</div>                    <div id='divAguardandoAreaTabela'>Area pendente de carregamento</div>",
    );
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    );
}
#[test]
fn area_devolver_presente_sem_dados_nao_completa_o_mes() {
    for aguardando in [
        "Nenhum registro encontrado.".to_owned(),
        tabela("Aguardando Retorno de Outras Unidades", "NUP-A", "U1"),
    ] {
        let html = crate::tela_html::HtmlServido::de_teste(&format!(
            "<div id='divAguardandoAreaTabela'>{aguardando}</div><div id='divDevolverAreaTabela'>Área pendente de carregamento</div>"
        ));
        assert_eq!(
            extrair_retornos(&html),
            Err(ErroRetornos::ListaDeRetornosIncompleta)
        );
    }
}
#[test]
fn area_devolver_duplicada_nao_parece_mes_completo() {
    // O aviso de vazio de uma area nao prova a integridade da outra duplicata.
    let html = crate::tela_html::HtmlServido::de_teste(&format!(
        "{}<div id='divDevolverAreaTabela'>Nenhum registro encontrado.</div>             <div id='divDevolverAreaTabela'>Area pendente de carregamento</div>",
        tabela("Aguardando Retorno de Outras Unidades", "NUP-A", "U1")
    ));
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    );
}
#[test]
fn data_fora_do_calendario_nao_e_publicada() {
    let html = crate::tela_html::HtmlServido::de_teste(
        &tabela("Para Devolver", "NUP-A", "U1").replace("15/10/2026", "31/02/2026"),
    );
    assert_eq!(
        extrair_retornos(&html),
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    );
    assert!(data_valida("29/02/2024"));
    assert!(!data_valida("29/02/2025"));
}
fn duas_tabelas(celulas: &str) -> String {
    format!(
        "<div id='divAguardandoAreaTabela'><table summary='Aguardando Retorno de Outras Unidades'><caption>1 registro:</caption><thead><tr><th>Processo</th><th>Unidade</th><th>Data Programada</th><th>Data de Retorno Efetiva</th><th>Prazo Restante</th></tr></thead><tbody><tr><td><a>P1</a></td><td>U1</td><td>15/10/2026</td>{celulas}</tr></tbody></table></div>\
         <div id='divDevolverAreaTabela'><table summary='Para Devolver'><caption>0 registros:</caption><thead><tr><th>Processo</th><th>Unidade</th><th>Data Programada</th><th>Data de Retorno Efetiva</th><th>Prazo Restante</th></tr></thead></table></div>"
    )
}
#[test]
fn celula_vazia_de_devolucao_e_prazo_nao_vira_null() {
    let html = crate::tela_html::HtmlServido::de_teste(&duas_tabelas("<td></td><td></td>"));
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(itens[0].retornado_em, DataDeRetorno::Pendente);
    assert_eq!(itens[0].prazo_restante, PrazoRestante::SemPrazo);
    let json = serde_json::to_value(&itens[0]).unwrap();
    assert_eq!(json["data_retorno"], "pendente");
    assert_eq!(json["prazo_restante"], "sem_prazo");
}
#[test]
fn celulas_preenchidas_sao_lidas_como_fato() {
    let html = crate::tela_html::HtmlServido::de_teste(&duas_tabelas(
        "<td>16/10/2026</td><td>2 dias</td>",
    ));
    let itens = extrair_retornos(&html).unwrap();
    assert_eq!(
        itens[0].retornado_em,
        DataDeRetorno::Em("16/10/2026".to_owned())
    );
    assert_eq!(
        itens[0].prazo_restante,
        PrazoRestante::Em("2 dias".to_owned())
    );
}
#[test]
fn coluna_ausente_e_recusada_com_erro_tipado() {
    let sem_devolucao =
        duas_tabelas("<td></td><td></td>").replacen("<th>Data de Retorno Efetiva</th>", "", 1);
    assert_eq!(
        extrair_retornos(&crate::tela_html::HtmlServido::de_teste(&sem_devolucao)),
        Err(ErroRetornos::ColunaDataDeRetornoAusente)
    );
    let sem_prazo = duas_tabelas("<td></td><td></td>").replacen("<th>Prazo Restante</th>", "", 1);
    assert_eq!(
        extrair_retornos(&crate::tela_html::HtmlServido::de_teste(&sem_prazo)),
        Err(ErroRetornos::ColunaPrazoRestanteAusente)
    );
}
