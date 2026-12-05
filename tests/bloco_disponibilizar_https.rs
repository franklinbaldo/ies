//! R456 / #876: candidato privado, depende da fatia R452-R455.
//! Copiar para tests/bloco_disponibilizar_https.rs após reancoragem.
//! Não compilado, não replay PEN3. Reancorado em d0a3a0ed2894e8abe682c632eb1f89abd13a4030.
#![cfg(unix)]
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;
#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};
const ORIGEM: &str = "https://sei.test/sei";
const HASH: &str = "4444444444444444444444444444444444444444444444444444444444444444";
const ACAO: &str = "bloco_assinatura_disponibilizar_sintetico";
const LISTA: &str = "GET /sei/controlador.php acao=bloco_assinatura_listar";
const POST: &str = "POST /sei/controlador.php acao=bloco_assinatura_disponibilizar_sintetico";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Caso {
    Previa,
    Confirmar,
    ListaAdulteradaPrevia,
    ListaAdulteradaConfirmar,
    SemEfeito,
    AcaoResidual,
    AcaoForjada,
    AcaoDuplicada,
    OrigemNaoSintetica,
    OrigemTreinamentoPrevia,
    OrigemTreinamentoConfirmar,
    PerdeResposta,
    TrocaUnidade,
    PerdeWhitespace,
    LocationInvalidoPosCommit,
    PerdeMembro,
    AmbiguidadeLexical,
    TrocaIdDestino,
}
impl Caso {
    fn confirmar(self) -> bool {
        !matches!(
            self,
            Self::Previa | Self::ListaAdulteradaPrevia | Self::OrigemTreinamentoPrevia
        )
    }
    fn efetiva(self) -> bool {
        matches!(
            self,
            Self::Confirmar
                | Self::AcaoResidual
                | Self::AcaoForjada
                | Self::AcaoDuplicada
                | Self::PerdeResposta
                | Self::PerdeWhitespace
                | Self::LocationInvalidoPosCommit
                | Self::PerdeMembro
                | Self::TrocaIdDestino
        )
    }
}
#[path = "bloco_disponibilizar_https/fixture.rs"]
mod fixture;
#[path = "bloco_disponibilizar_https/foto.rs"]
mod foto_sql;
use fixture::banco;
use foto_sql::{conferir_foto, foto, total};
fn encaminhar(
    db: &Connection,
    instalacao: &iesei::instalacao::Instalacao,
    pedido: Vec<u8>,
) -> Vec<u8> {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut cliente = TcpStream::connect(escuta.local_addr().unwrap()).unwrap();
    let (mut servidor, _) = escuta.accept().unwrap();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    servidor
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    thread::scope(|escopo| {
        let coleta = escopo.spawn(move || {
            cliente.write_all(&pedido).unwrap();
            cliente.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            cliente.read_to_end(&mut resposta).unwrap();
            resposta
        });
        anti_ies::atender_http(&mut servidor, Some((db, instalacao, "destino"))).unwrap();
        drop(servidor);
        coleta.join().unwrap()
    })
}
fn trocar_uma_vez(texto: &mut String, anterior: &str, novo: &str) {
    assert_eq!(texto.matches(anterior).count(), 1, "âncora de transporte");
    *texto = texto.replacen(anterior, novo, 1);
}

