//! Execução CLI/TLS e anti-IES compartilhada pelos testes de bloco.
use super::{
    CENARIO, Command, Connection, ControleResumido, Instalacao, Linha, ORIGEM, Output, Pasta,
    TabelaObservada, TcpListener, UnidadeExibida, aceitar, argumentos, atender_http,
    banco_cassettes, certificado, criar, iniciar_tunel, registrar_blocos, thread,
};

#[derive(Clone, Copy)]
pub(super) enum Cenario {
    Lista,
    ListaCompleta,
    Interno,
    Detalhe,
    Ausente,
    Previa,
    Confirmar,
    RecusarParcial,
    DevolverPrevia,
    DevolverGerado,
    DevolverConfirmar,
    DevolverUltimo,
    DevolverSemVinculo,
}

impl Cenario {
    fn numero(self) -> Option<&'static str> {
        match self {
            Self::Detalhe => Some("2195"),
            Self::Ausente => Some("9999"),
            _ => None,
        }
    }

    fn previa(self) -> bool {
        matches!(self, Self::Previa | Self::Confirmar | Self::RecusarParcial)
    }

    fn devolucao(self) -> bool {
        matches!(
            self,
            Self::DevolverPrevia
                | Self::DevolverGerado
                | Self::DevolverConfirmar
                | Self::DevolverUltimo
                | Self::DevolverSemVinculo
        )
    }

    fn devolver_gravar(self) -> bool {
        matches!(self, Self::DevolverConfirmar | Self::DevolverUltimo)
    }
}

pub(super) fn executar_fluxo(cenario: Cenario) -> (Output, Vec<String>) {
    executar_fluxo_modo(cenario, true)
}

pub(super) fn executar_fluxo_modo(cenario: Cenario, json: bool) -> (Output, Vec<String>) {
    executar(cenario, json, false)
}

pub(super) fn executar_devolucao_aquecida(cenario: Cenario) -> (Output, Vec<String>) {
    assert!(matches!(
        cenario,
        Cenario::DevolverPrevia | Cenario::DevolverConfirmar
    ));
    executar(cenario, true, true)
}

fn executar(cenario: Cenario, json: bool, aquecer: bool) -> (Output, Vec<String>) {
    executar_com_escopo(cenario, json, aquecer, aquecer)
}

pub(super) fn executar_criar_com_escopo(aquecer: bool) -> (Output, Vec<String>) {
    executar_com_escopo(Cenario::Confirmar, true, aquecer, true)
}

fn executar_com_escopo(
    cenario: Cenario,
    json: bool,
    aquecer: bool,
    escopada: bool,
) -> (Output, Vec<String>) {
    let interno = matches!(cenario, Cenario::Interno);
    let detalhe = matches!(cenario, Cenario::Detalhe);
    let previa = cenario.previa();
    let devolver_gravar = cenario.devolver_gravar();
    let completa =
        matches!(cenario, Cenario::ListaCompleta | Cenario::Confirmar) || devolver_gravar;
    let confirmar = matches!(
        cenario,
        Cenario::Confirmar | Cenario::RecusarParcial | Cenario::DevolverSemVinculo
    ) || devolver_gravar;
    let gravar = matches!(cenario, Cenario::Confirmar);
    let esperados = if escopada && gravar {
        if aquecer { 4 } else { 5 }
    } else if devolver_gravar {
        7
    } else if gravar {
        6
    } else if interno || detalhe || previa {
        3
    } else {
        2
    };
    let pasta = Pasta::nova();
    let contexto = if escopada {
        "&infra_sistema=100000100&infra_unidade_atual=110000001"
    } else {
        ""
    };
    let pedidos_do_aquecimento = if aquecer { 2 } else { 0 };
    let pedidos_da_operacao = match (aquecer, devolver_gravar, escopada && gravar) {
        (true, true, _) => 5,
        (true, false, true) => 4,
        (true, false, false) => 1,
        (false, _, _) => esperados,
    };
    let pedidos_totais = pedidos_do_aquecimento + pedidos_da_operacao;
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{contexto}&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");

    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || atender_simulador(&servidor, cenario, pedidos_totais));

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, pedidos_totais);

    let mut argumentos = if cenario.devolucao() {
        vec!["--json", "--unidade", "TESTE", "bloco", "devolver", "2195"]
    } else {
        argumentos(interno, cenario.numero(), previa)
    };
    if !json {
        argumentos.retain(|arg| *arg != "--json");
    }
    if confirmar {
        argumentos.push("--confirmar");
    }
    let rodar = |args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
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
            .env_remove("IES_INDICE_FILE")
            .env_remove("IES_SEM_INDICE");
        if aquecer {
            comando.env(
                "IES_INDICE_FILE",
                pasta.0.join("indice").join("ies.sqlite3"),
            );
        } else {
            comando.env("IES_SEM_INDICE", "1");
        }
        comando.output().expect("binário ies")
    };
    if aquecer {
        let preparada = rodar(&[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
        ]);
        assert!(
            preparada.status.success(),
            "{}",
            String::from_utf8_lossy(&preparada.stderr)
        );
    }
    let saida = rodar(&argumentos);
    if previa && (!confirmar || completa) {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mut pedidos = tunel.join().expect("GET HTTPS");
    simulador.join().expect("GET anti-IES");
    if aquecer {
        conferir_pedidos(
            &pedidos[..pedidos_do_aquecimento],
            Cenario::Lista,
            pedidos_do_aquecimento,
        );
        pedidos = pedidos.split_off(pedidos_do_aquecimento);
        assert_eq!(pedidos.len(), pedidos_da_operacao);
    } else if escopada && gravar {
        assert_eq!(pedidos.len(), esperados);
        assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
        assert!(pedidos[0].contains("acao=procedimento_controlar"));
        assert!(
            pedidos
                .last()
                .unwrap()
                .contains("acao=bloco_assinatura_listar")
        );
    } else {
        conferir_pedidos(&pedidos, cenario, esperados);
    }
    (saida, pedidos)
}

