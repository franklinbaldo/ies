//! #876: candidato E2E sintético, CLI real e HTTPS loopback.
//! Não é replay PEN3/UnB. Candidato usa o anti-IES real via HTTP loopback.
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
type Linha = (i64, String, String, String);

fn snapshot(db: &Connection) -> Vec<Linha> {
    db.prepare(
        "SELECT posicao,numero,id,nome FROM sim_bloco_destino_sintetico ORDER BY numero,posicao",
    )
    .unwrap()
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
    .unwrap()
    .collect::<Result<Vec<_>, _>>()
    .unwrap()
}

fn semear_detalhes(db: &mut Connection, instalacao: &iesei::instalacao::Instalacao) {
    use iesei::{bloco_detalhe, blocos};
    for (numero, itens) in [
        (
            "2195",
            vec![
                ("100001", "0000.01/2026-01", "Revisão  inicial", "Despacho"),
                ("100002", "0000.02/2026-02", "", "Ofício"),
            ],
        ),
        (
            "9999",
            vec![("100003", "0000.03/2026-03", "Isolado", "Ofício")],
        ),
    ] {
        bloco_detalhe::guardar(
            db,
            instalacao,
            "destino",
            &bloco_detalhe::Detalhe {
                numero: numero.into(),
                tipo: blocos::Tipo::Assinatura,
                total: itens.len(),
                faixa: Some((1, itens.len())),
                itens: itens
                    .into_iter()
                    .map(|(doc, proc, anot, tipo)| bloco_detalhe::Item {
                        documento: Some(doc.into()),
                        processo: proc.into(),
                        anotacoes: anot.into(),
                        tipo: Some(tipo.into()),
                    })
                    .collect(),
            },
        )
        .unwrap();
    }
}

// A migração deve entrar em banco_cassettes::ESQUEMA no ordinal coordenado.
fn banco(caso: Caso) -> (Connection, iesei::instalacao::Instalacao) {
    use iesei::observacao::{TabelaObservada, UnidadeExibida};
    use iesei::{banco_cassettes, blocos, grupos_envio};
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let instalacao = iesei::instalacao::Instalacao::interpretar(ORIGEM).unwrap();
    let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
    banco_cassettes::guardar(
        &mut db,
        "destino",
        &banco_cassettes::ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("ORIGEM").unwrap(),
            recebidos: vazia.clone(),
            gerados: vazia,
        },
    )
    .unwrap();
    blocos::guardar(
        &mut db,
        &instalacao,
        "destino",
        &blocos::Pagina {
            tipo: blocos::Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            linhas: vec![
                blocos::Linha {
                    numero: "2195".into(),
                    estado: "Gerado".into(),
                    descricao: "\n  Descrição  com\nespaços  ".into(),
                },
                blocos::Linha {
                    numero: "9999".into(),
                    estado: "Gerado".into(),
                    descricao: "Isolado".into(),
                },
            ],
        },
    )
    .unwrap();
    semear_detalhes(&mut db, &instalacao);
    for (numero, grupo) in [("2195", "42"), ("9999", "99")] {
        db.execute(
            "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,'destino','assinatura',?2,?3)",
            rusqlite::params![ORIGEM, numero, grupo],
        )
        .unwrap();
    }
    for (numero, pos, id, nome) in [
        ("2195", 1, "007", "  Anterior &\u{a0}B  "),
        ("2195", 2, "9", "Outra"),
        ("9999", 1, "7", "Isolada"),
    ] {
        db.execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,'destino','assinatura',?2,?3,?4,?5)",
            rusqlite::params![ORIGEM, numero, pos, id, nome],
        )
        .unwrap();
    }
    let candidatos = match caso {
        Caso::Noop | Caso::ConfirmarNoop => vec![("007", "DESTINO - Nome novo")],
        Caso::DelimitadorDestino => vec![("7", "DESTINO - Área ¥ B")],
        Caso::DelimitadorPar => vec![("7", "DESTINO - Área ± B")],
        Caso::Ausente => vec![("7", "DESTINOS - Outro")],
        Caso::Ambiguo => vec![("7", "DESTINO - Um"), ("8", "DESTINO - Dois")],
        _ => vec![("7", "DESTINO - Área & B")],
    };
    let membros: Vec<_> = candidatos
        .into_iter()
        .map(|(id, nome)| grupos_envio::Membro {
            id: id.into(),
            nome: nome.into(),
        })
        .collect();
    grupos_envio::semear(
        &db,
        grupos_envio::Escopo {
            instalacao: &instalacao,
            cenario: "destino",
            unidade: "ORIGEM",
        },
        &membros,
    )
    .unwrap();
    (db, instalacao)
}

