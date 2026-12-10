//! Jornada sintética: listar recebidos e atribuir um processo da lista.
use super::*;

struct Medicao {
    lista: usize,
    atribuicao: usize,
    eventos: Vec<String>,
    saida_lista: Output,
    saida_atribuicao: Output,
    atribuicao_final: String,
}

fn banco_com_processo_listado() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let linha = Linha {
        id: "10".into(),
        numero: NUP.into(),
        visualizado: true,
        sigiloso: false,
    };
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::nova(
                Some(1),
                Some(iesei::observacao::FaixaObservada::nova(1, 1).unwrap()),
                vec![linha],
            )
            .unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut db,
        &origem,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: NUP.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    atribuicoes::registrar(
        &mut db,
        &origem,
        CENARIO,
        "10",
        "TESTE",
        &Observacao {
            login_atual: "aluno1".into(),
            usuarios: vec![
                Usuario {
                    id: "7".into(),
                    login: "aluno1".into(),
                    nome: "Pessoa 1".into(),
                },
                Usuario {
                    id: "8".into(),
                    login: "aluno2".into(),
                    nome: "Pessoa 2".into(),
                },
            ],
        },
    )
    .unwrap();
    (db, origem)
}

fn medir(indice: ModoDoIndice) -> Medicao {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.treinamento.unb.br");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64),
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let endereco = escuta.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (db, origem) = banco_com_processo_listado();
        while let Some(mut canal) = aceitar(&escuta, &parar_servidor) {
            atender_http(&mut canal, Some((&db, &origem, CENARIO))).unwrap();
        }
        atribuicoes::ler(&db, &origem, CENARIO, "10", "TESTE")
            .unwrap()
            .unwrap()
            .login_atual
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            let (connect, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.treinamento.unb.br:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, evento) = pedido(&mut canal);
            let resposta =
                responder_local(endereco, &bytes, &evento, RespostaPost::Original, false);
            eventos_proxy.lock().unwrap().push(evento);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let arquivos = [
        url.as_path(),
        cookie.as_path(),
        origem.as_path(),
        cert.as_path(),
    ];
    let saida_lista = executar_cli(
        arquivos,
        &pasta,
        porta,
        &["--json", "unidade", "recebidos"],
        indice,
    );
    let lista = eventos.lock().unwrap().len();
    let saida_atribuicao = executar_cli(
        arquivos,
        &pasta,
        porta,
        &[
            "--json",
            "processo",
            "atribuir",
            NUP,
            "--usuario",
            "aluno2",
            "--confirmar",
        ],
        indice,
    );
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let atribuicao_final = servidor.join().unwrap();
    let eventos = eventos.lock().unwrap().clone();
    Medicao {
        lista,
        atribuicao: eventos.len() - lista,
        eventos,
        saida_lista,
        saida_atribuicao,
        atribuicao_final,
    }
}

fn json(saida: &Output) -> serde_json::Value {
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn listagem_recebidos_publica_link_reaproveitado_na_atribuicao() {
    let frio = medir(ModoDoIndice::Desligado);
    let vazio = medir(ModoDoIndice::Vazio);
    let lista_fria = json(&frio.saida_lista);
    let lista_vazia = json(&vazio.saida_lista);
    let atribuicao_fria = json(&frio.saida_atribuicao);
    let atribuicao_vazia = json(&vazio.saida_atribuicao);

    assert_eq!(lista_fria["unidade"], "TESTE");
    assert_eq!(lista_vazia["unidade"], "TESTE");
    assert_eq!(lista_fria["processos"][0]["numero"], NUP);
    assert_eq!(lista_vazia["processos"][0]["numero"], NUP);
    assert_eq!(atribuicao_fria["confirmado"], true);
    assert_eq!(atribuicao_vazia["confirmado"], true);
    assert_eq!(frio.atribuicao_final, "aluno2");
    assert_eq!(vazio.atribuicao_final, "aluno2");
    assert_eq!(frio.lista, 1, "trilha fria: {:?}", frio.eventos);
    assert_eq!(vazio.lista, 1, "trilha indexada: {:?}", vazio.eventos);
    assert_eq!(frio.atribuicao, 6, "trilha fria: {:?}", frio.eventos);
    assert_eq!(vazio.atribuicao, 5, "trilha indexada: {:?}", vazio.eventos);
    assert_eq!(
        frio.atribuicao,
        atribuicao_fria["requisicoes"].as_u64().unwrap() as usize,
        "trilha fria: {:?}",
        frio.eventos
    );
    assert_eq!(
        vazio.atribuicao,
        atribuicao_vazia["requisicoes"].as_u64().unwrap() as usize,
        "trilha indexada: {:?}",
        vazio.eventos
    );
    assert_eq!(
        frio.eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
            .count(),
        1
    );
    assert_eq!(
        vazio
            .eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
            .count(),
        1
    );
    let atribuicao_fria_eventos = &frio.eventos[frio.lista..];
    let atribuicao_indexada_eventos = &vazio.eventos[vazio.lista..];
    eprintln!(
        "jornada recebidos→atribuição: índice desligado lista={}/atribuição={}, eventos={:?}; SQLite inicialmente vazio lista={}/atribuição={}, eventos={:?}",
        frio.lista, frio.atribuicao, frio.eventos, vazio.lista, vazio.atribuicao, vazio.eventos,
    );
    assert!(
        atribuicao_fria_eventos.contains(&"GET procedimento_controlar".to_owned()),
        "sem índice, a atribuição relê o Controle: {atribuicao_fria_eventos:?}"
    );
    assert!(
        !atribuicao_indexada_eventos.contains(&"GET procedimento_controlar".to_owned()),
        "o link da lista deve dispensar o Controle na atribuição: {atribuicao_indexada_eventos:?}"
    );
    for trilha in [atribuicao_fria_eventos, atribuicao_indexada_eventos] {
        let post = trilha
            .iter()
            .position(|evento| evento == "POST procedimento_atribuicao_cadastrar")
            .unwrap();
        assert_eq!(
            &trilha[post + 1..],
            ["GET procedimento_visualizar"],
            "a confirmação mantém a releitura independente: {trilha:?}"
        );
    }
    let totais = (frio.lista + frio.atribuicao, vazio.lista + vazio.atribuicao);
    assert_eq!(
        totais,
        (7, 6),
        "frios: lista={}, atribuição={}, eventos={:?}; com SQLite vazio: lista={}, atribuição={}, eventos={:?}",
        frio.lista,
        frio.atribuicao,
        frio.eventos,
        vazio.lista,
        vazio.atribuicao,
        vazio.eventos,
    );
}
