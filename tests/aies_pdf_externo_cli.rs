//! #332 BDD-332-03/04: binário real → HTTPS local → anti-IES → SQLite → releitura.
//! Hipótese sintética; nunca comunica com uma instalação SEI.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::pdf_externo;
use native_tls::TlsAcceptor;
use serde_json::Value;
#[path = "support/falha.rs"]
mod falha_cli;
use falha_cli::falha;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const ORIGEM: &str = "https://sei.test/sei";
const NUP: &str = "00001.000001/2026-01";
const CENARIO: &str = "bdd-332-binario";

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
use bancada::pedido;

#[path = "aies_pdf_externo_cli/bancada_pdf.rs"]
mod bancada_pdf;
use bancada_pdf::{EntradaDeJuntada, Leitura, aceitar, preparar_banco, preparar_banco_com_numero};

type ResultadoBancada = (Vec<Output>, Vec<String>, usize, Vec<Option<Vec<u8>>>);

#[derive(Clone, Copy)]
enum ScratchPdf {
    Livre,
    Orfao,
}

enum FalhaPrevia {
    LimiteMenor(usize),
    SemAnexos(usize),
    DocumentoFechado,
    ArvoreComInterno,
    ZipMembroAlheio,
    PdfSemOpcaoA,
}

fn executar(
    cadastro_incerto: Option<usize>,
    somente_previa: bool,
    leitura: Leitura<'_>,
    adicionais: &[&[u8]],
) -> ResultadoBancada {
    executar_com_falha_previa(cadastro_incerto, None, somente_previa, leitura, adicionais)
}