#[derive(Clone, Copy, Debug)]
enum Caso {
    Novo,
    Noop,
    SemLink,
    OutroBloco,
    SemDeclaracao,
    Ausente,
    Ambiguo,
    OrigemErrada,
    SemPara,
    Confirmar,
    ConfirmarNoop,
    ActionOutroBloco,
    SemEfeito,
    PerdeMembro,
    DetalheParcial,
    PerdeWhitespace,
    DelimitadorDestino,
    DelimitadorPar,
    OrigemNaoSintetica,
}

#[path = "bloco_destino_https/confirmacao.rs"]
mod confirmacao;
use confirmacao::{conferir_saida, conferir_trilha_e_estado, confirmar, foto_auxiliar};

// SQLite permanece na thread do servidor; só os bytes locais cruzam o socket.
fn encaminhar(
    db: &Connection,
    instalacao: &iesei::instalacao::Instalacao,
    pedido: Vec<u8>,
) -> Vec<u8> {
    encaminhar_cenario(db, instalacao, "destino", pedido)
}

fn encaminhar_cenario(
    db: &Connection,
    instalacao: &iesei::instalacao::Instalacao,
    cenario: &str,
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
        anti_ies::atender_http(&mut servidor, Some((db, instalacao, cenario))).unwrap();
        drop(servidor);
        coleta.join().unwrap()
    })
}
fn trocar_uma_vez(texto: &mut String, anterior: &str, novo: &str) {
    assert_eq!(texto.matches(anterior).count(), 1, "âncora de transporte");
    *texto = texto.replacen(anterior, novo, 1);
}
fn corpo_post_nominal(corpo: &str) {
    let esperados = [
        ("hdnIdBloco", "2195"),
        ("txtUnidade", ""),
        ("hdnIdUnidade", ""),
        ("txtDescricao", "\r\n  Descrição  com\r\nespaços  "),
        ("selGrupoBloco", "42"),
        (
            "hdnUnidades",
            "007±  Anterior &\u{a0}B  ¥9±Outra¥7±DESTINO - Área & B",
        ),
        ("sbmAlterarBloco", "Salvar"),
    ];
    let nomes = corpo
        .split('&')
        .map(|campo| campo.split_once('=').map(|(k, _)| k));
    assert!(nomes.eq(esperados.iter().map(|(k, _)| Some(*k))));
    assert!(
        form_urlencoded::parse(corpo.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .eq(esperados
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned())))
    );
}
fn resposta_observada(
    db: &Connection,
    instalacao: &iesei::instalacao::Instalacao,
    caso: Caso,
    evento: &str,
    corpo: &str,
    pedido: Vec<u8>,
) -> Vec<u8> {
    const ALTERAR: &str = "POST /sei/controlador.php acao=bloco_assinatura_alterar";
    if evento == ALTERAR {
        corpo_post_nominal(corpo);
        if matches!(caso, Caso::SemEfeito) {
            return format!("HTTP/1.1 302 Found\r\nLocation: controlador.php?acao=bloco_assinatura_listar&acao_origem=bloco_assinatura_alterar&infra_hash={HASH}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").into_bytes();
        }
    }
    let resposta = encaminhar(db, instalacao, pedido);
    if evento == ALTERAR && resposta.starts_with(b"HTTP/1.1 302 ") {
        if matches!(caso, Caso::PerdeMembro) {
            // A contagem também muda, para que a releitura compare membros reais.
            let tx =
                rusqlite::Transaction::new_unchecked(db, rusqlite::TransactionBehavior::Immediate)
                    .unwrap();
            assert_eq!(
                tx.execute(
                    "DELETE FROM sim_bloco_item WHERE numero='2195' AND documento='100002'",
                    []
                )
                .unwrap(),
                1
            );
            assert_eq!(
                tx.execute(
                    "UPDATE sim_bloco_detalhe SET total=1,fim=1 WHERE numero='2195'",
                    []
                )
                .unwrap(),
                1
            );
            tx.commit().unwrap();
        } else if matches!(caso, Caso::PerdeWhitespace) {
            assert_eq!(db.execute("UPDATE sim_bloco_item SET anotacoes='Revisão inicial' WHERE numero='2195' AND documento='100001'", []).unwrap(), 1);
        }
    }
    let texto = std::str::from_utf8(&resposta).unwrap();
    let (cab, html) = texto.split_once("\r\n\r\n").unwrap();
    let mut html = html.to_owned();
    let mut cab = cab.to_owned();
    if !cab.starts_with("HTTP/1.1 200 ") {
        return resposta;
    }
    match (caso, evento) {
        (Caso::SemLink, "GET /sei/controlador.php acao=bloco_assinatura_listar") => trocar_uma_vez(
            &mut html,
            &format!(
                "<a href='controlador.php?acao=bloco_assinatura_alterar&amp;id_bloco=2195&amp;infra_hash={HASH}'>Alterar</a>"
            ),
            "",
        ),
        (Caso::OutroBloco, "GET /sei/controlador.php acao=bloco_assinatura_alterar") => {
            trocar_uma_vez(
                &mut html,
                "name='hdnIdBloco' value='2195'",
                "name='hdnIdBloco' value='9999'",
            );
        }
        (Caso::ActionOutroBloco, "GET /sei/controlador.php acao=bloco_assinatura_alterar") => {
            trocar_uma_vez(
                &mut html,
                "id_bloco=2195&amp;infra_hash=",
                "id_bloco=9999&amp;infra_hash=",
            );
        }
        (Caso::SemDeclaracao, "GET /sei/controlador.php acao=bloco_assinatura_alterar") => {
            let inicio = html.find("<script>").unwrap();
            let fim = html.find("</script>").unwrap() + "</script>".len();
            html.replace_range(inicio..fim, "");
        }
        (Caso::DetalheParcial, "GET /sei/controlador.php acao=rel_bloco_protocolo_listar") => {
            trocar_uma_vez(&mut html, "2 registros - 1 a 2", "3 registros - 1 a 2");
        }
        _ => {}
    }
    let dados = if matches!(caso, Caso::Novo)
        && evento == "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras"
    {
        trocar_uma_vez(&mut cab, "charset=utf-8", "charset=iso-8859-1");
        html.chars()
            .map(|c| u8::try_from(u32::from(c)).unwrap())
            .collect::<Vec<_>>()
    } else {
        html.into_bytes()
    };
    let comprimento = cab
        .lines()
        .find(|l| l.starts_with("Content-Length: "))
        .unwrap()
        .to_owned();
    trocar_uma_vez(
        &mut cab,
        &comprimento,
        &format!("Content-Length: {}", dados.len()),
    );
    let mut resultado = format!("{cab}\r\n\r\n").into_bytes();
    resultado.extend(dados);
    resultado
}

