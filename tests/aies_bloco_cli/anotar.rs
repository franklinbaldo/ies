//! Prévia e confirmação de anotação pelo binário, TLS local, anti-IES e SQLite.
use super::*;
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use std::num::NonZeroU32;

const BLOCO: &str = "007";
const NUP: &str = "00001.000001/2026-01";
const DOC: &str = "009";
const TEXTO: &str = "  Revisão & cadastro\nPróxima ação  ";

pub(super) fn estado() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("GERA").unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO.into(),
                estado: "Gerado".into(),
                descricao: "Alvo".into(),
            }],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            tipo: Tipo::Assinatura,
            numero: BLOCO.into(),
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: NUP.into(),
                documento: Some(DOC.into()),
                tipo: Some("Ofício".into()),
                anotacoes: "Original".into(),
            }],
        },
    )
    .unwrap();
    for sql in [
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES (?1,?2,'assinatura',?3,'teste')",
        "INSERT INTO sim_bloco_geradora_sintetica VALUES (?1,?2,'assinatura',?3,'GERA')",
    ] {
        banco.execute(sql, [ORIGEM, CENARIO, BLOCO]).unwrap();
    }
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "0900".into(),
            id_procedimento: "123".into(),
            numero_processo: NUP.into(),
            numero: DOC.into(),
            tipo: "Ofício".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::MIN,
                usuario: "teste".into(),
                unidade: "GERA".into(),
                modificacao: "01/12/2026".into(),
                html_corpo: "<p>Documento sintético.</p>".into(),
            }],
        },
    )
    .unwrap();
    (banco, instalacao)
}

#[test]
fn cli_anota_e_limpa_com_releitura_sem_seguir_o_modal() {
    const PEDIDOS: usize = 4 + 8 + 8;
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
        assert_eq!(detalhe.itens[0].documento.as_deref(), Some(DOC));
        assert!(detalhe.itens[0].anotacoes.is_empty());
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);
    let executar = |texto, confirmar| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args([
            "--json",
            "--unidade",
            "GERA",
            "bloco",
            "anotar",
            BLOCO,
            "--documento",
            DOC,
            "--texto",
            texto,
        ]);
        if confirmar {
            cmd.arg("--confirmar");
        }
        let saida = cmd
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
            .unwrap();
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        json(&saida)
    };
    for (antes, depois, confirmar, requisicoes) in [
        ("Original", TEXTO, false, 4),
        ("Original", TEXTO, true, 8),
        (TEXTO, "", true, 8),
    ] {
        let saida = executar(depois, confirmar);
        assert_eq!(saida["bloco"], BLOCO);
        assert_eq!(saida["documento"], DOC);
        assert_eq!(saida["anotacao_anterior"], antes);
        assert_eq!(saida["anotacao"], depois);
        assert_eq!(saida["confirmado"], confirmar);
        assert_eq!(saida["alterado"], confirmar);
        assert_eq!(saida["requisicoes"], requisicoes);
    }
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    assert!(pedidos.iter().all(|p| !p.contains("seiRandom")));
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, p)| p.starts_with("POST "))
        .collect();
    assert!(
        matches!(posts.as_slice(), [(8, primeiro), (16, segundo)] if primeiro.contains("acao=rel_bloco_protocolo_alterar") && segundo.contains("acao=rel_bloco_protocolo_alterar"))
    );
}
