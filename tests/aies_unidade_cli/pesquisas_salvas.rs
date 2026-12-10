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

#[test]
fn busca_de_assunto_e_lista_pesquisas_salvas_compartilham_a_sessao() {
    let pasta = Pasta::com_modo(0o700);
    assert!(!pasta.0.join("ies.sqlite3").exists());
    let hash = "a".repeat(64);
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{CONTEXTO}&infra_hash={hash}"
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let menu = controle(&hash);
        let modal = format!(
            "controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223{CONTEXTO}&infra_hash={hash}"
        );
        let pesquisa = format!(
            "<a id='lnkInfraUnidade'>TESTE</a><form id='frmPesquisaProtocolo'>\
             <input type='text' id='txtAssunto' name='txtAssunto' value=''>\
             <input type='hidden' id='hdnIdAssunto' name='hdnIdAssunto' value=''>\
             <button type='button' onclick=\"infraAbrirJanelaModal('controlador.php?acao=pesquisa_selecionar{CONTEXTO}&amp;infra_hash={hash}&amp;tipo_selecao=1',700,550)\">Pesquisas salvas</button>\
             </form><script>\nobjAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','{modal}');\n</script>"
        );
        for indice in 0..3 {
            let mut tcp = aceitar(&proxy);
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let pedido = cabecalho(&mut canal);
            let linha = String::from_utf8_lossy(&pedido);
            let (corpo, mime) = match indice {
                0 => {
                    assert!(
                        linha.starts_with("GET /sei/controlador.php?acao=procedimento_controlar")
                    );
                    (menu.as_str(), "text/html; charset=utf-8")
                }
                1 => {
                    assert!(linha.starts_with("GET /sei/controlador.php?acao=protocolo_pesquisar"));
                    (pesquisa.as_str(), "text/html; charset=utf-8")
                }
                _ => {
                    assert!(linha.starts_with(
                        "POST /sei/controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223"
                    ));
                    let tamanho = linha
                        .lines()
                        .find_map(|linha| {
                            let (nome, valor) = linha.split_once(':')?;
                            nome.eq_ignore_ascii_case("content-length")
                                .then(|| valor.trim().parse::<usize>().unwrap())
                        })
                        .unwrap();
                    let mut requisicao = vec![0; tamanho];
                    canal.read_exact(&mut requisicao).unwrap();
                    assert!(
                        form_urlencoded::parse(&requisicao)
                            .any(|(nome, valor)| nome == "palavras_pesquisa" && valor == "termo")
                    );
                    (
                        "<itens><item id='054' descricao='930.a - ENSAIO'/></itens>",
                        "text/xml; charset=utf-8",
                    )
                }
            };
            write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len()).unwrap();
            canal.flush().unwrap();
        }
    });
    let busca = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["--json", "assunto", "buscar", "termo"])
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_INDICE_FILE")
        .env("IES_SEM_INDICE", "0")
        .output()
        .unwrap();
    tunel.join().unwrap();
    assert!(
        busca.status.success(),
        "{}",
        String::from_utf8_lossy(&busca.stderr)
    );
    let busca = json(&busca);
    assert_eq!(busca["requisicoes"], 3);
    assert_eq!(
        busca["sugestoes"],
        serde_json::json!([{"id":"054","rotulo":"930.a - ENSAIO"}])
    );

    let banco = Connection::open(pasta.0.join("ies.sqlite3")).unwrap();
    let seletores: i64 = banco
        .query_row(
            "SELECT COUNT(*) FROM link_assinado WHERE acao = 'pesquisa_selecionar' AND unidade = '007' AND geracao_sessao <> ''",
            [],
            |linha| linha.get(0),
        )
        .unwrap();
    let lista = if seletores == 1 {
        executar_listagem_web_na_pasta_com_indice(
            &pasta,
            &["usuario", "listar-pesquisas-salvas"],
            CONTEXTO,
            true,
            |hash| [telas(hash)[1].clone()],
        )
    } else {
        executar_listagem_web_na_pasta_com_indice(
            &pasta,
            &["usuario", "listar-pesquisas-salvas"],
            CONTEXTO,
            true,
            |hash| {
                let [pesquisa, seletor] = telas(hash);
                [pesquisa, seletor]
            },
        )
    };
    let lista = json(&lista);
    assert_eq!(lista["requisicoes"], if seletores == 1 { 1 } else { 2 });
    assert_eq!(lista["total_declarado"], 1);
    assert_eq!(
        lista["pesquisas"],
        serde_json::json!([{"id":"0042","nome":"Minha pesquisa"}])
    );
    eprintln!(
        "assunto: busca=3 lista={} total={}",
        lista["requisicoes"],
        3 + lista["requisicoes"].as_u64().unwrap()
    );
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
