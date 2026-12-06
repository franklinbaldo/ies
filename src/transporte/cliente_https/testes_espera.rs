//! Ensaio de espera por leitura com HTTP em loopback, sem SEI ou TLS.
use super::{ESPERA_EXPORTACAO, TEMPO_LIMITE, espera_de_leitura};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

const CURTO: Duration = Duration::from_millis(150);
const LONGO: Duration = Duration::from_millis(1200);
const ATRASO: Duration = Duration::from_millis(450);

fn servidor(atraso: Duration, corpo_lento: bool) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let tarefa = thread::spawn(move || {
        let (mut conexao, _) = listener.accept().unwrap();
        conexao.set_read_timeout(Some(LONGO)).unwrap();
        let mut leitor = BufReader::new(&mut conexao);
        loop {
            let mut linha = String::new();
            assert_ne!(leitor.read_line(&mut linha).unwrap(), 0);
            if linha == "\r\n" {
                break;
            }
        }
        let cabecalho = b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\n";
        if corpo_lento {
            conexao.write_all(cabecalho).unwrap();
            conexao.write_all(b"%PDF-").unwrap();
        }
        thread::sleep(atraso);
        if corpo_lento {
            let _ = conexao.write_all(b"1");
        } else {
            let _ = conexao.write_all(cabecalho);
            let _ = conexao.write_all(b"%PDF-1");
        }
    });
    (url, tarefa)
}

fn agente() -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_per_read(Some(CURTO))
        .build()
        .into()
}

#[test]
fn espera_focal_no_post_nao_altera_agente_ou_get_alheio() {
    assert_eq!(TEMPO_LIMITE, Duration::from_secs(30));
    assert_eq!(ESPERA_EXPORTACAO, Duration::from_secs(300));
    let agente = agente();
    let (url, tarefa) = servidor(ATRASO, false);
    let resposta = espera_de_leitura(agente.post(&url), Some(LONGO)).send(&[][..]);
    assert_eq!(resposta.unwrap().status().as_u16(), 200);
    tarefa.join().unwrap();

    let (url, tarefa) = servidor(ATRASO, false);
    let resposta = espera_de_leitura(agente.get(&url), None).call();
    assert!(matches!(resposta, Err(ureq::Error::Timeout(_))));
    tarefa.join().unwrap();
}

#[test]
fn espera_focal_no_get_abrange_corpo_e_ainda_expira() {
    let agente = agente();
    let (url, tarefa) = servidor(ATRASO, true);
    let resposta = espera_de_leitura(agente.get(&url), Some(LONGO))
        .call()
        .unwrap();
    let mut bytes = Vec::new();
    resposta
        .into_body()
        .into_reader()
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes, b"%PDF-1");
    tarefa.join().unwrap();

    let (url, tarefa) = servidor(LONGO + ATRASO, true);
    let resposta = espera_de_leitura(agente.get(&url), Some(LONGO))
        .call()
        .unwrap();
    let mut bytes = Vec::new();
    assert!(
        resposta
            .into_body()
            .into_reader()
            .read_to_end(&mut bytes)
            .is_err()
    );
    assert_eq!(bytes, b"%PDF-");
    tarefa.join().unwrap();
}
