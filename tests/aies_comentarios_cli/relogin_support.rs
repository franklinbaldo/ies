use super::*;

pub(super) struct TunelEstado {
    pub(super) post_realizado: bool,
    pub(super) leitura_interrompida: bool,
    pub(super) relogin_fase: u8,
}

pub(super) struct SinaisDoTunel<'a> {
    pub(super) expirar_sessao: &'a AtomicBool,
    pub(super) recusar_oferta: &'a AtomicBool,
    pub(super) oferecer_processo_no_controle: &'a AtomicBool,
}

const TELA_LOGIN: &str = "<!doctype html><html><head><script>document.getElementById('hdnAcao').value = acao;</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input name='txtUsuario'><input name='pwdSenha'><select name='selOrgao'><option value='TESTE'>TESTE</option></select><input type='hidden' name='hdnAcao' value='1'><button type='submit' name='Acessar'>Acessar</button></form></body></html>";

pub(super) fn atender_conexao_tunel(
    mut tcp: TcpStream,
    tls: &TlsAcceptor,
    backend_addr: std::net::SocketAddr,
    vistos: &Mutex<Vec<String>>,
    modo: Modo,
    sinais: &SinaisDoTunel<'_>,
    estado: &mut TunelEstado,
) {
    let (connect, _) = pedido_http(&mut tcp);
    assert!(connect.starts_with(b"CONNECT "));
    tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .unwrap();
    let mut canal = tls.accept(tcp).unwrap();
    let (req, evento) = pedido_http(&mut canal);
    let texto_req = std::str::from_utf8(&req).unwrap();
    let path = texto_req
        .lines()
        .next()
        .and_then(|linha| linha.split_whitespace().nth(1))
        .unwrap_or_default();
    let cookie_b = texto_req.lines().any(|linha| {
        linha.to_ascii_lowercase().starts_with("cookie:") && linha.contains("COOKIE_B")
    });
    let mut destino = TcpStream::connect(backend_addr).unwrap();
    destino.write_all(&req).unwrap();
    destino.shutdown(Shutdown::Write).unwrap();
    let mut resposta = Vec::new();
    destino.read_to_end(&mut resposta).unwrap();
    let url_a = estado.relogin_fase > 0 && path.contains(&"a".repeat(64));
    let recusar =
        evento == "GET comentario_listar" && sinais.recusar_oferta.swap(false, Ordering::SeqCst);
    let evento_registrado = if recusar {
        format!("{evento} 404")
    } else if url_a || (estado.relogin_fase >= 5 && !cookie_b) {
        format!("{evento} sessão A")
    } else {
        evento.clone()
    };
    vistos.lock().unwrap().push(evento_registrado);

    if estado.relogin_fase == 0
        && evento == "GET procedimento_controlar"
        && sinais.expirar_sessao.load(Ordering::SeqCst)
    {
        responder_html(&mut canal, TELA_LOGIN);
        estado.relogin_fase = 1;
    } else if estado.relogin_fase == 1 && path == "/" {
        responder_html(&mut canal, TELA_LOGIN);
        estado.relogin_fase = 2;
    } else if estado.relogin_fase == 2 && path.starts_with("/sip/login.php") {
        canal.write_all(b"HTTP/1.1 302 Found\r\nLocation: /sei/inicializar.php\r\nSet-Cookie: PHPSESSID=COOKIE_B; Path=/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        estado.relogin_fase = 3;
    } else if estado.relogin_fase == 3 && path.starts_with("/sei/inicializar.php") {
        canal.write_all(format!("HTTP/1.1 302 Found\r\nLocation: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", "b".repeat(64)).as_bytes()).unwrap();
        estado.relogin_fase = 4;
    } else if estado.relogin_fase == 4
        && path.starts_with("/sei/controlador.php?acao=procedimento_controlar")
        && cookie_b
    {
        let linha = if sinais.oferecer_processo_no_controle.load(Ordering::SeqCst) {
            "<tr id='P10'><td><a class='processoNaoVisualizado' href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_controlar&amp;acao_retorno=procedimento_controlar&amp;id_procedimento=10&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'>00001.000001/2026-01</a></td></tr>"
        } else {
            ""
        };
        let total = if linha.is_empty() { "0" } else { "1" };
        let controle = format!(
            "<html><body><a id='lnkInfraUnidade' href='#'>TESTE</a><a id='lnkControleProcessos' onclick=\"location.href='/sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}'\"></a><table id='tblProcessosRecebidos'><caption>{total} registros:</caption>{linha}</table><table id='tblProcessosGerados'><caption>0 registros:</caption></table></body></html>",
            "b".repeat(64)
        );
        responder_html(&mut canal, &controle);
        estado.relogin_fase = 5;
    } else if estado.relogin_fase == 5 && !cookie_b {
        canal
            .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
    } else if estado.relogin_fase == 5 && cookie_b {
        canal.write_all(&resposta).unwrap();
    } else if matches!(modo, Modo::NaoConfirmado)
        && estado.post_realizado
        && !estado.leitura_interrompida
        && evento == "GET comentario_listar"
    {
        estado.leitura_interrompida = true;
        canal.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    } else if recusar {
        canal
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
    } else {
        canal.write_all(&resposta).unwrap();
    }
    if evento == "POST comentario_cadastrar" {
        estado.post_realizado = true;
    }
    canal.flush().unwrap();
}

fn responder_html(canal: &mut impl Write, html: &str) {
    write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html).unwrap();
}
