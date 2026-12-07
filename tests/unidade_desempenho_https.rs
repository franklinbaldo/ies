//! O binário consulta desempenho via HTTPS no loopback.
#![cfg(unix)]

use native_tls::TlsAcceptor;
use std::io::Write;
use std::net::TcpListener;
use std::process::Command;

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

const ORIGEM: &str = "https://sei.test/sei";
const ACAO: &str = "gerar_estatisticas_desempenho_processos";

fn link(acao: &str) -> String {
    format!("controlador.php?acao={acao}&infra_hash={}", "a".repeat(64))
}

fn criterio(concluidos: bool) -> &'static str {
    if concluidos { " checked" } else { "" }
}

fn formulario(de: &str, ate: &str, concluidos: bool, conteudo: &str) -> String {
    format!(
        "<form id='frmEstatisticasDesempenho' method='post' action='{}'>
         <input type='hidden' name='hdnInfraTipoPagina' value='1'>
         <button type='submit' name='sbmPesquisar' value='Pesquisar'>Pesquisar</button>
         <select name='selOrgao'><option value=''>Todos</option></select>
         <input type='text' name='txtTipoProcedimento'>
         <input type='hidden' name='hdnIdTipoProcedimento' value=''>
         <input type='hidden' name='hdnTiposProcedimento' value=''>
         <input type='text' id='txtPeriodoDe' name='txtPeriodoDe' value='{de}'>
         <input type='text' id='txtPeriodoA' name='txtPeriodoA' value='{ate}'>
         <input type='checkbox' id='chkSinConcluidos' name='chkSinConcluidos'{}>
         <input type='hidden' name='hdnInfraSelecoes' value='Infra'>
         {conteudo}</form>",
        link(ACAO),
        criterio(concluidos)
    )
}

#[test]
fn desempenho_binario_envia_periodo_e_concluidos_e_le_resultado() {
    let pasta = fixture_tls::Pasta::nova();
    let (cert, identidade_tls) = fixture_tls::identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!("{ORIGEM}/{}", link("procedimento_controlar")),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let servidor = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let controle_html = format!(
            "<a id='lnkInfraUnidade'>PPI</a><a href='{}'>Desempenho</a>",
            link(ACAO)
        );
        let tabela = "<table summary='Tabela de Desempenho de processos no período'>
            <tr><th>Tipo</th><th>Quantidade</th><th>Tempo Médio</th></tr>
            <tr><td>Atendimento</td><td>1.234</td><td>1d 3h</td></tr></table>";
        let roteiro = [
            ("GET", "procedimento_controlar", "", controle_html),
            ("GET", ACAO, "", formulario("", "", false, "")),
            (
                "POST",
                ACAO,
                concat!(
                    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&selOrgao=&txtTipoProcedimento=",
                    "&hdnIdTipoProcedimento=&hdnTiposProcedimento=&txtPeriodoDe=01%2F02%2F2024",
                    "&txtPeriodoA=29%2F02%2F2024&chkSinConcluidos=on&hdnInfraSelecoes=Infra"
                ),
                formulario("01/02/2024", "29/02/2024", true, tabela),
            ),
        ];
        for (verbo, operacao, corpo, pagina) in roteiro {
            let limite = std::time::Instant::now() + std::time::Duration::from_secs(5);
            let mut tcp = loop {
                match escuta.accept() {
                    Ok((tcp, _)) => break tcp,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && std::time::Instant::now() < limite =>
                    {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(e) => panic!("accept: {e}"),
                }
            };
            tcp.set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            tcp.set_write_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let (connect, _, _) = bancada::pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), (verbo, operacao));
            let pedido = std::str::from_utf8(&bytes).unwrap();
            assert_eq!(pedido.split_once("\r\n\r\n").unwrap().1, corpo);
            write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{pagina}", pagina.len()).unwrap();
            canal.flush().unwrap();
        }
    });
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "--json",
            "unidade",
            "desempenho",
            "--de",
            "2024-02-01",
            "--ate",
            "29/02/2024",
            "--concluidos",
        ])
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
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    servidor.join().unwrap();
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(
        valor,
        serde_json::json!({
            "unidade": "PPI", "de": "01/02/2024", "ate": "29/02/2024", "concluidos": true,
            "total": 1, "itens": [{"tipo": "Atendimento", "quantidade": 1234, "tempo_medio": "1d 3h"}]
        })
    );
}
