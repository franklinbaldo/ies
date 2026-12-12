//! E2E CLI <-> anti-IES <-> SQLite para `processo juntar` e `documento incluir-externo` restritos.
use super::*;
use anti_ies::atender_http;
use iesei::pdf_externo;
use native_tls::TlsAcceptor;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn rodar_juntada_restrita(usar_juntar: bool) {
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
    let pdf = pasta.0.join("restrito.pdf");
    fs::write(&pdf, b"%PDF-1.4\n1 0 obj\n%%EOF\n").unwrap();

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
        let docs = pdf_externo::documentos(&banco, &instalacao, CENARIO, "10").unwrap();
        let nivel = docs.first().and_then(|d| {
            iesei::documento_nivel::ler(&banco, &instalacao, CENARIO, 'E', d.id).unwrap()
        });
        (docs.len(), nivel)
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let sinal_proxy = Arc::clone(&parar);
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let registro = Arc::clone(&trilha);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &sinal_proxy) {
            let (connect, _, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, _) = pedido(&mut canal);
            let primeira = std::str::from_utf8(&bytes)
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .to_owned();
            let rota = primeira.split_whitespace().nth(1).unwrap();
            let acao = rota
                .split_once('?')
                .and_then(|(_, q)| {
                    q.split('&').find_map(|p| {
                        p.strip_prefix("acao=")
                            .or_else(|| p.strip_prefix("acao_ajax="))
                    })
                })
                .unwrap_or("desconhecida")
                .to_owned();
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            let status = std::str::from_utf8(
                &resposta[..resposta.iter().position(|b| *b == b'\r').unwrap()],
            )
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .to_owned();
            let extra = if metodo == "POST" && acao == "documento_receber" && status == "302" {
                let fim = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                let corpo = std::str::from_utf8(&bytes[fim..]).unwrap_or("");
                assert!(corpo.contains("rdoNivelAcesso=1"), "{corpo}");
                assert!(corpo.contains("selHipoteseLegal=31"), "{corpo}");
                " restrito"
            } else {
                ""
            };
            registro
                .lock()
                .unwrap()
                .push(format!("{metodo} {acao} {status}{extra}"));
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });

    let executar = |args: &[&str]| {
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

    let pdf_str = pdf.to_str().unwrap();
    let base: Vec<&str> = if usar_juntar {
        vec![
            "--json",
            "processo",
            "juntar",
            NUP,
            "--arquivo",
            pdf_str,
            "--tipo",
            "Anexo",
            "--acesso",
            "restrito",
            "--hipotese-legal",
            "31#Base B",
        ]
    } else {
        vec![
            "--json",
            "documento",
            "incluir-externo",
            "--processo",
            NUP,
            "--arquivo",
            pdf_str,
            "--tipo",
            "Anexo",
            "--nivel",
            "restrito",
            "--hipotese-legal",
            "31#Base B",
        ]
    };

    let mut previa_args = base.clone();
    if !usar_juntar {
        previa_args.push("--consultar-sei");
    }
    let previa = executar(&previa_args);

    let mut conf_args = base;
    conf_args.push("--confirmar");
    let conf = executar(&conf_args);

    let leitura = executar(&[
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ]);

    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let (total, nivel) = servidor.join().unwrap();
    let eventos = trilha.lock().unwrap().clone();

    assert_eq!(
        previa.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let j_previa = json(&previa);
    assert_eq!(j_previa["confirmado"], false);
    assert_eq!(j_previa["nivel"], "restrito");
    assert_eq!(j_previa["hipotese_legal"], "31");

    assert_eq!(
        conf.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&conf.stderr)
    );
    let j_conf = json(&conf);
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["nivel"], "restrito");
    assert_eq!(j_conf["hipotese_legal"], "31");
    assert_eq!(j_conf["numero_sei"], "050000001");

    assert_eq!(leitura.status.code(), Some(0));
    assert!(
        json(&leitura)["documentos"]
            .to_string()
            .contains("050000001")
    );
    assert_eq!(total, 1);
    let gravado = nivel.expect("sim_documento_nivel gravado");
    assert_eq!(gravado.nivel, 1);
    assert_eq!(gravado.hipotese_id.as_deref(), Some("31"));
    assert_eq!(gravado.hipotese_nome.as_deref(), Some("Base B"));
    assert!(
        eventos
            .iter()
            .any(|e| e == "POST documento_receber 302 restrito")
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e == &"POST hipotese_legal_select_nome_base_legal 200")
            .count(),
        2
    );
}

#[test]
fn processo_juntar_restrito_confirma_e_persiste_hipotese() {
    rodar_juntada_restrita(true);
}

#[test]
fn documento_incluir_externo_restrito_confirma_e_persiste_hipotese() {
    rodar_juntada_restrita(false);
}

#[test]
fn restrito_recusa_hipotese_ausente_ou_publico_com_hipotese_antes_da_sessao() {
    let pasta = Pasta::nova();
    let pdf = pasta.0.join("vazio.pdf");
    std::fs::write(&pdf, b"%PDF-1.4\n%%EOF\n").unwrap();
    let pdf_str = pdf.to_str().unwrap();

    // --acesso publico + --hipotese-legal => HipoteseExigeNivelRestrito antes da sessão
    let conflito = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "--json",
            "processo",
            "juntar",
            NUP,
            "--arquivo",
            pdf_str,
            "--tipo",
            "Anexo",
            "--acesso",
            "publico",
            "--hipotese-legal",
            "31#Base B",
        ])
        .env("IES_URL_CONTROLE_FILE", "/nao/existe/url")
        .output()
        .unwrap();
    falha(&conflito, "HipoteseExigeNivelRestrito");

    // --nivel restrito --confirmar sem --hipotese-legal => NivelRestritoSemHipotese antes da sessão
    let sem_hipotese = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "--json",
            "documento",
            "incluir-externo",
            "--processo",
            NUP,
            "--arquivo",
            pdf_str,
            "--tipo",
            "Anexo",
            "--nivel",
            "restrito",
            "--confirmar",
        ])
        .env("IES_URL_CONTROLE_FILE", "/nao/existe/url")
        .output()
        .unwrap();
    falha(&sem_hipotese, "NivelRestritoSemHipotese");
}
