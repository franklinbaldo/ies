use super::{Pasta, controle_com_link, executar_listagem_web_na_pasta, json};

const CONTEXTO: &str = "&infra_sistema=10&infra_unidade_atual=20";
const ARGUMENTOS: &[&str] = &["grupo-contato", "obter", "GESTÃO & CADASTRO"];

fn telas(hash: &str) -> [(&'static str, String); 3] {
    let contexto = CONTEXTO.replace('&', "&amp;");
    let menu = format!("grupo_contato_listar{contexto}");
    let consulta = format!(
        "controlador.php?acao=grupo_contato_consultar&amp;id_grupo_contato=007{contexto}&amp;infra_hash={hash}"
    );
    let lista = format!(
        r#"
        <a id="lnkInfraUnidade">TESTE</a>
        <div id="divInfraBarraLocalizacao">Grupos de Contatos</div>
        <form id="frmGrupoContatoLista" action="controlador.php?acao={menu}&amp;infra_hash={hash}">
          <input type="hidden" id="hdnInfraNroItens" value="1">
          <div id="divInfraAreaTabela">
            <table summary="Tabela de Grupos de Contatos.">
              <caption>Lista de Grupos de Contatos (1 registro):</caption>
              <tr><th></th><th>Nome</th><th>Ações</th></tr>
              <tr><td><input type="checkbox" value="007"></td><td>Gestão &amp; Cadastro</td>
                <td><a href="{consulta}">Consultar</a></td></tr>
            </table>
          </div>
        </form>"#
    );
    let detalhe = r#"
        <div id="divInfraBarraLocalizacao">Consultar Grupo de Contatos</div>
        <form id="frmGrupoContatoCadastro">
          <input type="hidden" name="hdnIdGrupoContato" value="007">
          <input type="text" name="txtNome" value="Gestão &amp; Cadastro">
          <textarea name="txaDescricao">Responsáveis</textarea>
          <select multiple name="selContatos">
            <option value="010">Equipe A</option>
            <option value="020">Equipe B &amp; C</option>
          </select>
        </form>"#;
    [
        ("procedimento_controlar", controle_com_link(&menu, hash)),
        ("grupo_contato_listar", lista),
        ("grupo_contato_consultar", detalhe.into()),
    ]
}

#[test]
fn cli_consulta_grupo_de_contatos_reusando_o_catalogo_da_sessao() {
    let pasta = Pasta::com_modo(0o700);
    let fria = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, telas);
    let quente = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, |hash| {
        let [_, lista, detalhe] = telas(hash);
        [lista, detalhe]
    });
    let recuperada = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, |hash| {
        let [controle, lista, detalhe] = telas(hash);
        let outra_unidade = (lista.0, lista.1.replace(">TESTE<", ">OUTRA<"));
        [outra_unidade, controle, lista, detalhe]
    });
    assert_eq!(json(&quente), json(&fria));
    assert_eq!(json(&recuperada), json(&fria));
    assert_eq!(
        json(&fria),
        serde_json::json!({
            "id": "007",
            "nome": "Gestão & Cadastro",
            "descricao": "Responsáveis",
            "contatos": [
                {"id": "010", "nome": "Equipe A"},
                {"id": "020", "nome": "Equipe B & C"}
            ]
        })
    );
}

#[test]
fn cli_obter_por_id_reusa_oferta_de_detalhe_da_listagem_anterior() {
    let pasta = Pasta::com_modo(0o700);
    let listar = executar_listagem_web_na_pasta(
        &pasta,
        &["--unidade", "TESTE", "unidade", "listar-grupos-contatos"],
        CONTEXTO,
        |hash| {
            let [controle, lista, _] = telas(hash);
            [controle, lista]
        },
    );
    assert_eq!(json(&listar)["requisicoes"], 2);

    let obter = executar_listagem_web_na_pasta(
        &pasta,
        &["--unidade", "TESTE", "grupo-contato", "obter", "007"],
        CONTEXTO,
        |hash| {
            let [_, _, (_, detalhe)] = telas(hash);
            [("grupo_contato_consultar", detalhe)]
        },
    );
    assert_eq!(
        json(&obter),
        serde_json::json!({
            "id": "007",
            "nome": "Gestão & Cadastro",
            "descricao": "Responsáveis",
            "contatos": [
                {"id": "010", "nome": "Equipe A"},
                {"id": "020", "nome": "Equipe B & C"}
            ]
        })
    );
}

#[test]
fn cli_obter_por_id_descarta_so_a_oferta_de_detalhe_recusada() {
    let pasta = Pasta::com_modo(0o700);
    executar_listagem_web_na_pasta(
        &pasta,
        &["--unidade", "TESTE", "unidade", "listar-grupos-contatos"],
        CONTEXTO,
        |hash| {
            let [controle, lista, _] = telas(hash);
            [controle, lista]
        },
    );

    let obter = executar_listagem_web_na_pasta(
        &pasta,
        &["--unidade", "TESTE", "grupo-contato", "obter", "007"],
        CONTEXTO,
        |hash| {
            let [(_, _controle), (_, lista), (_, detalhe)] = telas(hash);
            [
                (
                    "grupo_contato_consultar",
                    "<div>tela incompatível</div>".to_owned(),
                ),
                ("grupo_contato_listar", lista),
                ("grupo_contato_consultar", detalhe),
            ]
        },
    );
    assert_eq!(
        json(&obter),
        serde_json::json!({
            "id": "007",
            "nome": "Gestão & Cadastro",
            "descricao": "Responsáveis",
            "contatos": [
                {"id": "010", "nome": "Equipe A"},
                {"id": "020", "nome": "Equipe B & C"}
            ]
        })
    );
}
