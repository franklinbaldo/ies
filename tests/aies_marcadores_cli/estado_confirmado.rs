//! #880: ciclo de estado e contraprovas pós-POST na bancada sintética.
use super::*;

fn conferir_recibo(saida: &Output, verbo: &str, confirmar: bool, alterado: bool, anterior: &str) {
    assert!(saida.status.success(), "{saida:?}");
    let r: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(r["id"], "501");
    assert_eq!(r["unidade"], "TESTE");
    assert_eq!(r["alterado"], alterado);
    assert_eq!(r["previa"], !confirmar);
    assert_eq!(r["estado_anterior"], anterior);
    assert_eq!(
        r["estado_pedido"],
        if verbo == "desativar" {
            "inativo"
        } else {
            "ativo"
        }
    );
    assert_eq!(r["requisicoes"], if alterado { 5 } else { 2 });
}

fn executar_estado(caso: CasoCadastro, ciclo: bool) {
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
    let passos = [
        ("desativar", false, false, "ativo"),
        ("desativar", true, true, "ativo"),
        ("desativar", true, false, "inativo"),
        ("reativar", true, true, "inativo"),
    ];
    let falha = caso != CasoCadastro::Nominal;
    let passos = if ciclo { &passos[..] } else { &passos[1..2] };
    for &(verbo, confirmar, alterado, anterior) in passos {
        let mut args = vec!["__sem_indice", "--json", "marcador", verbo, "--id", "501"];
        if confirmar {
            args.push("--confirmar");
        }
        let saida = executar_cli(&pasta, [&controle, &cookie, &origem, &cert], porta, &args);
        if falha {
            assert_eq!(saida.status.code(), Some(1), "{saida:?}");
            assert!(saida.stdout.is_empty());
            let stderr = String::from_utf8_lossy(&saida.stderr);
            if caso == CasoCadastro::PostRecusadoAposEfeito {
                assert!(stderr.contains("ValidacaoRecusadaPeloSei"), "{stderr}");
                assert!(
                    stderr.contains("Releitura: estado solicitado observado"),
                    "{stderr}"
                );
            } else {
                assert!(stderr.contains("confira antes de repetir"), "{stderr}");
            }
        } else {
            conferir_recibo(&saida, verbo, confirmar, alterado, anterior);
        }
    }
    parar.store(true, Ordering::SeqCst);
    let trilha = tunel.join().unwrap();
    let (linhas, seq) = servidor.join().unwrap();
    let mut esperado = Vec::new();
    for &(verbo, _, alterado, _) in passos {
        esperado.extend(["GET procedimento_controlar", "GET marcador_listar"]);
        if alterado {
            esperado.extend([
                "GET marcador_alterar",
                if verbo == "desativar" {
                    "POST marcador_desativar"
                } else {
                    "POST marcador_reativar"
                },
                "GET marcador_listar",
            ]);
        }
    }
    assert_eq!(trilha, esperado);
    assert_eq!(seq, 502);
    assert_eq!(
        linhas,
        vec![
            (
                501,
                "TESTE".into(),
                "Anterior".into(),
                "0".into(),
                "Original".into(),
                ciclo || caso == CasoCadastro::SemEfeito,
            ),
            (
                502,
                "OUTRA".into(),
                "Sentinela".into(),
                "0".into(),
                "Original".into(),
                false,
            ),
        ]
    );
}

#[test]
fn estado_marcador_ciclo_sem_exclusao() {
    executar_estado(CasoCadastro::Nominal, true);
}

#[test]
fn estado_marcador_desativacao_preserva_campos() {
    executar_estado(CasoCadastro::Nominal, false);
}

#[test]
fn estado_marcador_302_sem_efeito_nao_emite_recibo() {
    executar_estado(CasoCadastro::SemEfeito, false);
}

#[test]
fn estado_marcador_releitura_indisponivel_preserva_efeito_sem_recibo() {
    executar_estado(CasoCadastro::EstadoReleituraIndisponivel, false);
}

#[test]
fn estado_marcador_post_recusado_apos_efeito_preserva_efeito_sem_recibo() {
    executar_estado(CasoCadastro::PostRecusadoAposEfeito, false);
}
