//! Bancada TLS/SQLite sintética compartilhada pelos testes de grupo.
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documentos_simulados::{self, Processo};
use iesei::grupos_envio::{self, Escopo, Membro};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, Destino, ProcessoSimulado};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "grupo-criar-cli";
pub(super) const NUP: &str = "00001.000001/2026-01";

#[path = "../aies_processo_enviar_cli/infra.rs"]
mod infra;
use infra::{aceitar, cabecalho, identidade, pedido, preparar_banco};
#[path = "falha_http.rs"]
mod falha_http;
use falha_http::{apos_exclusao, indisponivel};

struct Pasta(PathBuf);
impl Pasta {
    fn nova() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let pasta =
            std::env::temp_dir().join(format!("aies-grupo-criar-{}-{nanos}", std::process::id()));
        fs::create_dir(&pasta).unwrap();
        Self(pasta)
    }

    fn privado(&self, nome: &str, conteudo: &str) -> PathBuf {
        let caminho = self.0.join(nome);
        fs::write(&caminho, conteudo).unwrap();
        fs::set_permissions(&caminho, fs::Permissions::from_mode(0o600)).unwrap();
        caminho
    }
}
impl Drop for Pasta {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// Arquivos efêmeros e proxy da bancada CLI, sem produção.
pub(super) struct BancadaCli<'a> {
    pasta: &'a Pasta,
    controle: &'a Path,
    cookie: &'a Path,
    origem: &'a Path,
    cert: &'a Path,
    porta: u16,
}

impl BancadaCli<'_> {
    pub(super) fn guardar_previa(&self, conteudo: &str) -> PathBuf {
        self.pasta.privado("previa-grupo.json", conteudo)
    }

    pub(super) fn executar(&self, args: &[&str]) -> Output {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando.env_remove("IES_ANTI_IES_TESTE");
        comando
            .args(args)
            .env("IES_URL_CONTROLE_FILE", self.controle)
            .env("IES_COOKIE_FILE", self.cookie)
            .env("IES_ORIGEM_FILE", self.origem)
            .env("SSL_CERT_FILE", self.cert)
            .env("https_proxy", format!("http://127.0.0.1:{}", self.porta))
            .env("HOME", &self.pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .expect("binário da CLI")
    }
}

type Registro = (String, String, String);
type MembroPersistido = (String, String, String);

pub(super) type EstadoSql = (Vec<Registro>, Vec<MembroPersistido>, i64);

pub(super) struct EstadoFinal {
    pub(super) catalogo: EstadoSql,
    pub(super) processo: (Vec<String>, Option<String>),
}

