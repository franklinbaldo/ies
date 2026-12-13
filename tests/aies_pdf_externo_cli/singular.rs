use super::{Leitura, executar, falha, json};

#[test]
fn bdd_332_03_binario_confirma_upload_cadastro_e_releitura_independente() {
    let (saidas, eventos, total, _) = executar(None, false, Leitura::Nenhuma, &[]);
    assert_eq!(
        saidas[0].status.code(),
        Some(0),
        "stdout={} stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saidas[0].stdout),
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    let incluido = json(&saidas[0]);
    assert_eq!(incluido["confirmado"], true);
    assert_eq!(incluido["numero_sei"], "050000001");
    assert_eq!(incluido["reconciliado_por_leitura"], true);
    assert_eq!(
        saidas[1].status.code(),
        Some(0),
        "leitura externa: {:?}",
        saidas[1].stderr
    );
    assert!(
        json(&saidas[1])["documentos"]
            .to_string()
            .contains("050000001")
    );
    assert_eq!(total, 1, "upload temporário não duplica o documento");
    for acao in ["documento_upload_anexo", "documento_receber"] {
        assert_eq!(
            eventos
                .iter()
                .filter(|e| *e == &format!("POST {acao} 200") || *e == &format!("POST {acao} 302"))
                .count(),
            if acao == "documento_receber" { 2 } else { 1 },
            "recarga de tipo, upload e cadastro não podem causar retry: {eventos:?}"
        );
    }
    assert!(
        eventos
            .iter()
            .rposition(|e| e.starts_with("GET procedimento_visualizar"))
            > eventos
                .iter()
                .position(|e| e == "POST documento_receber 302")
    );
}

#[test]
fn bdd_332_04_resposta_sem_autoria_falha_sem_repetir_post() {
    let (saidas, eventos, total, _) = executar(Some(1), false, Leitura::Nenhuma, &[]);
    falha(&saidas[0], "TentativaNaoComprovada");
    assert_eq!(total, 1, "efeito existiu mesmo com resposta adulterada");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| *e == "POST documento_upload_anexo 200")
            .count(),
        1
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| *e == "POST documento_receber 302")
            .count(),
        1
    );
}

/// BDD-332-02: a prévia passa pelo binário e pelas rotas do anti-IES,
/// mas nenhuma linha de upload nem documento definitivo pode surgir.
#[test]
fn bdd_332_02_binario_consulta_previa_sem_upload_ou_cadastro() {
    let (saidas, eventos, total, _) = executar(None, true, Leitura::Nenhuma, &[]);
    assert_eq!(
        saidas[0].status.code(),
        Some(0),
        "stdout={} stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saidas[0].stdout),
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    let previa = json(&saidas[0]);
    assert_eq!(previa["escopo"], "previa_web");
    assert_eq!(previa["id_tipo"], "293");
    assert_eq!(previa["tipo_solicitado"], "Anexo");
    assert_eq!(previa["limite_pdf_bytes"], 10 * 1024 * 1024);
    assert_eq!(previa["cadastro_sei_observado"], true);
    assert_eq!(previa["previa_remota"], true);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["escrita_remota"], false);
    assert_eq!(saidas[1].status.code(), Some(0));
    assert_eq!(total, 0, "a prévia não deve registrar documento");
    assert!(
        !json(&saidas[1])["documentos"]
            .to_string()
            .contains("050000001")
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| *evento == "POST documento_receber 200")
            .count(),
        1,
        "a recarga do tipo é navegação, não cadastro: {eventos:?}"
    );
    assert!(
        !eventos
            .iter()
            .any(|evento| evento.starts_with("POST documento_upload_anexo")
                || evento == "POST documento_receber 302"),
        "prévia nunca envia o PDF nem cadastra documento: {eventos:?}"
    );
}

#[test]
fn bdd_60_03_cli_baixa_pdf_original_do_estado_compartilhado() {
    // BDD-60-03 pré-escrito na #60: o mesmo PDF cadastrado deve ser lido
    // pela CLI real e salvo byte a byte, sem transformar conteúdo em HTML.
    let (saidas, eventos, documentos, arquivo) = executar(None, false, Leitura::Pdf, &[]);
    assert_eq!(documentos, 1, "um único documento definitivo");
    assert_eq!(
        saidas[2].status.code(),
        Some(0),
        "saída={} stderr={} HTTP={eventos:?}",
        String::from_utf8_lossy(&saidas[2].stdout),
        String::from_utf8_lossy(&saidas[2].stderr),
    );
    assert_eq!(
        arquivo,
        vec![Some(b"%PDF-1.4\n1 0 obj\n%%EOF\n".to_vec())],
        "o arquivo salvo deve ser o PDF original enviado, sem conversão"
    );
    let lido = json(&saidas[2]);
    assert_eq!(lido["documentos"][0]["numero"], "050000001");
    assert_eq!(lido["documentos"][0]["fonte"], "documento_download_anexo");
    assert_eq!(lido["documentos"][0]["anexo"]["mime"], "application/pdf");
    assert_eq!(lido["documentos"][0]["arquivo"]["nome"], "050000001.pdf");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "GET documento_download_anexo 200")
            .count(),
        1,
        "o link assinado deve ser seguido uma só vez"
    );
}