fn atender_simulador(servidor: &TcpListener, cenario: Cenario, esperados: usize) {
    let interno = matches!(cenario, Cenario::Interno);
    let detalhe = matches!(cenario, Cenario::Detalhe);
    let previa = cenario.previa();
    let devolver_gravar = cenario.devolver_gravar();
    let completa =
        matches!(cenario, Cenario::ListaCompleta | Cenario::Confirmar) || devolver_gravar;
    let gravar = matches!(cenario, Cenario::Confirmar);
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    registrar_blocos(
        &mut banco,
        &instalacao,
        interno,
        detalhe || devolver_gravar,
        completa,
    );
    if devolver_gravar {
        super::devolver::preparar_multiunidade(
            &mut banco,
            &instalacao,
            matches!(cenario, Cenario::DevolverUltimo),
        );
    } else if matches!(
        cenario,
        Cenario::DevolverPrevia | Cenario::DevolverSemVinculo
    ) {
        assert_eq!(
            banco.execute(
                "UPDATE sim_bloco_linha SET estado='Recebido' WHERE origem=?1 AND cenario=?2 AND tipo='assinatura' AND numero='2195'",
                rusqlite::params![ORIGEM, CENARIO],
            ).unwrap(),
            1
        );
    }
    let membros_antes = devolver_gravar.then(|| {
        super::bloco_detalhe::ler(
            &banco,
            &instalacao,
            CENARIO,
            super::Tipo::Assinatura,
            "2195",
        )
        .unwrap()
        .unwrap()
    });
    let antes = banco.total_changes();
    for _ in 0..esperados {
        let mut fluxo = aceitar(servidor);
        atender_http(&mut fluxo, Some((&banco, &instalacao, CENARIO))).unwrap();
    }
    if devolver_gravar {
        super::devolver::conferir_multiunidade(
            &banco,
            &instalacao,
            matches!(cenario, Cenario::DevolverUltimo),
            membros_antes.as_ref().unwrap(),
        );
    } else if gravar {
        criar::conferir_sqlite(&banco);
    } else if previa || cenario.devolucao() {
        assert_eq!(banco.total_changes(), antes);
    }
}

fn conferir_pedidos(pedidos: &[String], cenario: Cenario, esperados: usize) {
    let interno = matches!(cenario, Cenario::Interno);
    let detalhe = matches!(cenario, Cenario::Detalhe);
    let previa = cenario.previa();
    let gravar = matches!(cenario, Cenario::Confirmar);
    let devolver_gravar = cenario.devolver_gravar();
    assert_eq!(pedidos.len(), esperados);
    assert_eq!(
        pedidos.iter().filter(|p| p.starts_with("GET ")).count(),
        if devolver_gravar {
            6
        } else if gravar {
            5
        } else if detalhe || previa {
            3
        } else {
            2
        }
    );
    assert_eq!(
        pedidos.iter().filter(|p| p.starts_with("POST ")).count(),
        usize::from(interno || gravar || devolver_gravar)
    );
    assert!(pedidos[0].contains("acao=procedimento_controlar"));
    assert!(pedidos[1].contains(if interno {
        "acao=bloco_interno_listar"
    } else {
        "acao=bloco_assinatura_listar"
    }));
    if interno {
        assert!(pedidos[2].contains("acao=bloco_interno_listar"));
    }
    if previa {
        assert!(pedidos[2].contains("acao=bloco_assinatura_cadastrar"));
    }
    if detalhe {
        assert!(pedidos[2].contains("acao=rel_bloco_protocolo_listar"));
        assert!(pedidos[2].contains("id_bloco=2195"));
    }
}
