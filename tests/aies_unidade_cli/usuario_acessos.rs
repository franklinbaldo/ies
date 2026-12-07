use super::{controle_com_link, executar_listagem_web, json};

#[test]
fn cli_lista_acessos_do_usuario_em_dois_gets() {
    let saida = executar_listagem_web(&["usuario", "listar-acessos"], "", |hash| {
        let controle = controle_com_link("infra_acesso_usuario_listar", hash);
        let lista = r#"
            <form id="frmInfraAcessoUsuarioLista">
              <table summary="Tabela de Acessos.">
                <caption>Lista de acessos (1 registro):</caption>
                <tr><th>Data/Hora</th><th>Navegador</th><th>IP</th></tr>
                <tr><td>Terça-feira, 1 de dezembro às 10:00.</td><td>Cliente de teste</td><td>192.0.2.17</td></tr>
              </table>
            </form>"#;
        [
            (
                "procedimento_controlar",
                format!(
                    "{controle}<a href='controlador.php?acao=infra_acesso_usuario_listar&infra_hash={hash}'>Acessos</a>"
                ),
            ),
            ("infra_acesso_usuario_listar", lista.into()),
        ]
    });
    assert_eq!(
        json(&saida),
        serde_json::json!({
            "total_declarado": 1,
            "itens": [{
                "data_hora": "Terça-feira, 1 de dezembro às 10:00.",
                "navegador": "Cliente de teste",
                "ip": "192.0.2.17"
            }]
        })
    );
}
