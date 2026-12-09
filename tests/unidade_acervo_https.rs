//! E2E sintético da consulta histórica: binário real, HTTPS em loopback.
//! O replay original continua separado; não é paridade externa.
#![cfg(unix)]

use native_tls::TlsAcceptor;
use serde_json::Value;
use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Output};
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
const A: &str = "00001.000001/2024-01";
const B: &str = "00001.000002/2024-02";

fn link(acao: &str) -> String {
    format!(
        "controlador.php?acao={acao}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}",
        "a".repeat(64)
    )
}

fn controle() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>PPI</a>\
         <input id='hdnTipoVisualizacao' value='R'>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         <a href='{}'>Estatísticas</a></body></html>",
        link("gerar_estatisticas_unidade")
    )
}

fn formulario() -> String {
    format!(
        "<a id='lnkInfraUnidade'>PPI</a><form id='frmEstatisticas' method='post' action='{}'>\
         <select name='selOrgao'><option value='null' selected>Todos</option></select>\
         <input name='txtPeriodoDe'><input name='txtPeriodoA'>\
         <input type='submit' name='sbmPesquisar' value='Pesquisar'></form>",
        link("gerar_estatisticas_unidade")
    )
}

fn relatorio(vazio: bool) -> String {
    let total = if vazio {
        "0".to_owned()
    } else {
        format!(
            "<a onclick=\"abrirDetalhe('{}&amp;tabela_estatisticas=4');\">4</a>",
            link("estatisticas_detalhar_unidade")
        )
    };
    format!(
        "<table><caption>Processos com andamento aberto na unidade ao final do período:</caption>\
         <tr class='totalEstatisticas'><td>TOTAL:</td><td>{total}</td></tr></table>"
    )
}

fn pagina(inicio: usize, fim: usize, nups: &[&str]) -> String {
    let mut linhas = String::new();
    for (i, &nup) in nups.iter().enumerate() {
        let (orgao, unidade, tipo, mes, ano) = match (nup, inicio + i) {
            (A, 4) => ("O3", "U3", "T3", "7", "2021"),
            (A, _) => ("O1", "U1", "T1", "11", "2022"),
            (B, _) => (
                "Órgão B",
                "Se&ccedil;&atilde;o B",
                "T&eacute;cnico",
                "3",
                "2023",
            ),
            _ => panic!("NUP inesperado na fixture"),
        };
        linhas.push_str("<tr><td>");
        linhas.push_str(orgao);
        linhas.push_str("</td><td>");
        linhas.push_str(unidade);
        linhas.push_str("</td><td>");
        linhas.push_str(nup);
        linhas.push_str("</td><td>");
        linhas.push_str(tipo);
        linhas.push_str("</td><td>");
        linhas.push_str(mes);
        linhas.push_str("</td><td>");
        linhas.push_str(ano);
        linhas.push_str("</td></tr>");
    }
    format!(
        "<form id='frmEstatisticasLista' method='post' action='{}'>\
         <input type='hidden' name='hdnInfraPaginaAtual' value='0'>\
         <table><caption>Lista de Registros de Detalhamento (4 registros - {inicio} a {fim}):</caption>\
         <tr><th>Órgão</th><th>Unidade</th><th>Processo</th><th>Tipo</th><th>Mês</th><th>Ano</th></tr>\
         {linhas}</table></form>",
        link("estatisticas_detalhar_unidade")
    )
}

#[derive(Clone, Copy)]
enum Caso {
    Completo,
    Repetido,
    Vazio,
}

