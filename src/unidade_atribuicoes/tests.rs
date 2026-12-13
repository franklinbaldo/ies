use super::*;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn extrai_ofertas_unicas_do_controle_por_id_usuario() {
    let instalacao = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
    let url = format!(
        "https://sei.exemplo.gov.br/sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let html = HtmlServido::de_teste(&format!(
        "<html><body>
        <a href='controlador.php?acao=procedimento_atribuicao_listar&amp;acao_retorno=procedimento_controlar&amp;id_usuario_atribuicao=100000006&amp;id_procedimento=1&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}' title='Atribuído para Usuário Um'>ORGAO1</a>
        <a href='controlador.php?acao=procedimento_atribuicao_listar&amp;acao_retorno=procedimento_controlar&amp;id_usuario_atribuicao=100000006&amp;id_procedimento=2&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}' title='Atribuído para Usuário Um'>ORGAO1</a>
        <a href='controlador.php?acao=procedimento_atribuicao_listar&amp;acao_retorno=procedimento_controlar&amp;id_usuario_atribuicao=100000002&amp;id_procedimento=3&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}' title='Atribuído para Operador Dois'>op2</a>
        </body></html>"
    ));
    let ofertas = extrair_ofertas_controle(&instalacao, &url, &html);
    assert_eq!(ofertas.len(), 2);
    assert_eq!(ofertas[0].usuario.id, "100000006");
    assert_eq!(ofertas[0].usuario.sigla, "ORGAO1");
    assert_eq!(ofertas[0].usuario.nome, "Usuário Um");
    assert_eq!(ofertas[1].usuario.id, "100000002");
    assert_eq!(ofertas[1].usuario.sigla, "op2");
}

#[test]
fn le_tabela_atribuicoes_nao_paginada_e_enriquece_usuario() {
    let base = UsuarioAtribuido {
        id: "100000006".to_owned(),
        sigla: "ORGAO1".to_owned(),
        nome: String::new(),
    };
    let html = HtmlServido::de_teste(&format!(
        "<html><body>
        <a id='lnkInfraUnidade'>TESTE</a>
        <div id='divInfraBarraLocalizacao'>Atribuições de Processos - ORGAO1</div>
        <form id='frmProcedimentoAtribuicaoLista' method='post' action='controlador.php?acao=procedimento_atribuicao_listar&amp;id_usuario_atribuicao=100000006&amp;infra_hash={HASH}'>
        <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='2'>
        <select id='selAtribuicao' name='selAtribuicao'>
          <option value='null' selected>&nbsp;</option>
          <option value='100000006'>ORGAO1 - Usuário Teste Orgão 1</option>
        </select>
        <div id='divInfraAreaTabela'>
          <table id='tblAtribuicoes'>
            <caption>Lista de Processos (2 registros):</caption>
            <tr><th>check</th><th>&nbsp;</th><th>Processo</th><th>Tipo</th></tr>
            <tr><td></td><td></td><td><a href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_atribuicao_listar&amp;id_procedimento=17045&amp;infra_hash={HASH}'>043500/2026-83</a></td><td>Demanda Externa</td></tr>
            <tr><td></td><td></td><td><a href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_atribuicao_listar&amp;id_procedimento=13454&amp;infra_hash={HASH}'>043238/2026-77</a></td><td>Pessoal: Afastamento</td></tr>
          </table>
        </div>
        </form></body></html>"
    ));
    let lida = ler_pagina(&html, "TESTE", &base, 1).unwrap();
    assert_eq!(lida.usuario.nome, "Usuário Teste Orgão 1");
    assert_eq!(lida.total_declarado, 2);
    assert_eq!(lida.total_observado, 2);
    assert_eq!(lida.processos[0].id.as_str(), "17045");
    assert_eq!(lida.processos[0].numero.as_str(), "043500/2026-83");
    assert_eq!(lida.processos[1].tipo, "Pessoal: Afastamento");

    let err = ler_pagina(&html, "TESTE", &base, 2).unwrap_err();
    assert!(matches!(err, ErroLista::PaginaNaoOferecida));
}
