use super::*;

fn responder(canal: &mut impl Write, corpo: &str) {
    write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len()).unwrap();
    canal.flush().unwrap();
}

fn formulario(hash: &str) -> String {
    let action = format!(
        "controlador.php?acao=protocolo_pesquisar&acao_origem=protocolo_pesquisar{CONTEXTO}&infra_hash={hash}"
    );
    let modal = format!("controlador.php?acao=pesquisa_selecionar{CONTEXTO}&infra_hash={hash}");
    format!(
        "<a id='lnkInfraUnidade'>TESTE</a><form id='frmPesquisaProtocolo' name='frmPesquisaProtocolo' method='post' action='{action}'>\
         <input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>\
         <button type='submit' id='sbmPesquisar' name='sbmPesquisar' value='Pesquisar'>Pesquisar</button>\
         <button type='button' id='sbmReset' name='sbmReset' value='Limpar'>Limpar</button>\
         <input type='radio' id='optProcessos' name='rdoPesquisarEm' value='P'>\
         <input type='radio' id='optDocumentos' name='rdoPesquisarEm' value='D' checked='checked'>\
         <input type='checkbox' id='chkSinConsiderarDocumentos' name='chkSinConsiderarDocumentos' value='S'>\
         <input type='checkbox' id='chkSinDocumentosGerados' name='chkSinDocumentosGerados' value='S' checked='checked'>\
         <input type='checkbox' id='chkSinDocumentosRecebidos' name='chkSinDocumentosRecebidos' value='S' checked='checked'>\
         <input type='text' id='txtProtocoloPesquisa' name='txtProtocoloPesquisa' maxlength='50' value=''>\
         <select id='selOrgaoPesquisa' name='selOrgaoPesquisa[]' multiple><option value='0' selected='selected'>ORGAO</option></select>\
         <input type='hidden' id='hdnIdUnidade' name='hdnIdUnidade' value=''>\
         <input type='hidden' id='hdnIdAssunto' name='hdnIdAssunto' value=''>\
         <input type='hidden' id='hdnIdAssinante' name='hdnIdAssinante' value=''>\
         <input type='hidden' id='hdnIdContato' name='hdnIdContato' value=''>\
         <input type='hidden' id='hdnIdUsuarioGerador1' name='hdnIdUsuarioGerador1' value=''>\
         <input type='hidden' id='hdnIdUsuarioGerador2' name='hdnIdUsuarioGerador2' value=''>\
         <input type='hidden' id='hdnIdUsuarioGerador3' name='hdnIdUsuarioGerador3' value=''>\
         <input type='hidden' id='hdnInicio' name='hdnInicio' value='0'></form>\
         <button type='button' onclick=\"infraAbrirJanelaModal('{modal}&amp;tipo_selecao=1',700,550)\">Pesquisas salvas</button>"
    )
}

fn executar_busca(pasta: &Pasta, hash: &str, dominio: &str) -> Output {
    executar_busca_com_indice(pasta, hash, dominio, false)
}

