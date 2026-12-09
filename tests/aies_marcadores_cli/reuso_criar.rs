//! Cold/warm marker creation through the CLI and a local HTTPS proxy.
use super::*;

fn formulario() -> String {
    format!(
        "<a id='lnkInfraUnidade'>TESTE</a>\
         <form id='frmMarcadorCadastro' method='post' action='controlador.php?acao=marcador_cadastrar&amp;infra_hash={}'>\
         <input name='txtNome'><textarea name='txaDescricao'></textarea>\
         <input type='hidden' name='hdnStaIcone'><select name='selStaIcone'>\
         <option value='0'>Preto</option></select><button name='sbmCadastrarMarcador' type='submit'>Salvar</button></form>",
        "c".repeat(64)
    )
}

#[test]
fn previa_criar_marcador_reusa_oferta_quente_sem_perder_catalogo() {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut pedidos = Vec::new();
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (_, evento) = pedido_http(&mut canal);
            let html = match evento.as_str() {
                "GET procedimento_controlar" => catalogo_unidade::controle(),
                "GET marcador_listar" => catalogo_unidade::catalogo(Some("TESTE"), "1 registro"),
                "GET marcador_cadastrar" => formulario(),
                _ => panic!("pedido inesperado: {evento}"),
            };
            pedidos.push(evento);
            write!(
                canal,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
                html.len()
            )
            .unwrap();
            canal.flush().unwrap();
        }
        pedidos
    });
    let arquivos = [
        controle.as_path(),
        cookie.as_path(),
        origem.as_path(),
        cert.as_path(),
    ];
    let argumentos = [
        "--json",
        "--unidade",
        "TESTE",
        "marcador",
        "criar",
        "--nome",
        "Novo",
        "--cor",
        "Preto",
        "--descricao",
        "Conferência",
    ];
    let fria = executar_cli(&pasta, arquivos, porta, &argumentos);
    let quente = executar_cli(&pasta, arquivos, porta, &argumentos);
    parar.store(true, Ordering::SeqCst);
    let pedidos = tunel.join().unwrap();

    assert_eq!(fria.status.code(), Some(0), "{:?}", fria.stderr);
    assert_eq!(quente.status.code(), Some(0), "{:?}", quente.stderr);
    let mut fria: serde_json::Value = serde_json::from_slice(&fria.stdout).unwrap();
    let mut quente: serde_json::Value = serde_json::from_slice(&quente.stdout).unwrap();
    assert_eq!(fria["requisicoes"], 3);
    assert_eq!(quente["requisicoes"], 2);
    fria.as_object_mut().unwrap().remove("requisicoes");
    quente.as_object_mut().unwrap().remove("requisicoes");
    assert_eq!(fria, quente);
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET marcador_listar",
            "GET marcador_cadastrar",
            "GET marcador_listar",
            "GET marcador_cadastrar",
        ]
    );
}