fn servir(
    escuta: &TcpListener,
    parar: &AtomicBool,
    tls: &TlsAcceptor,
    caso: Caso,
) -> (Vec<String>, Vec<Linha>, Vec<Linha>, bool) {
    let (db, instalacao) = banco(caso);
    let antes = snapshot(&db);
    let aux_antes = foto_auxiliar(&db);
    let mudancas_antes: i64 = db
        .query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap();
    let mut eventos = Vec::new();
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
        let (cabecalho, corpo) = std::str::from_utf8(&bytes)
            .unwrap()
            .split_once("\r\n\r\n")
            .unwrap();
        let alvo = cabecalho
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        let (path, query) = alvo.split_once('?').unwrap_or((alvo, ""));
        let acoes: Vec<_> = query
            .split('&')
            .filter_map(|p| {
                let (k, v) = p.split_once('=')?;
                matches!(k, "acao" | "acao_ajax").then_some((k, v))
            })
            .collect();
        // Registra método e namespace ANTES de despachar; não grava URL/hash.
        let evento = match acoes.as_slice() {
            [(k, v)] => format!("{metodo} {path} {k}={v}"),
            _ => format!("{metodo} acao_invalida"),
        };
        if evento == "POST /sei/controlador.php acao=bloco_assinatura_alterar" {
            // Inclusive quando a resposta é injetada antes do anti-IES:
            // a action deve conter exatamente um id_bloco, lexicalmente igual.
            let ids: Vec<_> = query
                .split('&')
                .filter_map(|p| p.split_once('='))
                .filter(|(k, _)| *k == "id_bloco")
                .map(|(_, v)| v)
                .collect();
            assert_eq!(ids, vec!["2195"], "action do POST");
        }
        eventos.push(evento.clone());
        let resposta = resposta_observada(&db, &instalacao, caso, &evento, corpo, bytes.clone());
        canal.write_all(&resposta).unwrap();
        canal.flush().unwrap();
    }
    if matches!(caso, Caso::PerdeMembro) {
        let mut esperada = aux_antes;
        esperada.retain(|r| !(r.0 == "2195" && r.1 == "100002"));
        assert_eq!(esperada, foto_auxiliar(&db));
    } else if matches!(caso, Caso::PerdeWhitespace) {
        let mut esperada = aux_antes;
        let membro = esperada
            .iter_mut()
            .find(|r| r.0 == "2195" && r.1 == "100001")
            .unwrap();
        assert_eq!(membro.3, "Revisão  inicial");
        membro.3 = "Revisão inicial".into();
        assert_eq!(esperada, foto_auxiliar(&db));
    } else {
        assert_eq!(aux_antes, foto_auxiliar(&db));
    }
    let mudancas_depois: i64 = db
        .query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap();
    (
        eventos,
        antes,
        snapshot(&db),
        mudancas_antes == mudancas_depois,
    )
}

