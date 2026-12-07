use super::*;
use iesei::banco_cassettes::{self, ControleResumido};
use iesei::bloco_detalhe::{Detalhe, Item};
use iesei::blocos::{self, Linha, Pagina};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use rusqlite::params;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::num::NonZeroU32;
use std::thread;
use std::time::Duration;

const CENARIO: &str = "anotar";
const NUP: &str = "00001.000001/2026-01";
const ANTES: &str = "Original";

fn banco() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    for cenario in [CENARIO, "outro"] {
        banco_cassettes::guardar(
            &mut banco,
            cenario,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova("GERA").unwrap(),
                recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        blocos::guardar(
            &mut banco,
            &instalacao,
            cenario,
            &Pagina {
                tipo: Tipo::Assinatura,
                total: 2,
                faixa: Some((1, 2)),
                linhas: ["007", "7"]
                    .map(|numero| Linha {
                        numero: numero.into(),
                        estado: "Gerado".into(),
                        descricao: String::new(),
                    })
                    .to_vec(),
            },
        )
        .unwrap();
        for (bloco, docs) in [("007", ["009", "9"]), ("7", ["009", "10"])] {
            bloco_detalhe::guardar(
                &mut banco,
                &instalacao,
                cenario,
                &Detalhe {
                    numero: bloco.into(),
                    tipo: Tipo::Assinatura,
                    total: 2,
                    faixa: Some((1, 2)),
                    itens: docs
                        .map(|numero| Item {
                            processo: NUP.into(),
                            documento: Some(numero.into()),
                            tipo: Some("Ofício".into()),
                            anotacoes: ANTES.into(),
                        })
                        .to_vec(),
                },
            )
            .unwrap();
            banco.execute(
                "INSERT INTO sim_bloco_cadastro_sintetico VALUES (?1,?2,'assinatura',?3,'teste')",
                params![ORIGEM, cenario, bloco],
            ).unwrap();
            banco.execute(
                "INSERT INTO sim_bloco_geradora_sintetica VALUES (?1,?2,'assinatura',?3,'GERA')",
                params![ORIGEM, cenario, bloco],
            ).unwrap();
        }
        for (id, numero) in [("0900", "009"), ("900", "9"), ("910", "10")] {
            documento_versoes::guardar(
                &mut banco,
                cenario,
                &DocumentoSimulado {
                    instalacao: instalacao.clone(),
                    id_documento: id.into(),
                    id_procedimento: "123".into(),
                    numero_processo: NUP.into(),
                    numero: numero.into(),
                    tipo: "Ofício".into(),
                    revisoes: vec![Revisao {
                        versao: NonZeroU32::MIN,
                        usuario: "teste".into(),
                        unidade: "GERA".into(),
                        modificacao: "01/12/2026".into(),
                        html_corpo: "<p>Documento sintético.</p>".into(),
                    }],
                },
            )
            .unwrap();
        }
    }
    (banco, instalacao)
}

fn requisitar(
    banco: &Connection,
    instalacao: &Instalacao,
    metodo: &str,
    alvo: &str,
    corpo: &str,
) -> (u16, String) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = listener.local_addr().unwrap();
    let req = format!(
        "{metodo} /sei/{alvo} HTTP/1.1\r\nHost: sei.test\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    );
    let mut tcp = TcpStream::connect_timeout(&endereco, Duration::from_secs(5)).unwrap();
    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
    let (mut servidor, _) = listener.accept().unwrap();
    servidor
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    servidor
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let resposta = thread::scope(|scope| {
        let cliente = scope.spawn(move || {
            tcp.write_all(req.as_bytes()).unwrap();
            let mut resposta = String::new();
            tcp.read_to_string(&mut resposta).unwrap();
            resposta
        });
        crate::atender_http(&mut servidor, Some((banco, instalacao, CENARIO))).unwrap();
        drop(servidor);
        cliente.join().unwrap()
    });
    let (cabecalho, corpo) = resposta.split_once("\r\n\r\n").unwrap();
    let status = cabecalho
        .split_ascii_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    (status, corpo.to_owned())
}

fn corpo(bloco: &str, documento: &str, texto_codificado: &str) -> String {
    format!(
        "hdnInfraTipoPagina=2&txtAnotacao={texto_codificado}&hdnIdProtocolo={documento}&hdnIdBloco={bloco}&sbmAlterarRelBlocoProtocolo=Salvar"
    )
}

