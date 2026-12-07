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
    const PEDIDOS: usize = 3 + 7 + 7 + 3;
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
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = estado();
        for _ in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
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
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);
    let executar = |documento, confirmar| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args([
            "--json",
            "--unidade",
            "GERA",
            "bloco",
            "retirar",
            BLOCO,
            "--documento",
            documento,
        ]);
        if confirmar {
            cmd.arg("--confirmar");
        }
        cmd.env("IES_URL_CONTROLE_FILE", &controle)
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
    }
    falha(&executar(ALVO, true), "DocumentoAusenteNoBloco");
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, p)| p.starts_with("POST "))
        .collect();
    assert!(matches!(posts.as_slice(), [(6, primeiro), (13, segundo)]
        if primeiro.contains("acao=rel_bloco_protocolo_excluir") && segundo.contains("acao=rel_bloco_protocolo_excluir")));
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("acao_origem=rel_bloco_protocolo_excluir"))
    );
}