fn link(id: &str) -> String {
    format!(
        "<a href='controlador.php?acao={ACAO}&amp;id_bloco={id}&amp;infra_hash={HASH}'>Disponibilizar</a>"
    )
}
fn adulterar(html: &mut String, caso: Caso, pos: bool) {
    if !pos
        && matches!(
            caso,
            Caso::ListaAdulteradaPrevia | Caso::ListaAdulteradaConfirmar
        )
    {
        assert_eq!(html.matches(&link("2195")).count(), 1, "ação oferecida");
        trocar_uma_vez(
            html,
            ">2195</a></td><td>Gerado</td>",
            ">2195</a></td><td>Disponibilizado</td>",
        );
    }
    if pos
        && matches!(
            caso,
            Caso::AcaoResidual | Caso::AcaoForjada | Caso::AcaoDuplicada
        )
    {
        assert_eq!(
            html.matches(&link("2195")).count(),
            0,
            "ação realmente sumiu"
        );
        let a = format!(
            "<a href='controlador.php?acao=bloco_assinatura_alterar&amp;id_bloco=2195&amp;infra_hash={HASH}'>Alterar</a>"
        );
        let injetada = match caso {
            Caso::AcaoForjada => link("9999"),
            Caso::AcaoDuplicada => link("2195").repeat(2),
            _ => link("2195"),
        };
        trocar_uma_vez(html, &a, &format!("{a}{injetada}"));
    }
}
fn responder(
    db: &Connection,
    i: &iesei::instalacao::Instalacao,
    caso: Caso,
    evento: &str,
    pos: bool,
    pedido: Vec<u8>,
) -> Option<Vec<u8>> {
    if evento == POST {
        if caso == Caso::SemEfeito {
            return Some(format!("HTTP/1.1 302 Found\r\nLocation: controlador.php?acao=bloco_assinatura_listar&acao_origem={ACAO}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes());
        }
        if caso == Caso::TrocaUnidade {
            assert_eq!(db.execute("UPDATE controle_resumido SET unidade='OUTRA' WHERE origem=?1 AND cenario='destino' AND unidade='ORIGEM'",[ORIGEM]).unwrap(),1);
        }
    }
    let resp = encaminhar(db, i, pedido);
    if evento == POST && caso.efetiva() {
        assert!(resp.starts_with(b"HTTP/1.1 302 "));
        if caso == Caso::PerdeResposta {
            return None;
        }
        if caso == Caso::LocationInvalidoPosCommit {
            let (cab, corpo) = std::str::from_utf8(&resp)
                .unwrap()
                .split_once("\r\n\r\n")
                .unwrap();
            let mut cab = cab.to_owned();
            let original = format!(
                "Location: controlador.php?acao=bloco_assinatura_listar&acao_origem={ACAO}"
            );
            trocar_uma_vez(
                &mut cab,
                &original,
                "Location: controlador.php?acao=procedimento_controlar",
            );
            return Some(format!("{cab}\r\n\r\n{corpo}").into_bytes());
        }
        if caso == Caso::PerdeMembro {
            assert_eq!(db.execute("DELETE FROM sim_bloco_item WHERE origem=?1 AND cenario='destino' AND tipo='assinatura' AND numero='2195' AND documento='100002'",[ORIGEM]).unwrap(),1);
            assert_eq!(db.execute("UPDATE sim_bloco_detalhe SET total=1,fim=1 WHERE origem=?1 AND cenario='destino' AND tipo='assinatura' AND numero='2195' AND total=2",[ORIGEM]).unwrap(),1);
        }
        if caso == Caso::TrocaIdDestino {
            assert_eq!(db.execute("UPDATE sim_bloco_destino_sintetico SET id='7' WHERE origem=?1 AND cenario='destino' AND tipo='assinatura' AND numero='2195' AND posicao=1 AND id='007'",[ORIGEM]).unwrap(),1);
        }
        if caso == Caso::PerdeWhitespace {
            assert_eq!(db.execute("UPDATE sim_bloco_item SET anotacoes='Revisão inicial' WHERE origem=?1 AND cenario='destino' AND tipo='assinatura' AND numero='2195' AND documento='100001'",[ORIGEM]).unwrap(),1);
        }
    }
    if evento != LISTA {
        return Some(resp);
    }
    let (cab, html) = std::str::from_utf8(&resp)
        .unwrap()
        .split_once("\r\n\r\n")
        .unwrap();
    assert!(cab.starts_with("HTTP/1.1 200 "));
    let mut cab = cab.to_owned();
    let mut html = html.to_owned();
    adulterar(&mut html, caso, pos);
    let len = cab
        .lines()
        .find(|l| l.starts_with("Content-Length: "))
        .unwrap()
        .to_owned();
    trocar_uma_vez(&mut cab, &len, &format!("Content-Length: {}", html.len()));
    Some(format!("{cab}\r\n\r\n{html}").into_bytes())
}
fn servir(escuta: &TcpListener, parar: &AtomicBool, tls: &TlsAcceptor, caso: Caso) -> Vec<String> {
    let (db, i) = banco(caso);
    let antes = foto(&db);
    let inicio = total(&db);
    let mut eventos = Vec::new();
    let mut pos = false;
    loop {
        let mut tcp = match escuta.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            Err(e) => panic!("accept: {e}"),
        };
        tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let (connect, _, _) = bancada::pedido(&mut tcp);
        assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
        tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .unwrap();
        let mut canal = tls.accept(tcp).unwrap();
        let (bytes, metodo, _) = bancada::pedido(&mut canal);
        let (cab, corpo) = std::str::from_utf8(&bytes)
            .unwrap()
            .split_once("\r\n\r\n")
            .unwrap();
        let alvo = cab
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        let (path, query) = alvo.split_once('?').unwrap_or((alvo, ""));
        let pares = query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .collect::<Vec<_>>();
        let acoes = pares
            .iter()
            .filter(|(k, _)| matches!(*k, "acao" | "acao_ajax"))
            .collect::<Vec<_>>();
        let evento = match acoes.as_slice() {
            [p] => format!("{metodo} {path} {}={}", p.0, p.1),
            _ => format!("{metodo} acao_invalida"),
        };
        eventos.push(evento.clone());
        if evento == POST {
            assert!(!pos, "POST repetido");
            pos = true;
            assert_eq!(pares.len(), 4);
            for (k, v) in [
                ("acao", ACAO),
                ("acao_origem", ACAO),
                ("id_bloco", "2195"),
                ("infra_hash", HASH),
            ] {
                assert_eq!(
                    pares
                        .iter()
                        .filter(|(x, _)| *x == k)
                        .map(|(_, y)| *y)
                        .collect::<Vec<_>>(),
                    vec![v]
                );
            }
            assert_eq!(
                corpo,
                "hdnIdBloco=2195&sbmDisponibilizarBloco=Disponibilizar"
            );
        }
        if let Some(resp) = responder(&db, &i, caso, &evento, pos, bytes.clone()) {
            canal.write_all(&resp).unwrap();
            canal.flush().unwrap();
        }
    }
    conferir_foto(antes, foto(&db), total(&db) - inicio, caso);
    eventos
}
fn conferir(caso: Caso, eventos: &[String], saida: &std::process::Output) {
    let previa = [
        "GET /sei/controlador.php acao=procedimento_controlar",
        LISTA,
        "GET /sei/controlador.php acao=bloco_assinatura_alterar",
        "GET /sei/controlador.php acao=rel_bloco_protocolo_listar",
        "GET /sei/controlador.php acao=bloco_assinatura_disponibilizar_sintetico",
    ];
    let mut esperado = previa.to_vec();
    match caso {
        Caso::OrigemNaoSintetica
        | Caso::OrigemTreinamentoPrevia
        | Caso::OrigemTreinamentoConfirmar => esperado.clear(),
        Caso::ListaAdulteradaPrevia | Caso::ListaAdulteradaConfirmar | Caso::AmbiguidadeLexical => {
            esperado.truncate(2)
        }
        Caso::Previa => {}
        Caso::PerdeResposta | Caso::TrocaUnidade => esperado.push(POST),
        _ => {
            esperado.push(POST);
            esperado.extend_from_slice(&previa[..4]);
        }
    }
    assert!(
        eventos.iter().map(String::as_str).eq(esperado),
        "{caso:?}: {eventos:?}"
    );
    if matches!(caso, Caso::Previa | Caso::Confirmar) {
        assert!(
            saida.status.success(),
            "{caso:?}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let v: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(
            v,
            json!({"bloco":"2195","unidade":"ORIGEM","antes":"Gerado","pretendido":"Disponibilizado","disponibilizado":caso==Caso::Confirmar})
        );
    } else {
        assert_eq!(saida.status.code(), Some(1), "{caso:?}");
        assert_eq!(saida.stdout, b"");
        assert!(!saida.stderr.is_empty());
        let stderr = String::from_utf8_lossy(&saida.stderr);
        let houve_post = eventos.iter().any(|evento| evento == POST);
        assert_eq!(
            stderr.contains("a escrita pode ter ocorrido"),
            houve_post,
            "{caso:?}: {stderr}"
        );
        assert_eq!(
            stderr.contains("Consulte o bloco antes de repetir"),
            houve_post,
            "{caso:?}: {stderr}"
        );
        if matches!(
            caso,
            Caso::OrigemNaoSintetica
                | Caso::OrigemTreinamentoPrevia
                | Caso::OrigemTreinamentoConfirmar
        ) {
            assert!(stderr.contains("OrigemNaoSintetica"), "{caso:?}: {stderr}");
        }
        if caso == Caso::TrocaUnidade {
            assert!(stderr.contains("HTTP 503"), "{caso:?}: {stderr}");
        }
        if matches!(
            caso,
            Caso::ListaAdulteradaPrevia | Caso::ListaAdulteradaConfirmar
        ) {
            assert!(String::from_utf8_lossy(&saida.stderr).contains("BlocoNaoElegivel"));
        }
    }
}
fn executar_caso(caso: Caso) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    // Mesmo host fictício, base distinta: não autoriza escrita sintética.
    // O proxy local continua instalado para interceptar qualquer tentativa.
    let base = match caso {
        Caso::OrigemNaoSintetica => "https://sei.test/treinamento/sei",
        // Origem da allowlist comum, mas não da bancada exclusiva. O proxy
        // local é uma armadilha: qualquer CONNECT torna o teste vermelho.
        Caso::OrigemTreinamentoPrevia | Caso::OrigemTreinamentoConfirmar => {
            "https://sei.treinamento.unb.br/sei"
        }
        _ => ORIGEM,
    };
    let origem = pasta.privado("origem", base);
    let controle = pasta.privado(
        "url",
        &format!("{base}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        servir(
            &escuta,
            &sinal,
            &TlsAcceptor::new(identidade_tls).unwrap(),
            caso,
        )
    });

    let alvo = if caso == Caso::AmbiguidadeLexical {
        "7"
    } else {
        "2195"
    };
    let mut args = vec![
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "disponibilizar",
        alvo,
    ];
    if caso.confirmar() {
        args.push("--confirmar");
    }
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .output();
    parar.store(true, Ordering::SeqCst);
    let eventos = servidor.join().unwrap();
    conferir(caso, &eventos, &saida.unwrap());
}
#[test]
fn caso_previa() {
    executar_caso(Caso::Previa);
}
#[test]
fn caso_confirmar() {
    executar_caso(Caso::Confirmar);
}
#[test]
fn caso_lista_adulterada_previa() {
    executar_caso(Caso::ListaAdulteradaPrevia);
}
#[test]
fn caso_lista_adulterada_confirmar() {
    executar_caso(Caso::ListaAdulteradaConfirmar);
}
#[test]
fn caso_sem_efeito() {
    executar_caso(Caso::SemEfeito);
}
#[test]
fn caso_acao_residual() {
    executar_caso(Caso::AcaoResidual);
}
#[test]
fn caso_acao_forjada() {
    executar_caso(Caso::AcaoForjada);
}
#[test]
fn caso_acao_duplicada() {
    executar_caso(Caso::AcaoDuplicada);
}
#[test]
fn caso_origem_nao_sintetica() {
    executar_caso(Caso::OrigemNaoSintetica);
}
#[test]
fn caso_origem_treinamento_previa() {
    executar_caso(Caso::OrigemTreinamentoPrevia);
}
#[test]
fn caso_origem_treinamento_confirmar() {
    executar_caso(Caso::OrigemTreinamentoConfirmar);
}
#[test]
fn caso_perde_resposta() {
    executar_caso(Caso::PerdeResposta);
}
#[test]
fn caso_troca_unidade() {
    executar_caso(Caso::TrocaUnidade);
}
#[test]
fn caso_perde_whitespace() {
    executar_caso(Caso::PerdeWhitespace);
}
#[test]
fn caso_location_invalido_pos_commit() {
    executar_caso(Caso::LocationInvalidoPosCommit);
}
#[test]
fn caso_perde_membro() {
    executar_caso(Caso::PerdeMembro);
}
#[test]
fn caso_ambiguidade_lexical() {
    executar_caso(Caso::AmbiguidadeLexical);
}
#[test]
fn caso_troca_id_destino() {
    executar_caso(Caso::TrocaIdDestino);
}