#[test]
fn incluir_html_e_txt_digitalizado_com_opcoes_na_bancada() {
    use super::*;
    use anti_ies::atender_http;
    use native_tls::TlsAcceptor;
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{Shutdown, TcpListener, TcpStream};
    use std::process::Command;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use std::thread;

    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let chave = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{chave}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let arq_html = pasta.0.join("nota.html");
    let arq_txt = pasta.0.join("termo.txt");
    fs::write(&arq_html, b"<html><body>Nota HTML</body></html>").unwrap();
    fs::write(&arq_txt, b"Termo simples em texto\n").unwrap();

    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let destino = escuta.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = preparar_banco();
        while let Some(mut cliente) = aceitar(&escuta, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        iesei::pdf_externo::documentos(&banco, &instalacao, CENARIO, "10")
            .unwrap()
            .len()
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let sinal_proxy = Arc::clone(&parar);
    let posts = Arc::new(Mutex::new(Vec::<String>::new()));
    let registro = Arc::clone(&posts);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &sinal_proxy) {
            let (connect, _, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, _) = pedido(&mut canal);
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            if metodo == "POST"
                && bytes
                    .windows(b"hdnFlagDocumentoCadastro=2".len())
                    .any(|w| w == b"hdnFlagDocumentoCadastro=2")
            {
                let fim = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                registro
                    .lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&bytes[fim..]).into_owned());
            }
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });

    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env("HOME", &pasta.0)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_SEM_INDICE", "1")
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("SSL_CERT_FILE", &cert)
            .output()
            .unwrap()
    };

    let html_ok = run(&[
        "--json",
        "processo",
        "juntar",
        NUP,
        "--arquivo",
        arq_html.to_str().unwrap(),
        "--tipo",
        "Anexo",
        "--data",
        "10/12/2026",
        "--observacao",
        "Nota HTML",
        "--confirmar",
    ]);
    assert_eq!(
        html_ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&html_ok.stderr)
    );
    let html_json = json(&html_ok);
    assert_eq!(html_json["formato"], "nato-digital");
    assert_eq!(html_json["numero_sei"], "050000001");

    let txt_bad = run(&[
        "--json",
        "documento",
        "incluir-externo",
        "--processo",
        NUP,
        "--arquivo",
        arq_txt.to_str().unwrap(),
        "--tipo",
        "Anexo",
        "--formato",
        "digitalizado",
        "--tipo-conferencia",
        "Inexistente",
        "--consultar-sei",
    ]);
    falha(&txt_bad, "TipoConferenciaNaoOferecido");

    let txt_ok = run(&[
        "--json",
        "documento",
        "incluir-externo",
        "--processo",
        NUP,
        "--arquivo",
        arq_txt.to_str().unwrap(),
        "--tipo",
        "Anexo",
        "--formato",
        "digitalizado",
        "--tipo-conferencia",
        "Cópia simples",
        "--confirmar",
    ]);
    assert_eq!(
        txt_ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&txt_ok.stderr)
    );
    let txt_json = json(&txt_ok);
    assert_eq!(txt_json["formato"], "digitalizado");
    assert_eq!(txt_json["tipo_conferencia"], "Cópia simples");
    assert_eq!(txt_json["numero_sei"], "050000002");

    parar.store(true, std::sync::atomic::Ordering::SeqCst);
    tunel.join().unwrap();
    let total = servidor.join().unwrap();
    assert_eq!(total, 2);
    let corpos = posts.lock().unwrap();
    assert_eq!(corpos.len(), 2);
    assert!(corpos[0].contains("rdoFormato=N"), "{}", corpos[0]);
    assert!(
        corpos[0].contains("txtDataElaboracao=10%2F12%2F2026"),
        "{}",
        corpos[0]
    );
    assert!(
        corpos[0].contains("txaObservacoes=Nota+HTML"),
        "{}",
        corpos[0]
    );
    assert!(corpos[1].contains("rdoFormato=D"), "{}", corpos[1]);
    assert!(corpos[1].contains("selTipoConferencia=4"), "{}", corpos[1]);
}
