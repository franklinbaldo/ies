//! CLI real, HTTPS local e anti-IES: reusa URL do formulário, nunca a tela.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::andamentos::{self, Historico, Linha as Andamento};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documentos_simulados::{self, Processo};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, Destino, ProcessoSimulado};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use serde_json::Value;
use sha2::Digest;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-processo-email-indexado";
const NUP: &str = "00001.000001/2026-01";
const DE: &str = "unidade@example.test";
const PARA: &str = "pessoa@example.test";

#[path = "aies_processo_enviar_cli/infra.rs"]
mod infra;

struct Pasta(PathBuf);

#[derive(Clone, Copy, Debug)]
enum RespostaOfertaAquecida {
    Login,
    Waf,
    Indisponivel,
    Ausente,
    Removida,
    FormularioDesmentido,
}

impl Pasta {
    fn nova() -> Self {
        static CONTADOR: AtomicUsize = AtomicUsize::new(0);
        let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let path = std::env::temp_dir().join(format!(
            "aies-processo-email-{}-{millis}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn privado(&self, nome: &str, texto: &str) -> PathBuf {
        let path = self.0.join(nome);
        fs::write(&path, texto).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        path
    }

    fn indice(&self) -> PathBuf {
        self.0.join("indice/ies.sqlite3")
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn preparar() -> (Connection, Instalacao) {
    let (banco, instalacao) = infra::preparar_banco(None);
    andamentos::guardar(
        &banco,
        &instalacao,
        CENARIO,
        "10",
        &Historico {
            total_declarado: 1,
            linhas: vec![Andamento {
                ocorrido_em: "10/11/2026 08:00".into(),
                unidade: "ORIGEM".into(),
                usuario: "operador".into(),
                descricao: "Processo recebido na unidade".into(),
            }],
        },
    )
    .unwrap();
    (banco, instalacao)
}

fn executar(pasta: &Pasta, porta: u16, cert: &Path, args: &[&str], sem_indice: bool) -> Output {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(args)
        .env("IES_URL_CONTROLE_FILE", pasta.0.join("url"))
        .env("IES_COOKIE_FILE", pasta.0.join("cookie"))
        .env("IES_ORIGEM_FILE", pasta.0.join("origem"))
        .env("IES_INDICE_FILE", pasta.indice())
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE");
    if sem_indice {
        comando.env("IES_SEM_INDICE", "1");
    } else {
        comando.env_remove("IES_SEM_INDICE");
    }
    comando.output().expect("binário IES")
}

fn bancada<T>(
    executar_cli: impl FnOnce(&dyn Fn(&[&str], bool) -> Output, &Pasta) -> T,
) -> (T, Vec<String>) {
    bancada_com_recusa(None, executar_cli)
}

fn bancada_com_recusa<T>(
    recusar_segundo_formulario: Option<RespostaOfertaAquecida>,
    executar_cli: impl FnOnce(&dyn Fn(&[&str], bool) -> Output, &Pasta) -> T,
) -> (T, Vec<String>) {
    let pasta = Pasta::nova();
    let (cert, identidade) = infra::identidade(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    pasta.privado("cookie", "PHPSESSID=FICTICIO");

    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    servidor.set_nonblocking(true).unwrap();
    let destino = servidor.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parada_servidor = Arc::clone(&parar);
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = preparar();
        while let Some(mut tcp) = infra::aceitar(&servidor, &parada_servidor) {
            atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let parada_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut leituras_de_formulario = 0;
        while let Some(mut tcp) = infra::aceitar(&proxy, &parada_proxy) {
            assert!(infra::cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = infra::pedido(&mut canal);
            eventos_proxy
                .lock()
                .unwrap()
                .push(format!("{metodo} {acao}"));
            if metodo == "GET" && acao == "procedimento_enviar_email" {
                leituras_de_formulario += 1;
                if leituras_de_formulario == 2
                    && let Some(status) = recusar_segundo_formulario
                {
                    let (codigo, motivo, corpo) = match status {
                        RespostaOfertaAquecida::Login => (
                            200,
                            "OK",
                            "<html><form id='frmLogin'><input name='txtUsuario'></form></html>",
                        ),
                        RespostaOfertaAquecida::Waf => (
                            403,
                            "Forbidden",
                            "<html><head><title>Acesso Negado</title></head><body>bloqueada por nossa política de segurança</body></html>",
                        ),
                        RespostaOfertaAquecida::Indisponivel => (503, "Service Unavailable", ""),
                        RespostaOfertaAquecida::Ausente => (404, "Not Found", ""),
                        RespostaOfertaAquecida::Removida => (410, "Gone", ""),
                        RespostaOfertaAquecida::FormularioDesmentido => (
                            200,
                            "OK",
                            "<html><body>formulário não publicado</body></html>",
                        ),
                    };
                    write!(
                        canal,
                        "HTTP/1.1 {codigo} {motivo}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    )
                    .unwrap();
                    canal.flush().unwrap();
                    continue;
                }
            }
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&pedido).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let chamar = |args: &[&str], sem_indice| executar(&pasta, porta, &cert, args, sem_indice);
    let resultado = executar_cli(&chamar, &pasta);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    simulador.join().unwrap();
    let trilha = eventos.lock().unwrap().clone();
    let _ = origem;
    (resultado, trilha)
}

fn args(confirmar: bool) -> Vec<&'static str> {
    let mut args = vec![
        "--json",
        "--unidade",
        "ORIGEM",
        "processo",
        "enviar-email",
        NUP,
        "--de",
        DE,
        "--para",
        PARA,
        "--assunto",
        "Medição sintética",
        "--mensagem",
        "Corpo sintético da bancada",
    ];
    if confirmar {
        args.push("--confirmar");
    }
    args
}

fn json(saida: &Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

fn substituir_link(pasta: &Pasta) {
    let banco = Connection::open(pasta.indice()).unwrap();
    banco
        .execute(
            "UPDATE link_assinado SET url=?1 WHERE acao='procedimento_enviar_email' AND objeto='10'",
            [format!(
                "{ORIGEM}/controlador.php?acao=procedimento_enviar_email&acao_origem=arvore_visualizar&id_procedimento=999&arvore=1&infra_hash={}",
                "f".repeat(64)
            )],
        )
        .unwrap();
    assert_eq!(banco.changes(), 1);
}

fn remover_link_formulario(pasta: &Pasta) {
    let banco = Connection::open(pasta.indice()).unwrap();
    banco
        .execute(
            "DELETE FROM link_assinado WHERE acao='procedimento_enviar_email' AND objeto='10'",
            [],
        )
        .unwrap();
    assert_eq!(banco.changes(), 1);
}

fn diagnostico_link_formulario(pasta: &Pasta) -> (usize, usize, usize) {
    let cookie = fs::read_to_string(pasta.0.join("cookie")).unwrap();
    let geracao = hex::encode(sha2::Sha256::digest(cookie.trim().as_bytes()));
    let banco = Connection::open(pasta.indice()).unwrap();
    let mut consulta = banco
        .prepare(
            "SELECT geracao_sessao, unidade, url FROM link_assinado \
             WHERE acao='procedimento_enviar_email' AND objeto='10'",
        )
        .unwrap();
    let linhas = consulta
        .query_map([], |linha| {
            Ok((
                linha.get::<_, String>(0)?,
                linha.get::<_, String>(1)?,
                linha.get::<_, String>(2)?,
            ))
        })
        .unwrap();
    let mut total = 0;
    let mut chave_atual = 0;
    let mut url_do_processo = 0;
    for linha in linhas {
        let (geracao_guardada, unidade, url) = linha.unwrap();
        total += 1;
        chave_atual += usize::from(geracao_guardada == geracao && unidade == "110000001");
        url_do_processo += usize::from(
            url.starts_with(&format!("{ORIGEM}/controlador.php?"))
                && url.contains("acao=procedimento_enviar_email")
                && url.contains("id_procedimento=10"),
        );
    }
    (total, chave_atual, url_do_processo)
}

#[test]
fn url_do_formulario_quente_reduz_um_get_e_fallback_nao_duplica_envio() {
    let previa = args(false);
    let confirmar = args(true);
    let ((previa_sem_indice, confirmar_sem_indice), eventos_frios) = bancada(|chamar, _| {
        let previa = chamar(&previa, true);
        let confirmado = chamar(&confirmar, true);
        (json(&previa), json(&confirmado))
    });
    let ((previa_trabalho, previa_trabalho_quente, confirmar_trabalho), eventos_trabalho) =
        bancada(|chamar, pasta| {
            let inicial = chamar(&previa, false);
            remover_link_formulario(pasta);
            let trabalho = chamar(&previa, false);
            remover_link_formulario(pasta);
            let confirmado = chamar(&confirmar, false);
            (json(&inicial), json(&trabalho), json(&confirmado))
        });
    let ((previa_inicial, quentes, confirmado), eventos_quentes) = bancada(|chamar, pasta| {
        let fria = chamar(&previa, false);
        assert_eq!(
            diagnostico_link_formulario(pasta),
            (1, 1, 1),
            "formulário publicado deveria ficar indexado para a sessão/unidade/processo atuais"
        );
        let quente = chamar(&previa, false);
        let confirmado = chamar(&confirmar, false);
        (json(&fria), json(&quente), json(&confirmado))
    });
    assert_eq!(previa_sem_indice["estado"], "previa");
    assert_eq!(previa_inicial["estado"], "previa");
    assert_eq!(quentes["estado"], "previa");
    assert_eq!(previa_sem_indice["requisicoes"], 6);
    assert_eq!(previa_inicial["requisicoes"], 6);
    assert_eq!(previa_trabalho["requisicoes"], 6);
    assert_eq!(previa_trabalho_quente["requisicoes"], 4);
    assert_eq!(
        quentes["requisicoes"], 3,
        "trilha do formulário indexado: {eventos_quentes:?}"
    );
    assert_eq!(confirmar_sem_indice["requisicoes"], 9);
    assert_eq!(confirmar_trabalho["requisicoes"], 7);
    assert_eq!(confirmado["estado"], "confirmado");
    assert_eq!(confirmado["requisicoes"], 6);
    assert_eq!(confirmado["correspondencia"], "2");
    for campo in ["processo", "id_procedimento", "estado"] {
        assert_eq!(previa_sem_indice[campo], previa_inicial[campo]);
        assert_eq!(previa_sem_indice[campo], previa_trabalho_quente[campo]);
        assert_eq!(previa_sem_indice[campo], quentes[campo]);
    }
    for campo in ["processo", "id_procedimento", "correspondencia", "estado"] {
        assert_eq!(confirmar_sem_indice[campo], confirmado[campo]);
        assert_eq!(confirmar_sem_indice[campo], confirmar_trabalho[campo]);
    }
    assert_eq!(
        eventos_frios
            .iter()
            .filter(|e| *e == "POST procedimento_enviar_email")
            .count(),
        1
    );
    assert_eq!(
        eventos_trabalho
            .iter()
            .filter(|evento| *evento == "POST procedimento_enviar_email")
            .count(),
        1
    );
    assert_eq!(
        eventos_frios
            .iter()
            .filter(|evento| *evento == "GET arvore_visualizar")
            .count(),
        2
    );
    assert_eq!(
        eventos_trabalho
            .iter()
            .filter(|evento| *evento == "GET arvore_visualizar")
            .count(),
        3
    );
    assert_eq!(
        eventos_quentes
            .iter()
            .filter(|evento| *evento == "GET arvore_visualizar")
            .count(),
        1,
        "leitura da janela: {eventos_quentes:?}"
    );
    let posts: Vec<_> = eventos_quentes
        .iter()
        .enumerate()
        .filter(|(_, evento)| *evento == "POST procedimento_enviar_email")
        .collect();
    let [(posicao, _)] = posts.as_slice() else {
        panic!("um POST esperado: {eventos_quentes:?}");
    };
    assert_eq!(
        eventos_quentes[*posicao + 1],
        "GET procedimento_consultar_historico"
    );
    assert!(eventos_quentes[..*posicao].contains(&"GET procedimento_consultar_historico".into()));
}

#[test]
fn link_guardado_recusado_volta_a_janela_e_confirma_uma_vez() {
    let previa = args(false);
    let confirmar = args(true);
    let ((saida, ()), eventos) = bancada(|chamar, pasta| {
        let primeira = chamar(&previa, false);
        assert_eq!(json(&primeira)["requisicoes"], 6);
        substituir_link(pasta);
        let saida = chamar(&confirmar, false);
        (saida, ())
    });
    let json = json(&saida);
    assert_eq!(json["estado"], "confirmado");
    assert_eq!(json["requisicoes"], 7);
    assert!(eventos.contains(&"POST procedimento_enviar_email".into()));
    let posts: Vec<_> = eventos
        .iter()
        .enumerate()
        .filter(|(_, evento)| *evento == "POST procedimento_enviar_email")
        .collect();
    let [(posicao, _)] = posts.as_slice() else {
        panic!("fallback não pode duplicar envio: {eventos:?}");
    };
    assert_eq!(
        eventos[*posicao + 1],
        "GET procedimento_consultar_historico"
    );
    assert!(
        eventos.contains(&"GET arvore_visualizar".into()),
        "o fallback leu a janela depois da árvore atual: {eventos:?}"
    );
}

#[test]
fn recusa_de_transporte_na_oferta_aquecida_nao_abre_janela_nem_envia_email() {
    for status in [
        RespostaOfertaAquecida::Login,
        RespostaOfertaAquecida::Waf,
        RespostaOfertaAquecida::Indisponivel,
    ] {
        let previa = args(false);
        let ((falha, ()), eventos) = bancada_com_recusa(Some(status), |chamar, _| {
            json(&chamar(&previa, false));
            let falha = chamar(&previa, false);
            (falha, ())
        });
        assert!(!falha.status.success(), "{status:?}");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| *evento == "GET procedimento_enviar_email")
                .count(),
            2,
            "{status:?}: a recusa na oferta aquecida não pode provocar GETs de fallback: {eventos:?}"
        );
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| *evento == "POST procedimento_enviar_email")
                .count(),
            0,
            "{status:?}: prévia recusada não pode enviar: {eventos:?}"
        );
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| *evento == "GET arvore_visualizar")
                .count(),
            1,
            "{status:?}: o GET da árvore inicial deve ser o único; não reabra a janela: {eventos:?}"
        );
    }
}

#[test]
fn oferta_aquecida_com_404_ou_410_mantem_fallback_e_unico_post() {
    for status in [
        RespostaOfertaAquecida::Ausente,
        RespostaOfertaAquecida::Removida,
        RespostaOfertaAquecida::FormularioDesmentido,
    ] {
        let previa = args(false);
        let confirmar = args(true);
        let ((saida, ()), eventos) = bancada_com_recusa(Some(status), |chamar, _| {
            json(&chamar(&previa, false));
            let saida = chamar(&confirmar, false);
            (saida, ())
        });
        let resposta = json(&saida);
        assert_eq!(resposta["estado"], "confirmado", "{status:?}");
        assert_eq!(resposta["correspondencia"], "2", "{status:?}");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| *evento == "POST procedimento_enviar_email")
                .count(),
            1,
            "{status:?}: {eventos:?}"
        );
        assert!(
            eventos
                .iter()
                .filter(|evento| *evento == "GET arvore_visualizar")
                .count()
                == 2,
            "{status:?}: oferta expirada deve voltar à janela: {eventos:?}"
        );
    }
}