#[test]
fn http_anota_e_limpa_so_o_documento_da_geradora_no_bloco_alvo() {
    let (banco, instalacao) = banco();
    let chamar =
        |metodo, alvo: &str, dados: &str| requisitar(&banco, &instalacao, metodo, alvo, dados);
    let ler = |cenario, bloco| {
        bloco_detalhe::ler(&banco, &instalacao, cenario, Tipo::Assinatura, bloco)
            .unwrap()
            .unwrap()
    };
    let lista = format!("controlador.php?acao={LISTA}&id_bloco=007&infra_hash={INFRA_HASH}");
    let modal = url_formulario("007", "0900");
    let post = format!(
        "controlador.php?acao={ACAO}&acao_origem={ACAO}&{}",
        contexto("007")
    );
    let antes = ler(CENARIO, "007");
    let bloco_vizinho = ler(CENARIO, "7");
    let outro_cenario = ler("outro", "007");
    let mudancas = banco.total_changes();

    let (status, documentos) = chamar("GET", &lista, "");
    assert_eq!(status, 200);
    assert!(documentos.contains(&escapar(&modal)));
    assert!(documentos.contains("name='ID-0900-007'"));
    let (status, formulario) = chamar("GET", &modal, "");
    assert_eq!(status, 200);
    assert!(formulario.contains(&escapar(&post)));
    assert!(formulario.contains("name='hdnIdProtocolo' value='0900'"));
    assert!(formulario.contains("name='hdnIdBloco' value='007'"));
    assert!(formulario.contains("Original</textarea>"));

    let unidade_invalida = post.replace(
        "infra_unidade_atual=110000001",
        "infra_unidade_atual=110000002",
    );
    for (alvo, dados, status) in [
        (post.as_str(), corpo("7", "0900", "indevido"), 400),
        (post.as_str(), corpo("007", "910", "indevido"), 503),
        (post.as_str(), corpo("007", "009", "indevido"), 503),
        (post.as_str(), corpo("007", "0900", "%FF"), 400),
        (
            post.as_str(),
            corpo("007", "0900", "&txtAnotacao=outro"),
            400,
        ),
        (
            unidade_invalida.as_str(),
            corpo("007", "0900", "indevido"),
            400,
        ),
    ] {
        assert_eq!(chamar("POST", alvo, &dados).0, status);
    }
    assert_eq!(banco.total_changes(), mudancas);
    assert_eq!(ler(CENARIO, "007"), antes);

    banco
        .execute(
            "UPDATE controle_resumido SET unidade='OUTRA' WHERE origem=?1 AND cenario=?2",
            [ORIGEM, CENARIO],
        )
        .unwrap();
    assert!(
        !chamar("GET", &lista, "")
            .1
            .contains("acao=rel_bloco_protocolo_alterar")
    );
    assert_eq!(chamar("GET", &modal, "").0, 403);
    assert_eq!(
        chamar("POST", &post, &corpo("007", "0900", "indevido")).0,
        403
    );
    assert_eq!(ler(CENARIO, "007"), antes);
    banco
        .execute(
            "UPDATE controle_resumido SET unidade='GERA' WHERE origem=?1 AND cenario=?2",
            [ORIGEM, CENARIO],
        )
        .unwrap();

    let dados = corpo(
        "007",
        "0900",
        "++revis%C3%A3o+%26+caf%C3%A9+%3C%2Ftextarea%3E++",
    );
    let (status, salvo) = chamar("POST", &post, &dados);
    assert_eq!(status, 200);
    assert!(salvo.contains("  revisão &amp; café &lt;/textarea&gt;  </textarea>"));
    assert!(salvo.contains("#ID-0900-007"));
    let (status, lida) = chamar("GET", &lista, "");
    assert_eq!(status, 200);
    assert!(lida.contains("<td>  revisão &amp; café &lt;/textarea&gt;  </td>"));
    let mut esperada = antes.clone();
    esperada.itens[0].anotacoes = "  revisão & café </textarea>  ".into();
    assert_eq!(ler(CENARIO, "007"), esperada);
    let mudancas = banco.total_changes();
    assert_eq!(chamar("POST", &post, &dados).0, 200);
    assert_eq!(banco.total_changes(), mudancas);

    let texto_longo = "%E6%97%A5".repeat(2000);
    assert_eq!(
        chamar("POST", &post, &corpo("007", "0900", &texto_longo)).0,
        200
    );
    assert_eq!(ler(CENARIO, "007").itens[0].anotacoes, "日".repeat(2000));
    assert_eq!(
        chamar("POST", &post, &corpo("007", "0900", &(texto_longo + "x"))).0,
        400
    );

    assert_eq!(chamar("POST", &post, &corpo("007", "0900", "")).0, 200);
    let (status, lida) = chamar("GET", &lista, "");
    assert_eq!(status, 200);
    assert!(!lida.contains("revisão"));
    esperada.itens[0].anotacoes.clear();
    assert_eq!(ler(CENARIO, "007"), esperada);
    assert_eq!(ler(CENARIO, "7"), bloco_vizinho);
    assert_eq!(ler("outro", "007"), outro_cenario);
}
