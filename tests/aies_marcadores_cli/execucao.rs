use super::*;

pub(super) fn executar_com_opcoes(
    caso: Caso,
    preaquecer: bool,
    sem_indice: bool,
    previa_humana: bool,
    unidade: Option<&str>,
) -> (u64, usize, Vec<String>, serde_json::Value) {
    executar_interno(caso, preaquecer, sem_indice, previa_humana, unidade, None)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ReleituraArvoreAposPost {
    UrlRenovada,
    LinkDeOutroProcesso,
}

pub(super) fn executar_com_oferta_desmentida(
    caso: Caso,
    releitura: ReleituraArvoreAposPost,
) -> (u64, usize, Vec<String>, serde_json::Value) {
    executar_interno(caso, false, true, false, None, Some(releitura))
}

fn executar_interno(
    caso: Caso,
    preaquecer: bool,
    sem_indice: bool,
    previa_humana: bool,
    unidade: Option<&str>,
    releitura_rotativa: Option<ReleituraArvoreAposPost>,
) -> (u64, usize, Vec<String>, serde_json::Value) {
    let (sem_marcadores, com_catalogo, nao_confirmado) = propriedades_do_caso(caso);
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta_proxy = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = if matches!(caso, Caso::RetirarConfirmado) {
            estado_com_marcador_restante()
        } else {
            estado(sem_marcadores, com_catalogo)
        };
        while let Some(mut cliente) = aceitar(&backend, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        marcadores::ler(&banco, &instalacao, CENARIO, "10", "TESTE")
            .unwrap()
            .unwrap()
    });
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let pedidos = Arc::clone(&trilha);
    // Inspecionar somente estrutura do GET, sem URLs ou corpos em logs.
    let controles = Arc::new(Mutex::new(Vec::<(bool, bool, bool)>::new()));
    let controles_no_tunel = Arc::clone(&controles);
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut post_visto = false;
        let mut oferta_desmentida = false;
        let mut arvore_pos_post = false;
        let mut ultima_evento = String::new();
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (req, evento) = pedido_http(&mut canal);
            let mut destino = TcpStream::connect(endereco).unwrap();
            destino.write_all(&req).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            injetar_resposta_inconclusiva(&mut resposta, &evento, nao_confirmado);
            if releitura_rotativa.is_some() {
                if evento == "POST andamento_marcador_cadastrar" {
                    post_visto = true;
                } else if post_visto
                    && !oferta_desmentida
                    && evento == "GET andamento_marcador_gerenciar"
                {
                    resposta = resposta_404();
                    oferta_desmentida = true;
                } else if post_visto
                    && oferta_desmentida
                    && !arvore_pos_post
                    && evento == "GET procedimento_visualizar"
                {
                    arvore_pos_post = true;
                    match releitura_rotativa.unwrap() {
                        ReleituraArvoreAposPost::UrlRenovada => {
                            let texto = std::str::from_utf8(&resposta).unwrap();
                            let hash_antigo = "4".repeat(64);
                            let hash_novo = "5".repeat(64);
                            let rotacionada = texto.replace(&hash_antigo, &hash_novo);
                            assert_ne!(
                                rotacionada, texto,
                                "a árvore deve publicar a oferta sintética"
                            );
                            resposta = rotacionada.into_bytes();
                        }
                        ReleituraArvoreAposPost::LinkDeOutroProcesso => {
                            if ultima_evento == "GET andamento_marcador_gerenciar" {
                                let texto = std::str::from_utf8(&resposta).unwrap();
                                let (antes, depois) = texto
                                    .split_once("acao=andamento_marcador_gerenciar")
                                    .expect("link do marcador publicado na árvore");
                                let (link, restante) = depois
                                    .split_once("id_procedimento=10")
                                    .expect("identidade na oferta do marcador");
                                resposta = format!("{antes}acao=andamento_marcador_gerenciar{link}id_procedimento=99{restante}").into_bytes();
                            }
                        }
                    }
                }
            }
            if evento == "GET andamento_marcador_gerenciar"
                && resposta.starts_with(b"HTTP/1.1 200 ")
            {
                let tela = String::from_utf8_lossy(&resposta);
                controles_no_tunel.lock().unwrap().push((
                    tela.contains("id='btnAdicionar'"),
                    tela.contains("id='btnRemover'"),
                    tela.contains("acaoRemover("),
                ));
            }
            pedidos.lock().unwrap().push(evento.clone());
            ultima_evento = evento;
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let arquivos = [
        controle.as_path(),
        cookie.as_path(),
        origem.as_path(),
        cert.as_path(),
    ];
    let requisicoes_de_aquecimento = if preaquecer {
        let mut argumentos = vec![
            "--json",
            "processo",
            NUP,
            "--sem-andamentos",
            "--sem-documentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ];
        if let Some(unidade) = unidade {
            argumentos.extend(["--unidade", unidade]);
        }
        let aquecimento = executar_cli(&pasta, arquivos, porta_proxy, &argumentos);
        assert_eq!(aquecimento.status.code(), Some(0));
        let json: serde_json::Value = serde_json::from_slice(&aquecimento.stdout).unwrap();
        usize::try_from(json["requisicoes"].as_u64().unwrap()).unwrap()
    } else {
        0
    };
    let saida = executar_caso_cli(&pasta, arquivos, porta_proxy, caso, sem_indice, unidade);
    if matches!(caso, Caso::RetirarPresente) && previa_humana {
        conferir_previa_humana(&pasta, arquivos, porta_proxy);
    }
    // Segunda execução independente: identidade e ausência de alteração persistidas.
    let mut argumentos_releitura = vec![
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-documentos",
        "--sem-propriedades",
    ];
    if sem_indice {
        argumentos_releitura.push("__sem_indice");
    }
    let releitura = executar_cli(&pasta, arquivos, porta_proxy, &argumentos_releitura);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let persistido = servidor.join().unwrap();
    let pedidos = trilha.lock().unwrap().clone();
    let controles = controles.lock().unwrap().clone();
    // Uma atribuição altera o estado: o GET inicial é 302, mas a releitura
    // posterior ao POST já pode renderizar a tabela com seus controles.
    let gerenciador_servido =
        !sem_marcadores || matches!(caso, Caso::AtribuirConfirmado | Caso::AtribuirNaoConfirmado);
    conferir_controles(&controles, !gerenciador_servido);
    conferir(&saida, &releitura, &persistido, &pedidos, caso);
    let (requisicoes, resultado) = if saida.status.success() {
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        (json["requisicoes"].as_u64().unwrap(), json)
    } else {
        (0, serde_json::Value::Null)
    };
    (requisicoes, requisicoes_de_aquecimento, pedidos, resultado)
}

fn resposta_404() -> Vec<u8> {
    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()
}

/// Retirar o marcador procurado sem esvaziar a tabela comprova que a lista
/// assinada continua legível depois da escrita e admite a releitura direta.
fn estado_com_marcador_restante() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = estado(false, false);
    marcadores::registrar(
        &mut banco,
        &instalacao,
        CENARIO,
        "10",
        "TESTE",
        &Observacao {
            total_declarado: 2,
            itens: vec![
                Marcador {
                    id: "501".into(),
                    nome: "Revisão".into(),
                    cor: "azul".into(),
                    texto: Some("Conferir".into()),
                    usuario: Some("aluno1".into()),
                    data_hora: "04/11/2026 09:00".into(),
                },
                Marcador {
                    id: "502".into(),
                    nome: "Acompanhar".into(),
                    cor: "verde".into(),
                    texto: None,
                    usuario: Some("aluno2".into()),
                    data_hora: "04/11/2026 09:01".into(),
                },
            ],
        },
    )
    .unwrap();
    (banco, instalacao)
}