fn executar_com_falha_previa(
    cadastro_incerto: Option<usize>,
    falha_previa: Option<FalhaPrevia>,
    somente_previa: bool,
    leitura: Leitura<'_>,
    adicionais: &[&[u8]],
) -> ResultadoBancada {
    executar_bancada(
        cadastro_incerto,
        falha_previa,
        EntradaDeJuntada::Documento {
            previa: somente_previa,
        },
        leitura,
        adicionais,
        None,
        None,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "Bancada E2E reúne proxy TLS, servidor HTTP e processos reais"
)]
fn executar_bancada(
    cadastro_incerto: Option<usize>,
    falha_previa: Option<FalhaPrevia>,
    entrada: EntradaDeJuntada,
    leitura: Leitura<'_>,
    adicionais: &[&[u8]],
    pdf_de_teor: Option<(&[u8], ScratchPdf)>,
    caminho_motor: Option<&Path>,
) -> ResultadoBancada {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let aquecer = matches!(leitura, Leitura::MedirJuntada { aquecida: true });
    let indice = aquecer || matches!(leitura, Leitura::ZipComIndice);
    let origem = pasta.privado("origem", ORIGEM);
    let chave = ["infra", "hash"].join("_");
    let escopo = if indice {
        "&infra_sistema=100000100&infra_unidade_atual=110000001"
    } else {
        ""
    };
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{escopo}&{chave}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let pdf = pasta.0.join("peticao.pdf");
    fs::write(
        &pdf,
        pdf_de_teor.map_or(b"%PDF-1.4\n1 0 obj\n%%EOF\n".as_slice(), |(bytes, _)| bytes),
    )
    .unwrap();
    let outros: Vec<_> = adicionais
        .iter()
        .enumerate()
        .map(|(i, bytes)| {
            let nome = ["segundo.pdf", "terceiro.pdf"][i];
            let caminho = if matches!(leitura, Leitura::ZipSelecao(_) | Leitura::PdfSelecao(_)) {
                let pasta_anexo = pasta.0.join(nome);
                fs::create_dir(&pasta_anexo).unwrap();
                pasta_anexo.join("peticao.pdf")
            } else {
                pasta.0.join(nome)
            };
            fs::write(&caminho, bytes).unwrap();
            caminho
        })
        .collect();

    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let destino = escuta.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let arvore_mista = matches!(falha_previa, Some(FalhaPrevia::ArvoreComInterno));
    let observado = match leitura {
        Leitura::PdfIntegralObservado(pdf) => Some(pdf.to_vec()),
        _ => None,
    };
    let conferir_go = observado.is_some();
    let nup = if conferir_go {
        exportacao::go::NUMERO_GO
    } else {
        NUP
    };
    let servidor = thread::spawn(move || {
        let (mut banco, instalacao) = preparar_banco_com_numero(nup);
        if arvore_mista {
            exportacao::semear_interno(&banco, &instalacao);
        }
        if let Some(pdf) = observado {
            exportacao::go::semear(&mut banco, &instalacao, &pdf);
        }
        while let Some(mut cliente) = aceitar(&escuta, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        pdf_externo::documentos(&banco, &instalacao, CENARIO, "10")
            .unwrap()
            .len()
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let sinal_proxy = Arc::clone(&parar);
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let registro = Arc::clone(&trilha);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut cadastros = 0;
        let mut previas = 0;
        while let Some(mut tcp) = aceitar(&proxy, &sinal_proxy) {
            let (connect, _, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, acao) = pedido(&mut canal);
            if conferir_go {
                exportacao::go::conferir_pedido(&bytes, &metodo, &acao);
            }
            if metodo == "POST" && acao == "procedimento_gerar_pdf" {
                let fim = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
                let pares: Vec<_> = form_urlencoded::parse(&bytes[fim + 4..]).collect();
                let modos: Vec<_> = pares.iter().filter(|(k, _)| k == "rdoTipo").collect();
                if let [(_, modo)] = modos.as_slice()
                    && modo == "A"
                {
                    let selecoes: Vec<_> = pares
                        .iter()
                        .filter(|(k, _)| k == "hdnDocumentosApenas")
                        .collect();
                    let [(_, valor)] = selecoes.as_slice() else {
                        panic!("seleção PDF deve ser única");
                    };
                    let ids: Vec<_> = valor
                        .split('¥')
                        .map(|item| item.split_once('±').unwrap().0)
                        .collect();
                    registro
                        .lock()
                        .unwrap()
                        .push(format!("pdf modo A ids {}", ids.join(",")));
                }
            }
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            let status = std::str::from_utf8(
                &resposta[..resposta.iter().position(|b| *b == b'\r').unwrap()],
            )
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .to_owned();
            if metodo == "POST" && acao == "documento_receber" && status == "200" {
                previas += 1;
                let troca = match falha_previa {
                    Some(FalhaPrevia::LimiteMenor(n)) if n == previas => {
                        Some(("tamanho : 10", "tamanho : 01"))
                    }
                    Some(FalhaPrevia::SemAnexos(n)) if n == previas => {
                        Some(("name='hdnAnexos'", "name='hdnAusent'"))
                    }
                    _ => None,
                };
                if let Some((original, alterado)) = troca {
                    // Mesmo comprimento: preserva o Content-Length da resposta.
                    assert_eq!(original.len(), alterado.len());
                    let texto = String::from_utf8(resposta).unwrap();
                    assert_eq!(texto.matches(original).count(), 1);
                    resposta = texto.replace(original, alterado).into_bytes();
                }
            }
            if matches!(falha_previa, Some(FalhaPrevia::PdfSemOpcaoA))
                && metodo == "GET"
                && acao == "procedimento_gerar_pdf"
                && status == "200"
            {
                let texto = String::from_utf8(resposta).unwrap();
                let original = r#"name="rdoTipo" value="A""#;
                assert_eq!(texto.matches(original).count(), 1);
                resposta = texto
                    .replace(original, r#"name="rdoTipo" value="X""#)
                    .into_bytes();
                registro
                    .lock()
                    .unwrap()
                    .push("pdf opção A ausente projetada".into());
            }
            if matches!(falha_previa, Some(FalhaPrevia::DocumentoFechado))
                && cadastros == 2
                && acao == "procedimento_visualizar"
                && status == "200"
                && exportacao::fechar_segundo_no(&mut resposta)
            {
                registro
                    .lock()
                    .unwrap()
                    .push("arvore mista projetada".into());
            }
            if matches!(falha_previa, Some(FalhaPrevia::ZipMembroAlheio))
                && metodo == "GET"
                && acao == "exibir_arquivo"
                && status == "200"
            {
                bancada_pdf::trocar_membro_zip(&mut resposta);
                registro
                    .lock()
                    .unwrap()
                    .push("zip membro alheio projetado".into());
            }
            registro
                .lock()
                .unwrap()
                .push(format!("{metodo} {acao} {status}"));
            if metodo == "POST" && acao == "documento_receber" && status == "302" {
                cadastros += 1;
                if cadastro_incerto == Some(cadastros) {
                    let texto = String::from_utf8(resposta).unwrap();
                    let (_, resto) = texto.split_once("id_documento=").unwrap();
                    let id: String = resto.chars().take_while(char::is_ascii_digit).collect();
                    assert_ne!(id, "");
                    resposta = texto
                        .replace(&format!("id_documento={id}"), "id_documento=8000000000999")
                        .into_bytes();
                }
            }
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let base_documento = [
        "--json",
        "documento",
        "incluir-externo",
        "--processo",
        NUP,
        "--arquivo",
    ];
    let base_processo = [
        "--json",
        "processo",
        "juntar",
        NUP,
        "--acesso",
        "publico",
        "--arquivo",
    ];
    let (base, modo): (&[&str], &[&str]) = match entrada {
        EntradaDeJuntada::Documento { previa: true } => (&base_documento, &["--consultar-sei"]),
        EntradaDeJuntada::Documento { previa: false } => (&base_documento, &["--confirmar"]),
        EntradaDeJuntada::Processo { previa: true } => (&base_processo, &[]),
        EntradaDeJuntada::Processo { previa: false } => (&base_processo, &["--confirmar"]),
    };
    let pdf_str = pdf.to_str().unwrap();
    let mut incluir = [base, &[pdf_str, "--tipo", "Anexo"], modo].concat();
    if !matches!(leitura, Leitura::ZipSelecao(_) | Leitura::PdfSelecao(_)) {
        for caminho in &outros {
            incluir.extend(["--arquivo", caminho.to_str().unwrap()]);
        }
    }
    let consultar = [
        "--json",
        "processo",
        nup,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    let destino_arquivo = pasta.0.join("saida");
    fs::create_dir(&destino_arquivo).unwrap();
    let destino_str = destino_arquivo.to_str().unwrap();
    let numeros: Vec<_> = if matches!(leitura, Leitura::Pdf) {
        (1..=1 + outros.len())
            .map(|i| format!("{:09}", 50_000_000 + i))
            .collect()
    } else {
        Vec::new()
    };
    let leituras: Vec<_> = numeros
        .iter()
        .map(|numero| {
            [
                "--json",
                "documento",
                numero.as_str(),
                "--processo",
                NUP,
                "--saida",
                destino_str,
                "--sem-cache",
            ]
        })
        .collect();
    let ler_teor_cache = ["--json", "documento", "050000001", "--processo", NUP];
    let ler_teor_sem_cache = [
        "--json",
        "documento",
        "050000001",
        "--processo",
        NUP,
        "--sem-cache",
    ];
    let (formato, nome) = match leitura {
        Leitura::PdfProcesso | Leitura::PdfIntegralObservado(_) | Leitura::PdfSelecao(_) => {
            ("pdf", "processo.pdf")
        }
        _ => ("zip", "processo.zip"),
    };
    let exportado = destino_arquivo.join(nome);
    let exportar = [
        "--json",
        "processo",
        "exportar",
        nup,
        "--formato",
        formato,
        "--saida",
        exportado.to_str().unwrap(),
    ];
    let mut exportar_selecao = exportar.to_vec();
    let mut comandos = if conferir_go {
        vec![]
    } else {
        vec![&incluir[..]]
    };
    let incluir_outros: Vec<_> =
        if matches!(leitura, Leitura::ZipSelecao(_) | Leitura::PdfSelecao(_)) {
            outros
                .iter()
                .map(|caminho| {
                    [base, &[caminho.to_str().unwrap(), "--tipo", "Anexo"], modo].concat()
                })
                .collect()
        } else {
            Vec::new()
        };
    comandos.extend(incluir_outros.iter().map(Vec::as_slice));
    if let Leitura::ZipSelecao(documentos) | Leitura::PdfSelecao(documentos) = leitura {
        for &documento in documentos {
            exportar_selecao.extend(["--documentos", documento]);
        }
    }
    if aquecer {
        comandos.insert(0, &consultar);
    }
    comandos.push(&consultar);
    comandos.extend(leituras.iter().map(<[&str; 8]>::as_slice));
    match leitura {
        Leitura::Zip
        | Leitura::ZipComIndice
        | Leitura::PdfProcesso
        | Leitura::PdfIntegralObservado(_) => comandos.push(&exportar),
        Leitura::ZipSelecao(_) | Leitura::PdfSelecao(_) => comandos.push(&exportar_selecao),
        _ => {}
    }
    if pdf_de_teor.is_some() {
        comandos.extend([ler_teor_sem_cache.as_slice(), ler_teor_cache.as_slice()]);
    }
    let scratch_pdf = pasta.0.join("scratch-pdf");
    if pdf_de_teor.is_some() {
        fs::create_dir(&scratch_pdf).unwrap();
    }
    let orfao = if matches!(pdf_de_teor, Some((_, ScratchPdf::Orfao))) {
        use std::os::unix::fs::MetadataExt;
        use std::time::SystemTime;

        let caminho = scratch_pdf.join(".ies-teor-pdf.cache.pdf.parcial-sentinela");
        let mut arquivo = fs::File::create(&caminho).unwrap();
        arquivo.write_all(b"sentinela").unwrap();
        arquivo
            .set_modified(SystemTime::now() - Duration::from_secs(7200))
            .unwrap();
        let meta = arquivo.metadata().unwrap();
        assert!(meta.modified().unwrap().elapsed().unwrap() > Duration::from_secs(3600));
        assert!(!scratch_pdf.join("ies-teor-pdf.cache.pdf").exists());
        Some((caminho, meta.dev(), meta.ino()))
    } else {
        None
    };
    let saidas: Vec<Output> = comandos
        .iter()
        .map(|args| {
            let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
            comando
                .args(*args)
                .env("IES_URL_CONTROLE_FILE", &controle)
                .env("IES_COOKIE_FILE", &cookie)
                .env("IES_ORIGEM_FILE", &origem)
                .env("SSL_CERT_FILE", &cert)
                .env("https_proxy", format!("http://127.0.0.1:{porta}"))
                .env("HOME", &pasta.0)
                .env_remove("HTTPS_PROXY")
                .env_remove("all_proxy")
                .env_remove("ALL_PROXY")
                .env_remove("NO_PROXY")
                .env_remove("no_proxy")
                .env_remove("IES_CONFIG_FILE")
                .env_remove("IES_CREDENCIAIS_FILE");
            if indice {
                comando
                    .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
                    .env_remove("IES_SEM_INDICE");
            }
            if matches!(leitura, Leitura::MedirJuntada { aquecida: false }) {
                comando.env("IES_SEM_INDICE", "1");
            }
            if pdf_de_teor.is_some() {
                comando
                    .env("TMPDIR", &scratch_pdf)
                    .env("XDG_CACHE_HOME", pasta.0.join("cache"))
                    .env("IES_CACHE_DOCUMENTOS", "1");
            }
            if let Some(caminho) = caminho_motor
                && (*args == ler_teor_cache.as_slice() || *args == ler_teor_sem_cache.as_slice())
            {
                comando.env("PATH", caminho);
            }
            comando.output().unwrap()
        })
        .collect();
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let total = servidor.join().unwrap();
    if let Some((caminho, dispositivo, inode)) = orfao {
        use std::os::unix::fs::MetadataExt;

        let meta = fs::symlink_metadata(&caminho).expect("sentinela antiga preservada");
        assert!(meta.is_file());
        assert_eq!((meta.dev(), meta.ino()), (dispositivo, inode));
        assert_eq!(fs::read(&caminho).unwrap(), b"sentinela");
        fs::remove_file(caminho).unwrap();
    }
    if pdf_de_teor.is_some() {
        assert!(
            fs::read_dir(&scratch_pdf).unwrap().next().is_none(),
            "a leitura do teor não deve deixar arquivos temporários"
        );
    }
    let eventos = trilha.lock().unwrap().clone();
    if matches!(leitura, Leitura::ZipSelecao(_) | Leitura::PdfSelecao(_))
        && saidas.last().is_some_and(|saida| !saida.status.success())
    {
        assert_eq!(fs::read_dir(&destino_arquivo).unwrap().count(), 0);
    }
    let arquivos = match leitura {
        Leitura::Zip
        | Leitura::ZipComIndice
        | Leitura::PdfProcesso
        | Leitura::PdfIntegralObservado(_)
        | Leitura::ZipSelecao(_)
        | Leitura::PdfSelecao(_) => {
            vec![fs::read(exportado).ok()]
        }
        _ => numeros
            .iter()
            .map(|numero| fs::read(destino_arquivo.join(format!("{numero}.pdf"))).ok())
            .collect(),
    };
    (saidas, eventos, total, arquivos)
}

fn json(saida: &Output) -> Value {
    serde_json::from_slice(&saida.stdout).unwrap_or_else(|erro| {
        panic!(
            "saída inválida {erro}: status={:?}, stderr={}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        )
    })
}

#[path = "aies_pdf_externo_cli/singular.rs"]
mod singular;

#[path = "aies_pdf_externo_cli/lote.rs"]
mod lote;

#[path = "aies_pdf_externo_cli/exportacao.rs"]
mod exportacao;

#[path = "aies_pdf_externo_cli/teor.rs"]
mod teor;

#[path = "aies_pdf_externo_cli/reuso_juntada.rs"]
mod reuso_juntada;