type Passo = (&'static str, &'static str, &'static str, String);

fn roteiro(caso: Caso) -> Vec<Passo> {
    let mut passos = vec![
        ("GET", "procedimento_controlar", "", controle()),
        ("GET", "gerar_estatisticas_unidade", "", formulario()),
        (
            "POST",
            "gerar_estatisticas_unidade",
            "selOrgao=&txtPeriodoDe=29%2F02%2F2024&txtPeriodoA=29%2F02%2F2024&sbmPesquisar=Pesquisar",
            relatorio(matches!(caso, Caso::Vazio)),
        ),
    ];
    if !matches!(caso, Caso::Vazio) {
        passos.push((
            "GET",
            "estatisticas_detalhar_unidade",
            "",
            pagina(1, 2, &[A, A]),
        ));
        let ultima = match caso {
            Caso::Completo => pagina(3, 4, &[B, A]),
            Caso::Repetido => pagina(1, 2, &[A, A]),
            Caso::Vazio => unreachable!(),
        };
        passos.push((
            "POST",
            "estatisticas_detalhar_unidade",
            "hdnInfraPaginaAtual=1",
            ultima,
        ));
    }
    passos
}

fn servir(
    escuta: &TcpListener,
    parar: &AtomicBool,
    tls: &TlsAcceptor,
    mut responder: impl FnMut(&[u8], &str, &str, usize) -> Vec<u8>,
) -> usize {
    let mut total = 0;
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
        let (bytes, metodo, acao) = bancada::pedido(&mut canal);
        canal
            .write_all(&responder(&bytes, &metodo, &acao, total))
            .unwrap();
        canal.flush().unwrap();
        total += 1;
    }
    total
}

fn executar(caso: Caso, json: bool) -> (Output, usize) {
    executar_com_destino(caso, json, None)
}

fn executar_com_destino(
    caso: Caso,
    json: bool,
    destino: Option<&std::path::Path>,
) -> (Output, usize) {
    let (mut saidas, total) = executar_roteiro(caso, json, destino, 1);
    (saidas.remove(0), total)
}

fn executar_roteiro(
    caso: Caso,
    json: bool,
    destino: Option<&std::path::Path>,
    rodadas: usize,
) -> (Vec<Output>, usize) {
    let mut argumentos = vec!["unidade", "acervo", "--em", "2024-02-29"];
    if json {
        argumentos.insert(0, "--json");
    }
    executar_varios_com_tls(
        &vec![argumentos.as_slice(); rodadas],
        destino,
        move |escuta, parar, tls| {
            let mut passos = roteiro(caso);
            for _ in 1..rodadas {
                passos.extend(roteiro(caso).into_iter().skip(1));
            }
            let mut passos = passos.into_iter();
            let total = servir(escuta, parar, tls, |bytes, metodo, acao, _| {
                let (m, a, corpo, html) = passos.next().expect("requisição além do roteiro");
                assert_eq!((metodo, acao), (m, a));
                let pedido = std::str::from_utf8(bytes).unwrap();
                let (cabecalho, recebido) = pedido.split_once("\r\n\r\n").unwrap();
                assert_eq!(recebido, corpo);
                if metodo == "GET" && acao == "estatisticas_detalhar_unidade" {
                    assert!(
                        cabecalho
                            .lines()
                            .next()
                            .unwrap()
                            .contains("tabela_estatisticas=4")
                    );
                }
                format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
            html.len()
        ).into_bytes()
            });
            assert!(passos.next().is_none(), "roteiro não consumido");
            total
        },
    )
}

fn executar_varios_com_tls(
    comandos: &[&[&str]],
    destino: Option<&std::path::Path>,
    servir_tls: impl FnOnce(&TcpListener, &AtomicBool, &TlsAcceptor) -> usize + Send + 'static,
) -> (Vec<Output>, usize) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        servir_tls(&escuta, &sinal, &TlsAcceptor::new(identidade_tls).unwrap())
    });
    let saidas = comandos
        .iter()
        .map(|argumentos| {
            let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
            comando.args(*argumentos);
            if let Some(caminho) = destino {
                comando.arg("--saida").arg(caminho);
            }
            comando
                .env("IES_URL_CONTROLE_FILE", &controle)
                .env("IES_COOKIE_FILE", &cookie)
                .env("IES_ORIGEM_FILE", &origem)
                .env("SSL_CERT_FILE", &cert)
                .env("IES_INDICE_FILE", pasta.0.join("indice/acervo.sqlite3"))
                .env_remove("IES_SEM_INDICE")
                .env("https_proxy", format!("http://127.0.0.1:{porta}"))
                .env("HOME", &pasta.0)
                .env_remove("HTTPS_PROXY")
                .env_remove("ALL_PROXY")
                .env_remove("all_proxy")
                .env_remove("NO_PROXY")
                .env_remove("no_proxy")
                .env_remove("IES_CONFIG_FILE")
                .env_remove("IES_CREDENCIAIS_FILE")
                .output()
                .unwrap()
        })
        .collect();
    parar.store(true, Ordering::SeqCst);
    let total = servidor.join().unwrap();
    (saidas, total)
}

