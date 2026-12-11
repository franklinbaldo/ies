//! Alteração, releitura e recibos do marcador na bancada sintética.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CasoAlteracao {
    Previa,
    Nominal,
    LimparDescricao,
    SemMudanca,
    TrocaUnidade,
    SemEfeito,
    DetalheDivergente,
    PostRecusadoAposEfeito,
}

fn executar_alteracao(caso: CasoAlteracao) {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let c = match caso {
        CasoAlteracao::TrocaUnidade => CasoCadastro::TrocaUnidade,
        CasoAlteracao::SemEfeito => CasoCadastro::SemEfeito,
        CasoAlteracao::DetalheDivergente => CasoCadastro::DetalheDivergente,
        CasoAlteracao::PostRecusadoAposEfeito => CasoCadastro::PostRecusadoAposEfeito,
        _ => CasoCadastro::Nominal,
    };
    let servidor = thread::spawn(move || servidor_cadastro(&backend, &sinal, c));
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || proxy_cadastro(&proxy, &sinal, tls_id, endereco, c));
    let mut args = vec!["--json", "marcador", "alterar", "--id", "501"];
    match caso {
        CasoAlteracao::Previa | CasoAlteracao::Nominal | CasoAlteracao::TrocaUnidade => {
            args.extend(["--nome", "Editado", "--cor", "Branco"]);
        }
        CasoAlteracao::LimparDescricao => args.extend(["--descricao", ""]),
        CasoAlteracao::SemMudanca => {}
        CasoAlteracao::SemEfeito
        | CasoAlteracao::DetalheDivergente
        | CasoAlteracao::PostRecusadoAposEfeito => {
            args.extend(["--nome", "Editado", "--descricao", "Alterada"]);
        }
    }
    if caso != CasoAlteracao::Previa {
        args.push("--confirmar");
    }
    let saida = executar_cli(&pasta, [&controle, &cookie, &origem, &cert], porta, &args);
    parar.store(true, Ordering::SeqCst);
    let pedidos = tunel.join().unwrap();
    let (linhas, seq) = servidor.join().unwrap();
    let nominal = [
        "GET procedimento_controlar",
        "GET marcador_listar",
        "GET marcador_alterar",
        "POST marcador_alterar",
        "GET marcador_listar",
        "GET marcador_alterar",
    ];
    let alterado = matches!(
        caso,
        CasoAlteracao::Nominal | CasoAlteracao::LimparDescricao
    );
    if matches!(
        caso,
        CasoAlteracao::TrocaUnidade
            | CasoAlteracao::SemEfeito
            | CasoAlteracao::DetalheDivergente
            | CasoAlteracao::PostRecusadoAposEfeito
    ) {
        assert_eq!(saida.status.code(), Some(1), "{saida:?} {pedidos:?}");
        assert_eq!(saida.stdout, b"");
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stderr.contains("confira antes de repetir"));
        if caso == CasoAlteracao::PostRecusadoAposEfeito {
            assert!(stderr.contains("ValidacaoRecusadaPeloSei"), "{stderr}");
            assert!(
                stderr.contains("Releitura: estado solicitado observado"),
                "{stderr}"
            );
        }
        let limite = match caso {
            CasoAlteracao::TrocaUnidade | CasoAlteracao::SemEfeito => 5,
            CasoAlteracao::DetalheDivergente | CasoAlteracao::PostRecusadoAposEfeito => 6,
            _ => unreachable!(),
        };
        assert_eq!(pedidos, nominal[..limite]);
    } else {
        assert!(saida.status.success(), "{saida:?} {pedidos:?}");
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["id"], "501");
        assert_eq!(json["alterado"], alterado);
        assert_eq!(json["previa"], caso == CasoAlteracao::Previa);
        assert_eq!(pedidos, nominal[..if alterado { 6 } else { 3 }]);
        assert_eq!(json["requisicoes"], if alterado { 6 } else { 3 });
        assert_eq!(
            json["descricao"],
            if caso == CasoAlteracao::LimparDescricao {
                ""
            } else {
                "Original"
            }
        );
    }
    conferir_foto_alteracao(caso, &linhas, seq);
}

fn conferir_foto_alteracao(caso: CasoAlteracao, linhas: &[LinhaCadastro], seq: i64) {
    let (nome, codigo, descricao) = match caso {
        CasoAlteracao::Nominal => ("Editado", "1", "Original"),
        CasoAlteracao::LimparDescricao => ("Anterior", "0", ""),
        CasoAlteracao::DetalheDivergente | CasoAlteracao::PostRecusadoAposEfeito => {
            ("Editado", "0", "Alterada")
        }
        _ => ("Anterior", "0", "Original"),
    };
    let esperadas: [LinhaCadastro; 2] = [
        (
            501,
            "TESTE".into(),
            nome.into(),
            codigo.into(),
            descricao.into(),
            true,
        ),
        (
            502,
            "OUTRA".into(),
            "Sentinela".into(),
            "0".into(),
            "Original".into(),
            false,
        ),
    ];
    assert_eq!(linhas, esperadas.as_slice());
    assert_eq!(seq, 502);
}

#[test]
fn alteracao_previa_nao_escreve() {
    executar_alteracao(CasoAlteracao::Previa);
}

#[test]
fn alteracao_preserva_id_e_descricao_omitida() {
    executar_alteracao(CasoAlteracao::Nominal);
}

#[test]
fn alteracao_descricao_vazia_limpa_explicitamente() {
    executar_alteracao(CasoAlteracao::LimparDescricao);
}

#[test]
fn alteracao_sem_mudanca_nao_emite_post() {
    executar_alteracao(CasoAlteracao::SemMudanca);
}

#[test]
fn alteracao_troca_unidade_nao_escreve() {
    executar_alteracao(CasoAlteracao::TrocaUnidade);
}

#[test]
fn alteracao_302_sem_efeito_nao_emite_recibo() {
    executar_alteracao(CasoAlteracao::SemEfeito);
}

#[test]
fn alteracao_detalhe_divergente_preserva_efeito_sem_recibo() {
    executar_alteracao(CasoAlteracao::DetalheDivergente);
}

#[test]
fn alteracao_recusada_apos_efeito_preserva_causa_e_releitura() {
    executar_alteracao(CasoAlteracao::PostRecusadoAposEfeito);
}
