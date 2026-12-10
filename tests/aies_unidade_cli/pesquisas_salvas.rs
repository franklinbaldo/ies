use super::*;

#[path = "pesquisa_salva_apos_busca.rs"]
mod pesquisa_salva_apos_busca;

#[test]
fn cli_lista_pesquisas_salvas_reusa_link_da_unidade_em_dois_gets() {
    let pasta = Pasta::com_modo(0o700);
    let argumentos = &["usuario", "listar-pesquisas-salvas"];
    let fria = executar_listagem_web(argumentos, CONTEXTO, |hash| {
        let [pesquisa, seletor] = telas(hash);
        [
            ("procedimento_controlar", controle(hash)),
            pesquisa,
            seletor,
        ]
    });
    let atual = executar_listagem_web_na_pasta(&pasta, &["unidade", "atual"], CONTEXTO, |hash| {
        [("procedimento_controlar", controle(hash))]
    });
    let quente = executar_listagem_web_na_pasta(&pasta, argumentos, CONTEXTO, telas);
    assert_eq!(json(&atual)["unidade_exibida"], "TESTE");
    assert_eq!(json(&fria)["requisicoes"], 3);
    assert_eq!(json(&quente)["requisicoes"], 2);
    let mut esperada = json(&fria);
    esperada["requisicoes"] = serde_json::json!(2);
    assert_eq!(json(&quente), esperada);
    assert_eq!(
        esperada["pesquisas"],
        serde_json::json!([{"id":"0042","nome":"Minha pesquisa"}])
    );
}

#[test]
fn cli_reusa_seletor_publicado_em_jornada_com_indice_inicialmente_vazio() {
    let argumentos = &["usuario", "listar-pesquisas-salvas"];
    let jornada = |indice_ligado: bool, guardar_seletor: bool| {
        let pasta = Pasta::com_modo(0o700);
        let primeira = executar_listagem_web_na_pasta_com_indice(
            &pasta,
            argumentos,
            CONTEXTO,
            indice_ligado,
            |hash| {
                let [pesquisa, seletor] = telas(hash);
                [
                    ("procedimento_controlar", controle(hash)),
                    pesquisa,
                    seletor,
                ]
            },
        );
        if indice_ligado && !guardar_seletor {
            // Recria o índice que a implementação anterior deixava após a primeira chamada.
            let banco = Connection::open(pasta.0.join("ies.sqlite3")).unwrap();
            banco
                .execute(
                    "DELETE FROM link_assinado WHERE acao = 'pesquisa_selecionar'",
                    [],
                )
                .unwrap();
        }
        let segunda = if indice_ligado && guardar_seletor {
            executar_listagem_web_na_pasta_com_indice(&pasta, argumentos, CONTEXTO, true, |hash| {
                [telas(hash)[1].clone()]
            })
        } else if indice_ligado {
            executar_listagem_web_na_pasta_com_indice(&pasta, argumentos, CONTEXTO, true, |hash| {
                let [pesquisa, seletor] = telas(hash);
                [pesquisa, seletor]
            })
        } else {
            executar_listagem_web_na_pasta_com_indice(&pasta, argumentos, CONTEXTO, false, |hash| {
                let [pesquisa, seletor] = telas(hash);
                [
                    ("procedimento_controlar", controle(hash)),
                    pesquisa,
                    seletor,
                ]
            })
        };
        (json(&primeira), json(&segunda))
    };
    let (fria_1, fria_2) = jornada(false, false);
    let (baseline_1, baseline_2) = jornada(true, false);
    let (indexada_1, indexada_2) = jornada(true, true);
    assert_eq!(fria_1["requisicoes"], 3);
    assert_eq!(fria_2["requisicoes"], 3);
    assert_eq!(baseline_1["requisicoes"], 3);
    assert_eq!(baseline_2["requisicoes"], 2);
    assert_eq!(indexada_1["requisicoes"], 3);
    assert_eq!(indexada_2["requisicoes"], 1);
    assert_eq!(fria_1["pesquisas"], indexada_1["pesquisas"]);
    assert_eq!(fria_2["pesquisas"], indexada_2["pesquisas"]);
    assert_eq!(baseline_2["pesquisas"], indexada_2["pesquisas"]);
}

#[test]
fn cli_faz_fallback_se_lista_guardada_nao_comprovar_escopo() {
    let pasta = Pasta::com_modo(0o700);
    let argumentos = &["usuario", "listar-pesquisas-salvas"];
    let primeira = executar_listagem_web_na_pasta(&pasta, argumentos, CONTEXTO, |hash| {
        let [pesquisa, seletor] = telas(hash);
        [
            ("procedimento_controlar", controle(hash)),
            pesquisa,
            seletor,
        ]
    });
    let segunda = executar_listagem_web_na_pasta(&pasta, argumentos, CONTEXTO, |hash| {
        let [pesquisa, seletor] = telas(hash);
        [
            (
                "pesquisa_selecionar",
                "<html><body>incompatível</body></html>".into(),
            ),
            pesquisa,
            seletor,
        ]
    });
    assert_eq!(json(&primeira)["requisicoes"], 3);
    assert_eq!(json(&segunda)["requisicoes"], 3);
    assert_eq!(json(&segunda)["pesquisas"][0]["id"], "0042");
}

const CONTEXTO: &str = "&infra_sistema=100&infra_unidade_atual=007";

fn controle(hash: &str) -> String {
    controle_com_link("protocolo_pesquisar", hash).replace(
        &format!("acao=protocolo_pesquisar&infra_hash={hash}"),
        &format!("acao=protocolo_pesquisar{CONTEXTO}&infra_hash={hash}"),
    )
}

fn telas(hash: &str) -> [(&'static str, String); 2] {
    let modal = format!("controlador.php?acao=pesquisa_selecionar{CONTEXTO}&infra_hash={hash}");
    let pesquisa = format!(
        r#"<a id="lnkInfraUnidade">TESTE</a><form id="frmPesquisaProtocolo">
           <button type="button" onclick="infraAbrirJanelaModal('{modal}&tipo_selecao=1',700,550)">Pesquisar</button>
           </form>"#
    );
    let tabela = format!(
        r#"<h1 id="divInfraBarraLocalizacao">Selecionar Pesquisa</h1>
               <form id="frmPesquisaLista" method="post" action="{modal}">
               <input type="hidden" id="hdnInfraNroItens" value="1">
               <div id="divInfraAreaTabela"><table summary="Tabela de Pesquisas.">
               <caption>Lista de Pesquisas (1 registro):</caption>
               <tr><th></th><th>Nome</th><th>Ações</th></tr>
               <tr><td><input type="radio" name="chkInfraItem" value="0042"></td><td>Minha pesquisa</td><td></td></tr>
               </table></div></form>"#
    );
    [
        ("protocolo_pesquisar", pesquisa),
        ("pesquisa_selecionar", tabela),
    ]
}
