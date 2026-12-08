//! Retirada de uma associação pela CLI real, com TLS local e SQLite.
use super::*;
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use std::num::NonZeroU32;

const BLOCO: &str = "007";
const ALVO: &str = "009";
const VIZINHO: &str = "9";

fn estado() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = super::anotar::estado();
    let mut detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .unwrap();
    let processo = detalhe.itens[0].processo.clone();
    detalhe.itens.push(Item {
        processo: processo.clone(),
        documento: Some(VIZINHO.into()),
        tipo: Some("Ofício".into()),
        anotacoes: "Preservar".into(),
    });
    detalhe.total = 2;
    detalhe.faixa = Some((1, 2));
    bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &detalhe).unwrap();
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "900".into(),
            id_procedimento: "123".into(),
            numero_processo: processo,
            numero: VIZINHO.into(),
            tipo: "Ofício".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::MIN,
                usuario: "teste".into(),
                unidade: "GERA".into(),
                modificacao: "01/12/2026".into(),
                html_corpo: "<p>Vizinho sintético.</p>".into(),
            }],
        },
    )
    .unwrap();
    (banco, instalacao)
}

#[test]
fn cli_retira_uma_associacao_e_rele_bloco_preservando_documentos() {
    // Anotação, inspeção do homônimo, prévia/retirada, releitura e segunda retirada.
    const PEDIDOS: usize = 8 + 4 + 3 + 7 + 4 + 7 + 3;
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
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
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let texto = "  Revisão & preservação  ";
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = estado();
        let documentos = ["0900", "900"].map(|id| {
            documento_versoes::ler(&banco, &instalacao, CENARIO, id)
                .unwrap()
                .unwrap()
        });
        let mut esperado = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
            .unwrap()
            .unwrap();
        let mut observacoes = Vec::with_capacity(PEDIDOS);
        for _ in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
            // Guardar os resultados sem interromper o servidor antes do último pedido.
            let docs = ["0900", "900"]
                .map(|id| documento_versoes::ler(&banco, &instalacao, CENARIO, id));
            let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO);
            observacoes.push((docs, detalhe));
        }
        for (pedido, (docs, detalhe)) in observacoes.into_iter().enumerate() {
            for (atual, original) in docs.into_iter().zip(&documentos) {
                assert_eq!(
                    &atual.unwrap().unwrap(),
                    original,
                    "documento alterado no pedido {pedido}"
                );
            }
            // Os três POSTs são conferidos independentemente pelo túnel abaixo.
            // Nenhum GET ou prévia pode mudar a foto completa do bloco.
            match pedido {
                4 => esperado.itens[1].anotacoes = texto.into(),
                18 => {
                    esperado.itens.remove(0);
                    esperado.total = 1;
                    esperado.faixa = Some((1, 1));
                }
                29 => {
                    esperado.itens.clear();
                    esperado.total = 0;
                    esperado.faixa = None;
                }
                _ => {}
            }
            assert_eq!(
                detalhe.unwrap().unwrap(),
                esperado,
                "bloco divergente após pedido {pedido}"
            );
        }
        let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
            .unwrap()
            .unwrap();
        assert_eq!((detalhe.total, detalhe.faixa), (0, None));
        assert!(detalhe.itens.is_empty());
        for (id, numero) in [("0900", ALVO), ("900", VIZINHO)] {
            let doc = documento_versoes::ler(&banco, &instalacao, CENARIO, id)
                .unwrap()
                .unwrap();
            assert_eq!(doc.numero, numero);
            assert_eq!(doc.revisoes.len(), 1);
            let html = if id == "0900" {
                "<p>Documento sintético.</p>"
            } else {
                "<p>Vizinho sintético.</p>"
            };
            assert_eq!(doc.revisoes[0].html_corpo, html);
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);
    let executar_cli = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args(["--json", "--unidade", "GERA", "bloco"])
            .args(args)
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
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap()
    };
    let executar = |documento, confirmar| {
        let mut args = vec!["retirar", BLOCO, "--documento", documento];
        if confirmar {
            args.push("--confirmar");
        }
        executar_cli(&args)
    };
    let resultado = executar_cli(&[
        "anotar",
        BLOCO,
        "--documento",
        VIZINHO,
        "--texto",
        texto,
        "--confirmar",
    ]);
    assert!(
        resultado.status.success(),
        "{}",
        String::from_utf8_lossy(&resultado.stderr)
    );
    let anotacao = json(&resultado);
    assert_eq!(anotacao["documento"], VIZINHO);
    assert_eq!(anotacao["anotacao_anterior"], "Preservar");
    assert_eq!(anotacao["anotacao"], texto);
    assert_eq!(anotacao["alterado"], true);
    assert_eq!(anotacao["requisicoes"], 8);

    // A retirada posterior apagaria a evidência de uma anotação cruzada.
    // Inspecionar 009 enquanto ambos os documentos ainda pertencem ao bloco.
    let resultado = executar_cli(&[
        "anotar",
        BLOCO,
        "--documento",
        ALVO,
        "--texto",
        "Não gravar no homônimo",
    ]);
    assert!(
        resultado.status.success(),
        "{}",
        String::from_utf8_lossy(&resultado.stderr)
    );
    let homonimo = json(&resultado);
    assert_eq!(homonimo["bloco"], BLOCO);
    assert_eq!(homonimo["documento"], ALVO);
    assert_eq!(homonimo["anotacao_anterior"], "Original");
    assert_eq!(homonimo["anotacao"], "Não gravar no homônimo");
    assert_eq!(homonimo["confirmado"], false);
    assert_eq!(homonimo["alterado"], false);
    assert_eq!(homonimo["requisicoes"], 4);

    for (documento, confirmar, total, requisicoes) in [
        (ALVO, false, 2, 3),
        (ALVO, true, 2, 7),
        (VIZINHO, true, 1, 7),
    ] {
        let resultado = executar(documento, confirmar);
        assert!(
            resultado.status.success(),
            "{}",
            String::from_utf8_lossy(&resultado.stderr)
        );
        let saida = json(&resultado);
        assert_eq!(saida["bloco"], BLOCO);
        assert_eq!(saida["documento"], documento);
        assert_eq!(saida["total_anterior"], total);
        assert_eq!(saida["confirmado"], confirmar);
        assert_eq!(saida["retirado"], confirmar);
        assert_eq!(saida["requisicoes"], requisicoes);
        if documento == ALVO && confirmar {
            let resultado = executar_cli(&[
                "anotar",
                BLOCO,
                "--documento",
                VIZINHO,
                "--texto",
                "Não gravar",
            ]);
            assert!(
                resultado.status.success(),
                "{}",
                String::from_utf8_lossy(&resultado.stderr)
            );
            let releitura = json(&resultado);
            assert_eq!(releitura["bloco"], BLOCO);
            assert_eq!(releitura["documento"], VIZINHO);
            assert_eq!(releitura["anotacao_anterior"], texto);
            assert_eq!(releitura["anotacao"], "Não gravar");
            assert_eq!(releitura["confirmado"], false);
            assert_eq!(releitura["alterado"], false);
            assert_eq!(releitura["requisicoes"], 4);
        }
    }
    falha(&executar(ALVO, true), "DocumentoAusenteNoBloco");
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, p)| p.starts_with("POST "))
        .collect();
    assert!(
        matches!(posts.as_slice(), [(4, anotacao), (18, primeiro), (29, segundo)]
        if anotacao.contains("acao=rel_bloco_protocolo_alterar")
            && primeiro.contains("acao=rel_bloco_protocolo_excluir")
            && segundo.contains("acao=rel_bloco_protocolo_excluir"))
    );
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("acao_origem=rel_bloco_protocolo_excluir"))
    );
}
