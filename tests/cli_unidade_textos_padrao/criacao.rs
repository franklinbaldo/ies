use super::*;
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use rusqlite::{Connection, params};
use std::io::Read;
use std::net::Shutdown;

const CENARIO: &str = "texto-padrao-criar";
const ALTERAR: &str = "texto_padrao_interno_alterar";
const CADASTRAR: &str = "texto_padrao_interno_cadastrar";
const EXCLUIR: &str = "texto_padrao_interno_excluir";
const HTML: &str = "<p>Revisão & ensaio</p>\n<p>@unidade@</p> ";

fn preparar() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    banco.execute(
        "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, descricao, conteudo_html)
         VALUES (?1, ?2, 'TESTE', '007', 'Prévio', '', '<p>anterior</p>'),
                (?1, ?2, 'TESTE', '005', 'Preservado', '', '<p>fica</p>')",
        params![ORIGEM, CENARIO],
    ).unwrap();
    (banco, origem)
}

fn servir(
    backend: &TcpListener,
    fluxo: &mut (impl Read + Write),
    esperado: (&str, &str),
    mascarar_aceite: bool,
) {
    let (pedido, metodo, acao) = bancada::pedido(fluxo);
    assert_eq!((metodo.as_str(), acao.as_str()), esperado);
    let mut destino = TcpStream::connect(backend.local_addr().unwrap()).unwrap();
    destino.write_all(&pedido).unwrap();
    destino.shutdown(Shutdown::Write).unwrap();
    let mut resposta = Vec::new();
    std::io::copy(&mut destino, &mut resposta).unwrap();
    if mascarar_aceite
        && esperado.0 == "POST"
        && matches!(esperado.1, CADASTRAR | ALTERAR | EXCLUIR)
    {
        assert!(resposta.starts_with(b"HTTP/1.1 302"));
        fluxo.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    } else {
        fluxo.write_all(&resposta).unwrap();
    }
    fluxo.flush().unwrap();
}

#[test]
fn cli_cria_texto_padrao_com_um_post_e_releitura_independente() {
    exercitar(CADASTRAR, false, false);
    exercitar(CADASTRAR, true, false);
    exercitar(CADASTRAR, false, true);
}

#[test]
fn cli_altera_texto_padrao_com_um_post_preservando_o_id() {
    exercitar(ALTERAR, false, false);
    exercitar(ALTERAR, true, false);
    exercitar(ALTERAR, false, true);
}

#[test]
fn cli_exclui_texto_padrao_com_um_post_sem_afetar_outro_id() {
    exercitar(EXCLUIR, false, false);
    exercitar(EXCLUIR, true, false);
    exercitar(EXCLUIR, false, true);
}