// Oráculo SQL separado do leitor de domínio e da resposta HTTP.
fn estado_processo_sql(banco: &Connection) -> (Vec<String>, Option<String>) {
    let unidades = banco
        .prepare(
            "SELECT unidade FROM processo_abertura
             WHERE origem=?1 AND cenario=?2 AND id_procedimento='10'
             ORDER BY posicao",
        )
        .unwrap()
        .query_map([ORIGEM, CENARIO], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<String>>>()
        .unwrap();
    let anotacao = banco
        .query_row(
            "SELECT anotacao_origem FROM processo_simulado
             WHERE origem=?1 AND cenario=?2 AND id_procedimento='10'",
            [ORIGEM, CENARIO],
            |r| r.get(0),
        )
        .unwrap();
    (unidades, anotacao)
}

fn estado_sql(banco: &Connection) -> EstadoSql {
    let grupos = banco
        .prepare("SELECT id_grupo,nome,descricao FROM sim_grupo_envio ORDER BY id_grupo")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let membros = banco
        .prepare("SELECT id_grupo,id_unidade,nome FROM sim_grupo_envio_membro ORDER BY posicao")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let proximo = banco
        .query_row("SELECT proximo_id FROM sim_grupo_envio_catalogo", [], |r| {
            r.get(0)
        })
        .unwrap();
    (grupos, membros, proximo)
}

// Snapshot integral das quatro tabelas, incluindo chaves, ordem e oferta.
// Value lê TEXT literalmente (inclusive NUL); não usa quote() nem parser do IES.
fn foto_grupos_sql(banco: &Connection) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
    [
        "SELECT * FROM sim_grupo_envio_catalogo ORDER BY origem,cenario,unidade",
        "SELECT * FROM sim_grupo_envio ORDER BY origem,cenario,unidade,id_grupo",
        "SELECT * FROM sim_grupo_envio_membro ORDER BY origem,cenario,unidade,id_grupo,posicao",
        "SELECT * FROM sim_grupo_envio_unidade ORDER BY origem,cenario,unidade,id_unidade",
    ]
    .iter()
    .map(|sql| {
        let mut stmt = banco.prepare(sql).unwrap();
        let colunas = stmt.column_count();
        stmt.query_map([], |r| {
            (0..colunas)
                .map(|i| r.get(i))
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    })
    .collect()
}

// O proxy confere o formulário recebido, sem reaproveitar o serializador
// do cliente nem a interpretação do anti-IES. Não persiste o corpo.
fn conferir_corpo_envio(bytes: &[u8]) {
    let inicio = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    let campos: Vec<_> = form_urlencoded::parse(&bytes[inicio..]).collect();
    let valores = |chave: &str| {
        campos
            .iter()
            .filter(|(nome, _)| nome.as_ref() == chave)
            .map(|(_, valor)| valor.as_ref())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        valores("hdnUnidades"),
        ["001±X - Unidade¥1±Y - Outra¥003±Z - Terceira"]
    );
    assert_eq!(valores("hdnIdProtocolos"), ["10"]);
    assert_eq!(valores("chkSinRemoverAnotacoes"), ["on"]);
    assert_eq!(valores("chkSinManterAberto"), [] as [&str; 0]);
}

pub(super) fn executar_com<T>(
    falhar_releitura: Option<&str>,
    divergencia: Option<bool>,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_fase(falhar_releitura, divergencia, false, rodar)
}

pub(super) fn executar_com_fase<T>(
    falhar_releitura: Option<&str>,
    divergencia: Option<bool>,
    confirmar_envio: bool,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(
        falhar_releitura,
        divergencia,
        confirmar_envio,
        None,
        false,
        rodar,
    )
}

pub(super) fn executar_noop<T>(
    descricao_bruta: &'static str,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(None, None, false, Some(descricao_bruta), false, rodar)
}

pub(super) fn executar_alteracao<T>(
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(None, None, false, Some("\nA  B\n"), true, rodar)
}

#[expect(clippy::too_many_lines, reason = "bancada vertical compartilhada")]
fn executar_com_semente<T>(
    falhar_releitura: Option<&str>,
    divergencia: Option<bool>,
    confirmar_envio: bool,
    descricao_bruta: Option<&'static str>,
    autorizar_alteracao: bool,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    assert!(!confirmar_envio || divergencia == Some(false));
    let falhar_releitura = falhar_releitura.map(str::to_owned);
    let pasta = Pasta::nova();
    let (cert, identidade) = identidade(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let destino = escuta.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_sim = Arc::clone(&parar);
    let fase_envio = Arc::new(AtomicBool::new(false));
    let fase_sim = Arc::clone(&fase_envio);
    let alteracao_iniciada = Arc::new(AtomicBool::new(false));
    let alteracao_sim = Arc::clone(&alteracao_iniciada);
    let simulador = thread::spawn(move || {
        let (mut banco, instalacao) = preparar_banco(divergencia.map(|_| "Nota da origem"));
        // A composição depende do registro canônico da migração de grupos (#930).
        if let Some(divergente) = divergencia {
            let mut processo = processos::ler(&banco, &instalacao, CENARIO, "10")
                .unwrap()
                .unwrap();
            processo.destinos = vec![
                Destino {
                    id: "001".into(),
                    sigla: "X".into(),
                    descricao: "X - Unidade".into(),
                },
                Destino {
                    id: if divergente { "01" } else { "1" }.into(),
                    sigla: "Y".into(),
                    descricao: "Y - Outra".into(),
                },
                Destino {
                    id: "003".into(),
                    sigla: "Z".into(),
                    descricao: "Z - Terceira".into(),
                },
            ];
            processo.aberto_em.push("A".into());
            processos::guardar(&mut banco, &instalacao, CENARIO, &processo).unwrap();
        }
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: "ORIGEM",
        };
        grupos_envio::semear(
            &banco,
            escopo,
            &[
                Membro {
                    id: "001".into(),
                    nome: "X - Unidade".into(),
                },
                Membro {
                    id: "1".into(),
                    nome: "Y - Outra".into(),
                },
            ],
        )
        .unwrap();
        assert_eq!(estado_sql(&banco), (vec![], vec![], 1));
        let foto_noop = descricao_bruta.map(|bruta| {
            let membros = grupos_envio::unidades(&banco, escopo).unwrap().unwrap();
            let id = grupos_envio::criar(&banco, escopo, "Legado", "Inicial", &membros).unwrap();
            assert_eq!(id, "1");
            let sentinela = grupos_envio::criar(&banco, escopo, "Sentinela", "Intacto", &[]).unwrap();
            assert_eq!(sentinela, "2");
            assert_eq!(banco.execute(
                "UPDATE sim_grupo_envio SET descricao=?1 WHERE origem=?2 AND cenario=?3 AND unidade='ORIGEM' AND id_grupo='1'",
                rusqlite::params![bruta, ORIGEM, CENARIO],
            ).unwrap(), 1);
            let estado = estado_sql(&banco);
            assert_eq!(estado.0[0].2, bruta);
            (foto_grupos_sql(&banco), banco.total_changes())
        });
        let processo_inicial = processos::ler(&banco, &instalacao, CENARIO, "10").unwrap();
        let sql_inicial = estado_processo_sql(&banco);
        if divergencia.is_some() {
            assert_eq!(sql_inicial.0, ["ORIGEM", "A"]);
            assert_eq!(sql_inicial.1.as_deref(), Some("Nota da origem"));
        }
        let conferir_foto = |banco: &Connection| {
            if let Some((foto, mudancas)) = &foto_noop {
                let alterou = alteracao_sim.load(Ordering::SeqCst);
                let mut esperada = foto.clone();
                if alterou {
                    use rusqlite::types::Value;
                    assert!(autorizar_alteracao);
                    assert_eq!(esperada[1][0][3], Value::Text("1".into()));
                    assert_eq!(esperada[1][0][4], Value::Text("Legado".into()));
                    esperada[1][0][4] = Value::Text("Novo".into());
                }
                assert_eq!(foto_grupos_sql(banco), esperada);
                assert_eq!(banco.total_changes(), *mudancas + u64::from(alterou));
                assert_eq!(estado_processo_sql(banco), sql_inicial);
                assert_eq!(
                    processos::ler(banco, &instalacao, CENARIO, "10").unwrap(),
                    processo_inicial
                );
            }
        };
        let oferta_inicial = grupos_envio::unidades(&banco, escopo).unwrap();
        let mut catalogo_criado = None;
        while let Some(mut tcp) = aceitar(&escuta, &parar_sim) {
            atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
            conferir_foto(&banco);
            if divergencia.is_some() {
                if fase_sim.load(Ordering::SeqCst) {
                    let estado = estado_processo_sql(&banco);
                    assert_eq!(estado.0, ["A", "X", "Y", "Z"]);
                    assert_eq!(estado.1.as_deref(), Some(""));
                } else {
                    assert_eq!(estado_processo_sql(&banco), sql_inicial);
                    assert_eq!(
                        processos::ler(&banco, &instalacao, CENARIO, "10").unwrap(),
                        processo_inicial
                    );
                }
                assert_eq!(
                    grupos_envio::unidades(&banco, escopo).unwrap(),
                    oferta_inicial
                );
                let estado = estado_sql(&banco);
                if let Some(criado) = &catalogo_criado {
                    assert_eq!(&estado, criado);
                } else if !estado.0.is_empty() {
                    conferir_persistencia(&estado);
                    catalogo_criado = Some(estado);
                }
            }
        }
        conferir_foto(&banco);
        assert_eq!(alteracao_sim.load(Ordering::SeqCst), autorizar_alteracao);
        EstadoFinal {
            catalogo: estado_sql(&banco),
            processo: estado_processo_sql(&banco),
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar_proxy = Arc::clone(&parar);
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let capturada = Arc::clone(&trilha);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut enviado = false;
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, acao) = pedido(&mut canal);
            if metodo == "POST" && acao == "procedimento_enviar" {
                assert!(confirmar_envio, "POST de envio não esperado");
                conferir_corpo_envio(&bytes);
                assert!(!fase_envio.swap(true, Ordering::SeqCst), "POST repetido");
            }
            if metodo == "POST" && acao == "grupo_unidade_alterar" {
                assert!(autorizar_alteracao);
                assert!(!alteracao_iniciada.swap(true, Ordering::SeqCst));
            }
            let resposta =
                if enviado && metodo == "GET" && falhar_releitura.as_deref() == Some(acao.as_str())
                {
                    indisponivel()
                } else {
                    let mut backend = TcpStream::connect(destino).unwrap();
                    backend.write_all(&bytes).unwrap();
                    backend.shutdown(Shutdown::Write).unwrap();
                    let mut resposta = Vec::new();
                    backend.read_to_end(&mut resposta).unwrap();
                    resposta
                };
            // Fase da releitura: cadastro ou tramitação.
            let escrita = if divergencia.is_some() {
                "procedimento_enviar"
            } else {
                "grupo_unidade_cadastrar"
            };
            if metodo == "POST" && acao == escrita {
                enviado = true;
            }
            {
                let mut trilha = capturada.lock().unwrap();
                trilha.push(format!("{metodo} {acao}"));
                if descricao_bruta.is_some() && metodo == "GET" && acao == "grupo_unidade_alterar" {
                    // Testemunha HTTP antes de entregar a resposta ao CLI.
                    let limite = resposta
                        .windows(4)
                        .position(|w| w == b"\r\n\r\n")
                        .expect("HTTP headers");
                    let cab = std::str::from_utf8(&resposta[..limite]).unwrap();
                    let status = cab
                        .lines()
                        .next()
                        .unwrap()
                        .split_whitespace()
                        .nth(1)
                        .unwrap();
                    let corpo = &resposta[limite + 4..];
                    if status == "503" {
                        assert_eq!(
                            serde_json::from_slice::<serde_json::Value>(corpo).unwrap()["erro"],
                            "observacao_insuficiente"
                        );
                        trilha.push("RESPOSTA alterar 503 observacao_insuficiente".to_owned());
                    } else {
                        trilha.push(format!("RESPOSTA alterar {status}"));
                    }
                }
            }
            let resposta = apos_exclusao(&metodo, &acao, falhar_releitura.as_deref(), resposta);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let cli = BancadaCli {
        pasta: &pasta,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
        cert: &cert,
        porta,
    };
    let resultado = rodar(&cli, &trilha);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let finalizado = simulador.join().unwrap();
    let pedidos = trilha.lock().unwrap().clone();
    if divergencia.is_some() {
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.as_str() == "POST procedimento_enviar")
                .count(),
            usize::from(confirmar_envio)
        );
        assert!(!pedidos.iter().any(|p| p == "POST anotacao_registrar"));
    }
    (resultado, pedidos, finalizado)
}

pub(super) fn conferir_persistencia(estado: &EstadoSql) {
    assert_eq!(
        *estado,
        (
            vec![(
                "1".to_owned(),
                "Grupo teste".to_owned(),
                "Descrição".to_owned()
            )],
            vec![
                ("1".to_owned(), "001".to_owned(), "X - Unidade".to_owned()),
                ("1".to_owned(), "1".to_owned(), "Y - Outra".to_owned()),
            ],
            2,
        )
    );
}