fn esperado_completo() -> Value {
    let a = serde_json::json!({
        "processo": A, "tipo": "T1", "orgao": "O1", "unidade": "U1",
        "mes": "11", "ano": "2022"
    });
    let b = serde_json::json!({
        "processo": B, "tipo": "Técnico", "orgao": "Órgão B", "unidade": "Seção B",
        "mes": "3", "ano": "2023"
    });
    let a_outra_linha = serde_json::json!({
        "processo": A, "tipo": "T3", "orgao": "O3", "unidade": "U3",
        "mes": "7", "ano": "2021"
    });
    serde_json::json!({
        "unidade": "PPI", "data": "29/02/2024", "origem": "web",
        "total_declarado": 4, "linhas_observadas": 4, "nups_distintos": 2,
        "processos": [a.clone(), a, b, a_outra_linha], "requisicoes": 5,
    })
}

#[test]
fn acervo_historico_binario_preserva_linhas_e_conta_nups() {
    let (saida, total) = executar(Caso::Completo, true);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(total, 5);
    assert_eq!(json, esperado_completo());
}

#[test]
fn acervo_historico_reusa_menu_e_preserva_as_duas_paginas() {
    let (saidas, total) = executar_roteiro(Caso::Completo, true, None, 2);
    assert_eq!(total, 9);
    for (saida, requisicoes) in saidas.iter().zip([5, 4]) {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let mut esperado = esperado_completo();
        esperado["requisicoes"] = requisicoes.into();
        let relatorio: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(relatorio, esperado);
    }
}

#[test]
fn acervo_historico_binario_recusa_pagina_repetida_sem_parcial() {
    let (saida, total) = executar(Caso::Repetido, true);
    assert_eq!(total, 5);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("FaixaIncompleta"));
}

fn esperado_vazio() -> Value {
    serde_json::json!({
        "unidade": "PPI", "data": "29/02/2024", "origem": "web",
        "total_declarado": 0, "linhas_observadas": 0, "nups_distintos": 0,
        "processos": [], "requisicoes": 3,
    })
}

#[test]
fn acervo_historico_binario_zero_explicito_sem_detalhe() {
    let (saida, total) = executar(Caso::Vazio, true);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(total, 3);
    assert_eq!(json, esperado_vazio());
}

#[test]
fn acervo_historico_binario_rotula_mes_e_ano_do_processo() {
    let (saida, total) = executar(Caso::Completo, false);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(total, 5);
    let texto = String::from_utf8(saida.stdout).unwrap();
    let esperado = format!(
        "Acervo da unidade PPI em 29/02/2024: 4 linhas, 2 NUPs distintos.\n\
         Processo | Tipo | Órgão | Unidade | Mês do processo | Ano do processo\n\
         {A} | T1 | O1 | U1 | 11 | 2022\n\
         {A} | T1 | O1 | U1 | 11 | 2022\n\
         {B} | Técnico | Órgão B | Seção B | 3 | 2023\n\
         {A} | T3 | O3 | U3 | 7 | 2021\n"
    );
    assert_eq!(texto, esperado);
}

#[test]
fn acervo_historico_binario_zero_humano_so_resumo() {
    let (saida, total) = executar(Caso::Vazio, false);
    assert!(saida.status.success());
    assert_eq!(total, 3);
    assert_eq!(
        String::from_utf8(saida.stdout).unwrap(),
        "Acervo da unidade PPI em 29/02/2024: 0 linhas, 0 NUPs distintos.\n"
    );
}