fn exercitar(acao: &'static str, reusar: bool, mascarar_aceite: bool) {
    let pasta = Pasta::nova();
    let (cert, identidade) = identidade(&pasta.0, HOST);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "controle",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{CONTEXTO}&infra_hash={HASH}"
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let arquivo = pasta.privado("texto.html", HTML);
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = proxy.local_addr().unwrap();
    proxy.set_nonblocking(true).unwrap();
    let backend = TcpListener::bind("127.0.0.1:0").unwrap();
    let escuta = backend.try_clone().unwrap();
    escuta.set_nonblocking(true).unwrap();
    let fria = [("GET", "procedimento_controlar"), ("GET", ACAO)];
    let lista = &fria[usize::from(reusar)..];
    let mut roteiro = Vec::new();
    if reusar {
        roteiro.extend(fria);
    }
    roteiro.extend_from_slice(lista);
    if acao != EXCLUIR {
        roteiro.push(("GET", acao));
    }
    if !reusar {
        roteiro.extend_from_slice(lista);
    }
    roteiro.push(("GET", CONSULTAR));
    roteiro.extend_from_slice(lista);
    if acao != EXCLUIR {
        roteiro.push(("GET", acao));
    }
    roteiro.extend([("POST", acao), ("GET", ACAO)]);
    if acao != EXCLUIR {
        roteiro.push(("GET", CONSULTAR));
        if !reusar {
            roteiro.extend_from_slice(lista);
        }
        roteiro.push(("GET", CONSULTAR));
    } else {
        roteiro.extend_from_slice(lista);
    }
    let total = roteiro.len();
    let servidor = std::thread::spawn(move || {
        let (banco, instalacao) = preparar();
        for _ in 0..total {
            let mut tcp = aceitar(&escuta);
            tcp.set_nonblocking(false).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let mut stmt = banco
            .prepare(
                "SELECT id_texto, nome, conteudo_html FROM sim_texto_padrao
             WHERE origem=?1 AND cenario=?2 AND unidade='TESTE' ORDER BY id_texto",
            )
            .unwrap();
        stmt.query_map(params![ORIGEM, CENARIO], |linha| {
            Ok((
                linha.get::<_, String>(0)?,
                linha.get::<_, String>(1)?,
                linha.get::<_, String>(2)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for esperado in roteiro {
            let mut tcp = aceitar(&proxy);
            tcp.set_nonblocking(false).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            servir(&backend, &mut canal, esperado, mascarar_aceite);
        }
    });
    let executar = |args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .current_dir(&pasta.0)
            .args(args)
            .args(["--unidade", "TESTE", "--json"])
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://{endereco}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
            .env_remove("IES_SEM_INDICE");
        if !reusar {
            comando.env("IES_SEM_INDICE", "1");
        }
        let saida = comando.output().unwrap();
        if mascarar_aceite && args.contains(&"--confirmar") {
            assert!(!saida.status.success());
            assert!(saida.stdout.is_empty());
            let erro = String::from_utf8_lossy(&saida.stderr);
            assert!(
                erro.contains(if acao == EXCLUIR {
                    "A exclusão não retornou o redirecionamento esperado"
                } else {
                    "não retornou o redirecionamento esperado"
                }),
                "{erro}"
            );
            let observacao = if acao == CADASTRAR {
                "Releitura: candidato 8"
            } else {
                "Releitura: estado solicitado observado"
            };
            assert!(erro.contains(observacao), "{erro}");
            return Value::Null;
        }
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<Value>(&saida.stdout).unwrap()
    };
    let preservado = (
        "005".to_owned(),
        "Preservado".to_owned(),
        "<p>fica</p>".to_owned(),
    );
    let previo = (
        "007".to_owned(),
        "Prévio".to_owned(),
        "<p>anterior</p>".to_owned(),
    );
    if reusar {
        let catalogo = executar(&["unidade", "listar-textos-padrao"]);
        assert_eq!(catalogo["total_declarado"], 2);
    }
    let esperado = if acao == EXCLUIR {
        let args = ["texto-padrao", "excluir", "007"];
        let previa = executar(&args);
        assert_eq!(previa["id"], "007");
        assert_eq!(previa["excluido"], false);
        let antes = executar(&["texto-padrao", "obter", "007"]);
        assert_eq!(antes["conteudo_html"], "<p>anterior</p>");
        let excluido = executar(&["texto-padrao", "excluir", "007", "--confirmar"]);
        if mascarar_aceite {
            assert!(excluido.is_null());
        } else {
            assert_eq!(excluido["id"], "007");
            assert_eq!(excluido["excluido"], true);
        }
        let lista = executar(&["unidade", "listar-textos-padrao"]);
        assert_eq!(lista["total_declarado"], 1);
        assert_eq!(lista["itens"][0]["id"], "005");
        vec![preservado]
    } else {
        let mut args = if acao == ALTERAR {
            vec!["texto-padrao", "alterar", "007"]
        } else {
            vec!["texto-padrao", "criar"]
        };
        args.extend([
            "--nome",
            "Novo",
            "--descricao",
            "Criado",
            "--conteudo-arquivo",
            arquivo.to_str().unwrap(),
        ]);
        let previa = executar(&args);
        assert!(previa.get("id").is_none());
        assert_eq!(previa["conteudo_bytes"], HTML.len());
        let antes = executar(&["texto-padrao", "obter", "007"]);
        assert_eq!(antes["nome"], "Prévio");
        assert_eq!(antes["conteudo_html"], "<p>anterior</p>");
        args.push("--confirmar");
        let salvo = executar(&args);
        let id_esperado = if acao == ALTERAR { "007" } else { "8" };
        let id = if mascarar_aceite {
            assert!(salvo.is_null());
            id_esperado
        } else {
            salvo["id"].as_str().unwrap()
        };
        assert_eq!(id, id_esperado);
        let relido = executar(&["texto-padrao", "obter", id]);
        assert_eq!(relido["id"], id);
        assert_eq!(relido["conteudo_html"], HTML);
        let novo = (id.to_owned(), "Novo".to_owned(), HTML.to_owned());
        if acao == ALTERAR {
            vec![preservado, novo]
        } else {
            vec![preservado, previo, novo]
        }
    };
    tunel.join().unwrap();
    assert_eq!(servidor.join().unwrap(), esperado);
}
