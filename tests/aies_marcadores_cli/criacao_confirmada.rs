//! #880 R445, CLI real + TLS local + anti-IES + SQL; escrito, `NOT_RUN`.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CasoCadastro {
    Nominal,
    SemEfeito,
    DetalheDivergente,
    EstadoReleituraIndisponivel,
    Duplicidade,
    TrocaUnidade,
}

type LinhaCadastro = (i64, String, String, String, String, bool);

fn foto(b: &Connection) -> (Vec<LinhaCadastro>, i64) {
    let itens = b
        .prepare(
            "SELECT id,unidade,nome,codigo,descricao,ativo FROM marcador_cadastro_item ORDER BY id",
        )
        .unwrap()
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let seq = b
        .query_row(
            "SELECT seq FROM sqlite_sequence WHERE name='marcador_cadastro_item'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    (itens, seq)
}

fn semear(b: &Connection) {
    b.execute_batch(iesei::cadastro_marcadores_sintetico::ESQUEMA)
        .unwrap();
    for unidade in ["TESTE", "OUTRA"] {
        b.execute(
            "INSERT INTO marcador_cadastro_escopo VALUES (?1,?2,?3)",
            [ORIGEM, CENARIO, unidade],
        )
        .unwrap();
    }
    b.execute_batch("INSERT INTO marcador_cadastro_cor VALUES ('0','Preto'), ('1','Branco');")
        .unwrap();
    for (id, unidade, nome, ativo) in [
        (501, "TESTE", "Anterior", true),
        (502, "OUTRA", "Sentinela", false),
    ] {
        b.execute(
            "INSERT INTO marcador_cadastro_item
            (id,origem,cenario,unidade,nome,chave_nome,codigo,descricao,ativo)
            VALUES (?1,?2,?3,?4,?5,?6,'0','Original',?7)",
            rusqlite::params![
                id,
                ORIGEM,
                CENARIO,
                unidade,
                nome,
                nome.to_lowercase(),
                ativo
            ],
        )
        .unwrap();
    }
}

fn servidor_cadastro(
    backend: &TcpListener,
    sinal: &AtomicBool,
    caso: CasoCadastro,
) -> (Vec<LinhaCadastro>, i64) {
    let (b, instalacao) = estado(false, true);
    semear(&b);
    let processo = marcadores::ler(&b, &instalacao, CENARIO, "10", "TESTE")
        .unwrap()
        .unwrap();
    let mut n = 0;
    while let Some(mut tcp) = aceitar(backend, sinal) {
        atender_http(&mut tcp, Some((&b, &instalacao, CENARIO))).unwrap();
        n += 1;
        // Terceira requisição é GET do formulário. Só depois mudar a unidade.
        if n == 3 && caso == CasoCadastro::TrocaUnidade {
            b.execute(
                "UPDATE controle_resumido SET unidade='OUTRA' WHERE origem=?1 AND cenario=?2",
                [ORIGEM, CENARIO],
            )
            .unwrap();
        }
    }
    assert_eq!(
        marcadores::ler(&b, &instalacao, CENARIO, "10", "TESTE")
            .unwrap()
            .unwrap(),
        processo
    );
    foto(&b)
}

fn proxy_cadastro(
    proxy: &TcpListener,
    sinal: &AtomicBool,
    tls_id: native_tls::Identity,
    endereco: std::net::SocketAddr,
    caso: CasoCadastro,
) -> Vec<String> {
    let tls = TlsAcceptor::new(tls_id).unwrap();
    let mut trilha = Vec::new();
    while let Some(mut tcp) = aceitar(proxy, sinal) {
        let (connect, _) = pedido_http(&mut tcp);
        assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
        tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .unwrap();
        let mut canal = tls.accept(tcp).unwrap();
        let (req, evento) = pedido_http(&mut canal);
        if evento == "POST marcador_cadastrar" {
            let inicio = req.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
            let campos: Vec<_> = form_urlencoded::parse(&req[inicio..]).collect();
            let esperado = [
                ("sbmCadastrarMarcador", "Salvar"),
                ("hdnStaIcone", "0"),
                ("txtNome", "Á&B"),
                ("txaDescricao", "\nx+y"),
            ];
            assert_eq!(campos.len(), esperado.len());
            for (nome, valor) in esperado {
                assert_eq!(
                    campos
                        .iter()
                        .filter(|(n, v)| n.as_ref() == nome && v.as_ref() == valor)
                        .count(),
                    1
                );
            }
        }
        let sem_efeito = caso == CasoCadastro::SemEfeito
            && matches!(
                evento.as_str(),
                "POST marcador_cadastrar"
                    | "POST marcador_alterar"
                    | "POST marcador_desativar"
                    | "POST marcador_reativar"
                    | "POST marcador_excluir"
            );
        let mut resposta = if sem_efeito
            && matches!(
                evento.as_str(),
                "POST marcador_desativar" | "POST marcador_reativar" | "POST marcador_excluir"
            ) {
            format!("HTTP/1.1 302 Found\r\nLocation: controlador.php?acao=marcador_listar&infra_hash={}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: 0\r\nConnection: close\r\n\r\n","a".repeat(64)).into_bytes()
        } else if sem_efeito {
            // 302 plausível, sem encaminhar o POST ao backend.
            let id = if evento == "POST marcador_cadastrar" {
                503
            } else {
                501
            };
            format!("HTTP/1.1 302 Found\r\nLocation: controlador.php?acao=marcador_alterar&id_marcador={id}&infra_hash={}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: 0\r\nConnection: close\r\n\r\n","a".repeat(64)).into_bytes()
        } else {
            let mut destino = TcpStream::connect(endereco).unwrap();
            destino.write_all(&req).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            resposta
        };
        if caso == CasoCadastro::DetalheDivergente && evento == "GET marcador_alterar" {
            assert!(resposta.starts_with(b"HTTP/1.1 200 "));
            // Somente releitura após o POST; preserva Content-Length.
            if trilha.iter().any(|e| e == "POST marcador_cadastrar") {
                trocar_unico(&mut resposta, b"x+y</textarea>", b"x-y</textarea>");
            } else if trilha.iter().any(|e| e == "POST marcador_alterar") {
                // Detalhe internamente coerente, mas diferente do valor solicitado.
                trocar_unico(
                    &mut resposta,
                    b"Alterada</textarea>",
                    b"Original</textarea>",
                );
                trocar_unico(
                    &mut resposta,
                    b"hdnDescricaoAnterior' value='Alterada'",
                    b"hdnDescricaoAnterior' value='Original'",
                );
            }
        }
        if caso == CasoCadastro::EstadoReleituraIndisponivel
            && evento == "GET marcador_listar"
            && trilha
                .iter()
                .any(|e| e == "POST marcador_desativar" || e == "POST marcador_excluir")
        {
            resposta = b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
        }
        trilha.push(evento);
        canal.write_all(&resposta).unwrap();
        canal.flush().unwrap();
    }
    trilha
}

fn trocar_unico(resposta: &mut [u8], antes: &[u8], depois: &[u8]) {
    assert_eq!(antes.len(), depois.len());
    let mut posicoes = resposta
        .windows(antes.len())
        .enumerate()
        .filter_map(|(i, janela)| (janela == antes).then_some(i));
    let i = posicoes.next().expect("valor persistido no detalhe");
    assert_eq!(posicoes.next(), None);
    resposta[i..i + antes.len()].copy_from_slice(depois);
}

fn executar_cadastro(caso: CasoCadastro) {
    executar_cadastro_com_indice(caso, false);
}

pub(super) fn executar_cadastro_aquecido() {
    executar_cadastro_com_indice(CasoCadastro::Nominal, true);
}

#[test]
fn cadastro_confirmado_reusa_catalogo_aquecido_e_rele_a_lista() {
    executar_cadastro_aquecido();
}

fn executar_cadastro_com_indice(caso: CasoCadastro, aquecido: bool) {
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
    let nome = if caso == CasoCadastro::Duplicidade {
        "anterior"
    } else {
        "Á&B"
    };
    let prefixo = if aquecido {
        let saida = executar_cli(
            &pasta,
            [&controle, &cookie, &origem, &cert],
            porta,
            &["--json", "--unidade", "TESTE", "marcador", "listar"],
        );
        assert_eq!(saida.status.code(), Some(0), "{saida:?}");
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["requisicoes"], 2);
        2
    } else {
        0
    };
    let saida = executar_cli(
        &pasta,
        [&controle, &cookie, &origem, &cert],
        porta,
        &[
            "--json",
            "marcador",
            "criar",
            "--nome",
            nome,
            "--cor",
            "Preto",
            "--descricao",
            "\nx+y",
            "--confirmar",
        ],
    );
    parar.store(true, Ordering::SeqCst);
    let pedidos = tunel.join().unwrap();
    let (linhas, seq) = servidor.join().unwrap();
    let nominal = [
        "GET procedimento_controlar",
        "GET marcador_listar",
        "GET marcador_cadastrar",
        "POST marcador_cadastrar",
        "GET marcador_listar",
        "GET marcador_alterar",
    ];
    let mut esperado = vec![
        (
            501,
            "TESTE".into(),
            "Anterior".into(),
            "0".into(),
            "Original".into(),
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
    match caso {
        CasoCadastro::Nominal | CasoCadastro::DetalheDivergente => {
            if caso == CasoCadastro::DetalheDivergente {
                assert_eq!(saida.status.code(), Some(1), "{saida:?} {pedidos:?}");
                assert_eq!(saida.stdout, b"");
                assert!(
                    String::from_utf8_lossy(&saida.stderr).contains("confira antes de repetir")
                );
            } else {
                assert!(saida.status.success(), "{saida:?} {pedidos:?}");
            }
            let criacao = &pedidos[prefixo..];
            if aquecido {
                assert_eq!(
                    criacao,
                    [
                        "GET marcador_listar",
                        "GET marcador_cadastrar",
                        "POST marcador_cadastrar",
                        "GET marcador_listar",
                        "GET marcador_alterar",
                    ]
                );
            } else {
                assert_eq!(criacao, nominal);
            }
            if caso == CasoCadastro::Nominal {
                conferir_recibo(&saida, criacao, if aquecido { 5 } else { 6 });
            }
            esperado.push((
                503,
                "TESTE".into(),
                "Á&B".into(),
                "0".into(),
                "\nx+y".into(),
                true,
            ));
            assert_eq!(seq, 503);
        }
        _ => {
            assert_eq!(saida.status.code(), Some(1), "{saida:?} {pedidos:?}");
            assert_eq!(saida.stdout, b"");
            let limite = match caso {
                CasoCadastro::Duplicidade => 2,
                CasoCadastro::TrocaUnidade => 4,
                CasoCadastro::SemEfeito => 5,
                CasoCadastro::Nominal
                | CasoCadastro::DetalheDivergente
                | CasoCadastro::EstadoReleituraIndisponivel => unreachable!(),
            };
            assert_eq!(pedidos, nominal[..limite]);
            assert_eq!(seq, 502);
        }
    }
    assert_eq!(linhas, esperado);
}

fn conferir_recibo(saida: &Output, pedidos: &[String], requisicoes: u8) {
    assert!(saida.status.success(), "{saida:?} {pedidos:?}");
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["criado"], true);
    assert_eq!(json["id"], "503");
    assert_eq!(json["unidade"], "TESTE");
    assert_eq!(json["codigo_cor"], "0");
    assert_eq!(json["descricao"], "\nx+y");
    assert_eq!(json["requisicoes"], requisicoes);
}

#[test]
fn cadastro_detalhe_divergente_preserva_efeito_sem_recibo() {
    executar_cadastro(CasoCadastro::DetalheDivergente);
}

#[test]
fn cadastro_confirmado_uma_escrita_e_releitura() {
    executar_cadastro(CasoCadastro::Nominal);
}
#[test]
fn cadastro_302_sem_efeito_nao_emite_recibo() {
    executar_cadastro(CasoCadastro::SemEfeito);
}
#[test]
fn cadastro_duplicado_nao_emite_post() {
    executar_cadastro(CasoCadastro::Duplicidade);
}
#[test]
fn cadastro_troca_de_unidade_entre_formulario_e_post() {
    executar_cadastro(CasoCadastro::TrocaUnidade);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CasoAlteracao {
    Previa,
    Nominal,
    LimparDescricao,
    SemMudanca,
    TrocaUnidade,
    SemEfeito,
    DetalheDivergente,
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
        CasoAlteracao::SemEfeito | CasoAlteracao::DetalheDivergente => {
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
        CasoAlteracao::TrocaUnidade | CasoAlteracao::SemEfeito | CasoAlteracao::DetalheDivergente
    ) {
        assert_eq!(saida.status.code(), Some(1), "{saida:?} {pedidos:?}");
        assert_eq!(saida.stdout, b"");
        assert!(String::from_utf8_lossy(&saida.stderr).contains("confira antes de repetir"));
        let limite = match caso {
            CasoAlteracao::TrocaUnidade => 4,
            CasoAlteracao::SemEfeito => 5,
            CasoAlteracao::DetalheDivergente => 6,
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
        CasoAlteracao::DetalheDivergente => ("Editado", "0", "Alterada"),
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

#[path = "estado_confirmado.rs"]
mod estado_confirmado;

#[path = "excluir_confirmado.rs"]
mod excluir_confirmado;

#[path = "catalogo_troca_sn.rs"]
mod catalogo_troca_sn;

#[path = "reuso_mutacoes_catalogo.rs"]
mod reuso_mutacoes_catalogo;