#[test]
fn acervo_exporta_json_integral_inclusive_vazio() {
    use std::os::unix::fs::PermissionsExt;
    let pasta = Pasta::nova();
    for (caso, json_mode, esperado_total, nome) in [
        (Caso::Completo, true, 5, "completo-json.json"),
        (Caso::Completo, false, 5, "completo-humano.json"),
        (Caso::Vazio, true, 3, "vazio-json.json"),
        (Caso::Vazio, false, 3, "vazio-humano.json"),
    ] {
        let esperado = match caso {
            Caso::Completo => esperado_completo(),
            Caso::Vazio => esperado_vazio(),
            Caso::Repetido => unreachable!(),
        };
        let caminho = pasta.0.join(nome);
        let (saida, total) = executar_com_destino(caso, json_mode, Some(&caminho));
        assert!(saida.status.success(), "{:?}", saida.stderr);
        assert_eq!(total, esperado_total);
        let bytes = std::fs::read(&caminho).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&bytes).unwrap(), esperado);
        assert_eq!(
            std::fs::metadata(&caminho).unwrap().permissions().mode() & 0o777,
            0o600
        );
        if json_mode {
            assert_eq!(
                serde_json::from_slice::<Value>(&saida.stdout).unwrap(),
                serde_json::json!({
                    "arquivo": "gravado", "bytes": bytes.len(),
                    "escopo": "acervo_historico_verificado"
                })
            );
        } else {
            assert_eq!(
                String::from_utf8(saida.stdout).unwrap(),
                format!(
                    "IES: acervo histórico verificado gravado em arquivo privado ({} bytes).\n",
                    bytes.len()
                )
            );
        }
    }
    assert_eq!(std::fs::read_dir(&pasta.0).unwrap().count(), 4);
}

#[test]
fn acervo_exportacao_recusa_parcial_sem_arquivo() {
    let pasta = Pasta::nova();
    let parcial = pasta.0.join("parcial.json");
    let (saida, total) = executar_com_destino(Caso::Repetido, true, Some(&parcial));
    eprintln!(
        "parcial: total={total}, status={:?}, stdout_bytes={}, existe={}, entradas={:?}",
        saida.status.code(),
        saida.stdout.len(),
        parcial.exists(),
        std::fs::read_dir(&pasta.0).map(std::iter::Iterator::count)
    );
    assert_eq!(total, 5);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("FaixaIncompleta"));
    assert!(!parcial.exists());
    assert_eq!(std::fs::read_dir(&pasta.0).unwrap().count(), 0);
}

#[test]
fn acervo_exportacao_nao_sobrescreve() {
    let pasta = Pasta::nova();
    let existente = pasta.0.join("existente.json");
    std::fs::write(&existente, b"SENTINELA").unwrap();
    let (saida, total) = executar_com_destino(Caso::Completo, true, Some(&existente));
    eprintln!(
        "existente: total={total}, status={:?}, stdout_bytes={}, sentinela={}, entradas={:?}",
        saida.status.code(),
        saida.stdout.len(),
        std::fs::read(&existente).is_ok_and(|bytes| bytes.as_slice() == b"SENTINELA"),
        std::fs::read_dir(&pasta.0).map(std::iter::Iterator::count)
    );
    assert_eq!(total, 5);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("DestinoJaExiste"));
    assert_eq!(std::fs::read(&existente).unwrap(), b"SENTINELA");
    assert_eq!(std::fs::read_dir(&pasta.0).unwrap().count(), 1);
}

#[test]
fn acervo_exportacao_nao_cria_diretorio() {
    let pasta = Pasta::nova();
    let existente = pasta.0.join("existente.json");
    std::fs::write(&existente, b"SENTINELA").unwrap();
    let ausente = pasta.0.join("ausente/acervo.json");
    let (saida, total) = executar_com_destino(Caso::Vazio, true, Some(&ausente));
    eprintln!(
        "ausente: total={total}, status={:?}, stdout_bytes={}, existe={}, pai={}, sentinela={}, entradas={:?}",
        saida.status.code(),
        saida.stdout.len(),
        ausente.exists(),
        ausente.parent().unwrap().exists(),
        std::fs::read(&existente).is_ok_and(|bytes| bytes.as_slice() == b"SENTINELA"),
        std::fs::read_dir(&pasta.0).map(std::iter::Iterator::count)
    );
    assert_eq!(total, 3);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("DiretorioDeDestinoAusente"));
    assert!(!ausente.exists());
    assert!(!ausente.parent().unwrap().exists());
    assert_eq!(std::fs::read(&existente).unwrap(), b"SENTINELA");
    assert_eq!(std::fs::read_dir(&pasta.0).unwrap().count(), 1);
}

#[path = "unidade_acervo_https/estatisticas.rs"]
mod estatisticas;