fn executar_busca_com_indice(
    pasta: &Pasta,
    hash: &str,
    dominio: &str,
    formulario_guardado: bool,
) -> Output {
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
    let hash = hash.to_owned();
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let form = formulario(&hash);
        let menu = controle(&hash);
        let respostas = if formulario_guardado {
            vec![("GET", "protocolo_pesquisar", form)]
        } else {
            vec![
                ("GET", "procedimento_controlar", menu),
                ("GET", "protocolo_pesquisar", form),
            ]
        };
        for (metodo, acao, html) in respostas.into_iter().chain([(
            "POST",
            "protocolo_pesquisar",
            "<div class='pesquisaSemResultado'>Nenhum registro encontrado.</div>".into(),
        )]) {
            let mut tcp = aceitar(&proxy);
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let pedido = cabecalho(&mut canal);
            assert!(
                String::from_utf8_lossy(&pedido)
                    .starts_with(&format!("{metodo} /sei/controlador.php?acao={acao}"))
            );
            if metodo == "POST" {
                let tamanho = String::from_utf8_lossy(&pedido)
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().unwrap())
                    })
                    .unwrap();
                let mut corpo = vec![0; tamanho];
                canal.read_exact(&mut corpo).unwrap();
            }
            responder(&mut canal, &html);
        }
    });
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["--json", dominio, "buscar", "termo"])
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
        .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
        .env("IES_SEM_INDICE", "0")
        .output()
        .unwrap();
    if tunel.join().is_err() {
        panic!(
            "processo buscar exit {:?}, stdout={}, stderr={}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    saida
}

#[test]
fn busca_de_processo_ou_documento_e_lista_pesquisas_salvas_compartilham_a_sessao() {
    for dominio in ["processo", "documento"] {
        let pasta = Pasta::com_modo(0o700);
        let indice = pasta.0.join("indice/ies.sqlite3");
        assert!(!indice.parent().unwrap().exists());
        let hash = "a".repeat(64);
        let busca = executar_busca(&pasta, &hash, dominio);
        let busca_json = json(&busca);
        let banco = Connection::open(&indice).unwrap();
        let pesquisas_guardadas: i64 = banco
            .query_row(
                "SELECT COUNT(*) FROM link_assinado WHERE acao = 'protocolo_pesquisar'",
                [],
                |linha| linha.get(0),
            )
            .unwrap();
        assert_eq!(pesquisas_guardadas, 1);
        let seletores_guardados: i64 = banco
            .query_row(
                "SELECT COUNT(*) FROM link_assinado WHERE acao = 'pesquisa_selecionar' AND unidade = '007' AND geracao_sessao <> ''",
                [],
                |linha| linha.get(0),
            )
            .unwrap();
        assert_eq!(seletores_guardados, 1, "domínio {dominio}");
        let lista = executar_listagem_web_na_pasta_com_indice_em(
            &pasta,
            Some(&indice),
            &["usuario", "listar-pesquisas-salvas"],
            CONTEXTO,
            true,
            |hash| [telas(hash)[1].clone()],
        );
        let lista_json = json(&lista);
        assert_eq!(busca_json["requisicoes"], 3, "domínio {dominio}");
        assert_eq!(
            busca_json["resultado"], "sem_resultado",
            "domínio {dominio}"
        );
        assert_eq!(lista_json["requisicoes"], 1);
        assert_eq!(lista_json["total_declarado"], 1);
        assert_eq!(
            lista_json["pesquisas"],
            serde_json::json!([{"id": "0042", "nome": "Minha pesquisa"}])
        );
        eprintln!(
            "domínio={dominio} busca={} lista={} total={}",
            busca_json["requisicoes"],
            lista_json["requisicoes"],
            busca_json["requisicoes"].as_u64().unwrap()
                + lista_json["requisicoes"].as_u64().unwrap()
        );
    }
}

#[test]
fn busca_reusa_ofertas_da_mesma_sessao_e_lista_pesquisas_salvas_em_um_get() {
    let pasta = Pasta::com_modo(0o700);
    let indice = pasta.0.join("indice/ies.sqlite3");
    assert!(!indice.parent().unwrap().exists());
    let aquecimento = executar_listagem_web_na_pasta_com_indice_em(
        &pasta,
        Some(&indice),
        &["usuario", "listar-pesquisas-salvas"],
        CONTEXTO,
        true,
        |hash| {
            let [pesquisa, seletor] = telas(hash);
            [
                ("procedimento_controlar", controle(hash)),
                pesquisa,
                seletor,
            ]
        },
    );
    assert_eq!(json(&aquecimento)["requisicoes"], 3);
    assert_eq!(
        json(&aquecimento)["pesquisas"],
        serde_json::json!([{"id": "0042", "nome": "Minha pesquisa"}])
    );

    let banco = Connection::open(&indice).unwrap();
    for acao in ["protocolo_pesquisar", "pesquisa_selecionar"] {
        let contagem: i64 = banco
            .query_row(
                "SELECT COUNT(*) FROM link_assinado WHERE acao = ?1 AND unidade = '007' AND geracao_sessao <> ''",
                [acao],
                |linha| linha.get(0),
            )
            .unwrap();
        assert_eq!(contagem, 1, "oferta {acao}");
    }

    for dominio in ["processo", "documento"] {
        let busca = executar_busca_com_indice(&pasta, &"a".repeat(64), dominio, true);
        let busca_json = json(&busca);
        assert_eq!(busca_json["requisicoes"], 2, "domínio {dominio}");
        assert_eq!(
            busca_json["resultado"], "sem_resultado",
            "domínio {dominio}"
        );
        let lista = executar_listagem_web_na_pasta_com_indice_em(
            &pasta,
            Some(&indice),
            &["usuario", "listar-pesquisas-salvas"],
            CONTEXTO,
            true,
            |hash| [telas(hash)[1].clone()],
        );
        let lista_json = json(&lista);
        assert_eq!(lista_json["requisicoes"], 1, "domínio {dominio}");
        assert_eq!(lista_json["total_declarado"], 1, "domínio {dominio}");
        assert_eq!(
            lista_json["pesquisas"],
            serde_json::json!([{"id": "0042", "nome": "Minha pesquisa"}]),
            "recibo preservado no domínio {dominio}"
        );
        eprintln!(
            "ofertas quentes; domínio={dominio} busca={} lista={} total={}",
            busca_json["requisicoes"],
            lista_json["requisicoes"],
            busca_json["requisicoes"].as_u64().unwrap()
                + lista_json["requisicoes"].as_u64().unwrap()
        );
    }
}
