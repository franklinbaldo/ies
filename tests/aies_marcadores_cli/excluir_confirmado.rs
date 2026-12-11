//! Exclusão definitiva: CLI, TLS, anti-IES e SQLite independente.
use super::*;

fn executar_exclusao(caso: CasoCadastro) {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || servidor_cadastro(&backend, &sinal, caso));
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || proxy_cadastro(&proxy, &sinal, tls_id, endereco, caso));
    let mut args = vec![
        "__sem_indice",
        "--json",
        "marcador",
        "excluir",
        "--id",
        "501",
    ];
    let previa = executar_cli(&pasta, [&controle, &cookie, &origem, &cert], porta, &args);
    assert!(previa.status.success(), "{previa:?}");
    let r: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(r["nome"], "Anterior");
    assert_eq!(r["unidade"], "TESTE");
    assert_eq!(r["previa"], true);
    assert_eq!(r["excluido"], false);
    assert_eq!(r["requisicoes"], 3);
    args.push("--confirmar");
    let saida = executar_cli(&pasta, [&controle, &cookie, &origem, &cert], porta, &args);
    parar.store(true, Ordering::SeqCst);
    let trilha = tunel.join().unwrap();
    let (linhas, seq) = servidor.join().unwrap();
    assert_eq!(
        trilha,
        [
            "GET procedimento_controlar",
            "GET marcador_listar",
            "GET marcador_alterar",
            "GET procedimento_controlar",
            "GET marcador_listar",
            "GET marcador_alterar",
            "POST marcador_excluir",
            "GET marcador_listar",
        ]
    );
    assert_eq!(seq, 502);
    assert_eq!(linhas.last().unwrap().0, 502);
    assert_eq!(linhas.last().unwrap().2, "Sentinela");
    assert_eq!(
        linhas.len(),
        if caso == CasoCadastro::SemEfeito {
            2
        } else {
            1
        }
    );
    if caso == CasoCadastro::Nominal {
        assert!(saida.status.success(), "{saida:?}");
        let r: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(r["id"], "501");
        assert_eq!(r["excluido"], true);
        assert_eq!(r["previa"], false);
        assert_eq!(r["requisicoes"], 5);
    } else if caso == CasoCadastro::PostRecusadoAposEfeito {
        assert_eq!(saida.status.code(), Some(1), "{saida:?}");
        assert!(saida.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stderr.contains("ValidacaoRecusadaPeloSei"), "{stderr}");
        assert!(
            stderr.contains("Releitura: estado solicitado observado"),
            "{stderr}"
        );
    } else {
        assert_eq!(saida.status.code(), Some(1), "{saida:?}");
        assert!(saida.stdout.is_empty());
        assert!(String::from_utf8_lossy(&saida.stderr).contains("confira antes de repetir"));
    }
}

#[test]
fn excluir_marcador_previa_e_confirmacao() {
    executar_exclusao(CasoCadastro::Nominal);
}

#[test]
fn excluir_marcador_302_sem_efeito() {
    executar_exclusao(CasoCadastro::SemEfeito);
}

#[test]
fn excluir_marcador_releitura_indisponivel() {
    executar_exclusao(CasoCadastro::EstadoReleituraIndisponivel);
}

#[test]
fn excluir_marcador_recusado_pelo_sei_apos_efeito_preserva_evidencia() {
    executar_exclusao(CasoCadastro::PostRecusadoAposEfeito);
}