#[test]
fn previa_destino_binario_trilha_e_estado_independentes() {
    for caso in [
        Caso::Novo,
        Caso::Noop,
        Caso::SemLink,
        Caso::OutroBloco,
        Caso::SemDeclaracao,
        Caso::Ausente,
        Caso::Ambiguo,
        Caso::OrigemErrada,
        Caso::SemPara,
    ] {
        executar_caso(caso);
    }
}

#[test]
fn confirmar_destino_acrescenta_um_id_e_preserva_cadastro() {
    executar_caso(Caso::Confirmar);
}
#[test]
fn confirmar_destino_ja_associado_nao_muta() {
    executar_caso(Caso::ConfirmarNoop);
}
#[test]
fn confirmar_destino_action_de_outro_bloco_nao_muta() {
    executar_caso(Caso::ActionOutroBloco);
}
#[test]
fn confirmar_destino_302_sem_efeito_falha_sem_retry() {
    executar_caso(Caso::SemEfeito);
}
#[test]
fn confirmar_destino_perda_de_membro_falha_sem_retry() {
    executar_caso(Caso::PerdeMembro);
}
#[test]
fn confirmar_destino_detalhe_parcial_nao_muta() {
    executar_caso(Caso::DetalheParcial);
}

#[test]
fn confirmar_destino_whitespace_de_membro_falha_sem_retry() {
    executar_caso(Caso::PerdeWhitespace);
}
#[test]
fn confirmar_destino_delimitador_ambiguo_nao_muta() {
    executar_caso(Caso::DelimitadorDestino);
}
#[test]
fn confirmar_destino_delimitador_de_par_nao_muta() {
    executar_caso(Caso::DelimitadorPar);
}
#[test]
fn confirmar_destino_origem_nao_sintetica_nao_consulta() {
    executar_caso(Caso::OrigemNaoSintetica);
}

include!("bloco_destino_https/executar_caso.rs");

#[path = "bloco_destino_https/composicao.rs"]
mod composicao;

#[path = "bloco_destino_https/composicao_integral.rs"]
mod composicao_integral;

fn recusar_destino_disponibilizado(
    executar: &impl Fn(&[&str]) -> std::process::Output,
    numero: &str,
) {
    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
            "--unidade",
            "ORIGEM",
            "bloco",
            "alterar",
            numero,
            "--para",
            "SEGUNDA",
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let saida = executar(&args);
        assert_eq!(saida.status.code(), Some(1));
        assert!(saida.stdout.is_empty());
        assert!(String::from_utf8_lossy(&saida.stderr).contains("EstadoNaoGerado"));
    }
}
