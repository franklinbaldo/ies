//! RED/GREEN da sessão depois da troca (#205): a URL do Controle novo vira
//! a da sessão, o marcador segue a mesma geração com a URL nova, e nenhum
//! link da unidade anterior volta do índice; o Controle novo é colhido com
//! a chave da unidade nova. Arquivos e hashes sintéticos.
use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::{ChaveDoLink, NOME_DO_ARQUIVO, unidade_dos_links};
use crate::sessao_login::geracao_da_sessao;
use crate::tela_html::HtmlServido;
use crate::unidade_trocar::tests_apoio::{
    COOKIE, ID_A, ID_B, ORIGEM, controle, url_controle, url_limpa,
};

fn privado(caminho: &std::path::Path, conteudo: &str) {
    std::fs::write(caminho, conteudo).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn pasta() -> std::path::PathBuf {
    let pasta = std::env::temp_dir().join(format!(
        "ies-trocar-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&pasta).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    pasta
}

#[test]
fn falha_ao_gravar_a_troca_preserva_a_causa_e_invalida_ofertas() {
    let dir = pasta();
    let arquivos = ArquivosDeAcesso {
        url_controle: dir.join("url"),
        cookie: dir.join("cookie"),
        origem: dir.join("origem"),
    };
    let indice = IndiceLocal::em(dir.join(NOME_DO_ARQUIVO));
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let geracao = geracao_da_sessao(COOKIE);
    let chave = ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: ID_A,
        acao: AcaoDoSei::ProcedimentoTrabalhar,
        alvo: "7",
    };
    indice
        .registrar_link(&instalacao, chave, &link_de_trabalho(ID_A))
        .unwrap();
    assert!(indice.link(&instalacao, chave).is_some());
    let novo = ControleLido {
        url: url_limpa(ID_B),
        html: HtmlServido::de_teste(&controle("PR-B", ID_B)),
        mime: "text/html; charset=iso-8859-1".into(),
    };

    let consulta = json!({
        "origem": instalacao.url_base(), "geracao": geracao,
        "pagina": 2, "oferta": {"pagina_seguinte": 2}
    });
    let id = indice
        .guardar_continuacao("perfil", &consulta.to_string())
        .unwrap();
    std::fs::create_dir(&arquivos.url_controle).unwrap();
    let causa = aplicar_troca(&arquivos, &indice, &instalacao, COOKIE, &novo).unwrap_err();
    assert!(matches!(
        &causa,
        crate::sessao_login::ErroLogin::DestinoDaSessaoNaoEhArquivoRegular(
            crate::configuracao::ArquivoPrivado::UrlControle
        )
    ));
    let erro = TrocaFeitaSemRegravarSessao {
        causa,
        depois: "PR-B".into(),
        requisicoes: 5,
    };
    let mensagem = erro.to_string();
    assert!(mensagem.contains("Troca confirmada no SEI para PR-B"));
    assert!(mensagem.contains("Corrija a causa local"));
    assert!(mensagem.contains("ies login --forcar"));
    assert!(mensagem.contains("antes de repetir"));
    assert!(matches!(
        &erro.causa,
        crate::sessao_login::ErroLogin::DestinoDaSessaoNaoEhArquivoRegular(
            crate::configuracao::ArquivoPrivado::UrlControle
        )
    ));
    assert_eq!(indice.link(&instalacao, chave), None);
    let relida: Value =
        serde_json::from_str(&indice.ler_continuacao("perfil", &id).unwrap()).unwrap();
    assert!(relida["oferta"].is_null());
    assert_eq!(relida["pagina"], 2);
    std::fs::remove_dir_all(dir).unwrap();
}

fn link_de_trabalho(id_unidade: &str) -> String {
    format!(
        "{ORIGEM}/controlador.php?acao=procedimento_trabalhar&id_procedimento=7&infra_sistema=100000100&infra_unidade_atual={id_unidade}&infra_hash={}",
        "d".repeat(64)
    )
}

#[test]
fn troca_regrava_sessao_e_nada_da_unidade_anterior_e_reaproveitado() {
    let dir = pasta();
    let arquivos = ArquivosDeAcesso {
        url_controle: dir.join("url"),
        cookie: dir.join("cookie"),
        origem: dir.join("origem"),
    };
    let antiga = url_controle(ID_A);
    privado(&arquivos.url_controle, &format!("{antiga}\n"));
    privado(&arquivos.cookie, COOKIE);
    privado(&arquivos.origem, ORIGEM);
    let geracao = geracao_da_sessao(COOKIE);
    let marcador = json!({"geracao": 3, "instalacao": ORIGEM, "cookie_sha256": geracao,
                          "url_controle_sha256": geracao_da_sessao(&antiga)});
    privado(&dir.join("url.geracao"), &format!("{marcador}\n"));
    let indice = IndiceLocal::em(dir.join(NOME_DO_ARQUIVO));
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let chave = |unidade| ChaveDoLink {
        geracao_sessao: &geracao,
        unidade,
        acao: AcaoDoSei::ProcedimentoTrabalhar,
        alvo: "7",
    };
    indice
        .registrar_link(&instalacao, chave(ID_A), &link_de_trabalho(ID_A))
        .unwrap();
    // Um link de B guardado numa visita anterior a B também não volta.
    indice
        .registrar_link(&instalacao, chave(ID_B), &link_de_trabalho(ID_B))
        .unwrap();
    assert!(indice.link(&instalacao, chave(ID_A)).is_some());
    let novo = ControleLido {
        url: url_limpa(ID_B),
        html: HtmlServido::de_teste(&controle("PR-B", ID_B)),
        mime: "text/html; charset=iso-8859-1".into(),
    };
    assert_eq!(
        aplicar_troca(&arquivos, &indice, &instalacao, COOKIE, &novo,),
        Ok(Some(2))
    );
    let gravada = std::fs::read_to_string(&arquivos.url_controle).unwrap();
    assert_eq!(gravada.trim(), url_limpa(ID_B));
    assert_eq!(unidade_dos_links(gravada.trim()).as_deref(), Ok(ID_B));
    assert_eq!(
        crate::sessao_login::mesma_geracao(&arquivos, &url_limpa(ID_B), COOKIE),
        Ok(true)
    );
    assert_eq!(
        crate::sessao_login::mesma_geracao(&arquivos, &antiga, COOKIE),
        Ok(false)
    );
    let lido: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("url.geracao")).unwrap()).unwrap();
    assert_eq!(lido["geracao"], 3);
    assert_eq!(std::fs::read_to_string(&arquivos.cookie).unwrap(), COOKIE);
    assert_eq!(indice.link(&instalacao, chave(ID_A)), None);
    assert_eq!(indice.link(&instalacao, chave(ID_B)), None);
    // A URL de 192 da sessão nova é lida pelos outros comandos.
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie);
    assert!(referencias.is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sucesso_publica_escopo_da_sessao_e_so_nomes_dos_campos() {
    let unidade = |s: &str, id: &str| UnidadeOferecida {
        sigla: s.into(),
        descricao: format!("Unidade {s}"),
        id_unidade: id.into(),
    };
    let lido = |url: String| ControleLido {
        url,
        html: HtmlServido::de_teste(""),
        mime: String::new(),
    };
    let mut troca = Troca {
        antes: "PR-A".into(),
        pedida: "PR-B".into(),
        escolhida: Some(unidade("PR-B", ID_B)),
        oferecidas: vec![unidade("PR-A", ID_A), unidade("PR-B", ID_B)],
        campos_do_envio: Some(vec!["hdnInfraTipoPagina".into(), "selInfraUnidades".into()]),
        confirmado: true,
        controle_inicial: Some(lido(url_controle(ID_A))),
        controle_novo: Some(lido(url_limpa(ID_B))),
        cookie: crate::transporte::sessao::CookieLido::sintetico(COOKIE),
    };
    let valor = json_de_sucesso(&troca, Some(4), 5);
    assert_eq!(valor["depois"], "PR-B");
    assert_eq!(valor["alterado"], true);
    assert_eq!(valor["escopo"], "sessao_da_conta");
    assert_eq!(valor["links_descartados"], 4);
    assert_eq!(valor["requisicoes"], 5);
    assert_eq!(valor["envio"]["campos"][1], "selInfraUnidades");
    let mut bytes = Vec::new();
    serde_json::to_writer_pretty(&mut bytes, &resultado_troca(&troca, Some(4), 5)).unwrap();
    assert_eq!(
        std::str::from_utf8(&bytes).unwrap(),
        serde_json::to_string_pretty(&valor).unwrap()
    );
    let texto = valor.to_string();
    assert!(!texto.contains("infra_hash") && !texto.contains("https://"));
    assert!(humano(&troca, 5).contains("toda a sessão da conta"));

    // Já na unidade: oferecidas e envio saem da saída (não viram [] nem null).
    troca.escolhida = None;
    troca.campos_do_envio = None;
    troca.controle_novo = None;
    let legado = json_de_sucesso(&troca, None, 2);
    let direto = serde_json::to_value(resultado_troca(&troca, None, 2)).unwrap();
    assert_eq!(direto, legado);
    assert!(direto.get("oferecidas").is_none());
    assert!(direto.get("envio").is_none());
    assert_eq!(direto["depois"], "PR-B");
}

#[test]
fn troca_publica_o_link_da_nova_unidade_para_a_abertura_seguinte() {
    use crate::processo_concluir::{escrita::leitura, tests_apoio as a};
    use crate::processo_obter::{ResolvidoPor, obter_processo};

    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let controle_novo = ControleLido {
        url: a::url_controle(),
        html: HtmlServido::de_teste(&a::controle()),
        mime: "text/html; charset=iso-8859-1".into(),
    };

    for usa_indice in [false, true] {
        let mut ambiente = a::ambiente();
        if !usa_indice {
            ambiente.indice = IndiceLocal::desligado();
        }
        let dir = pasta();
        let arquivos = ArquivosDeAcesso {
            url_controle: dir.join("url"),
            cookie: dir.join("cookie"),
            origem: dir.join("origem"),
        };
        let antiga = url_controle(ID_B);
        privado(&arquivos.url_controle, &antiga);
        privado(&arquivos.cookie, COOKIE);
        privado(&arquivos.origem, ORIGEM);
        let geracao = geracao_da_sessao(COOKIE);
        let chave_antiga = ChaveDoLink {
            geracao_sessao: &geracao,
            unidade: ID_B,
            acao: AcaoDoSei::ProcedimentoTrabalhar,
            alvo: "7",
        };
        if usa_indice {
            ambiente
                .indice
                .registrar_link(&instalacao, chave_antiga, &link_de_trabalho(ID_B))
                .unwrap();
        }
        assert_eq!(
            aplicar_troca(
                &arquivos,
                &ambiente.indice,
                &instalacao,
                COOKIE,
                &controle_novo
            ),
            Ok(usa_indice.then_some(1)),
        );
        assert_eq!(
            std::fs::read_to_string(&arquivos.url_controle)
                .unwrap()
                .trim(),
            controle_novo.url
        );
        assert!(ambiente.indice.link(&instalacao, chave_antiga).is_none());

        let arvore = a::arvore(&[a::UNIDADE], a::vazio());
        let (respostas, trilha_esperada) = if usa_indice {
            let mut trilha = a::pedidos_da_abertura();
            trilha.remove(0);
            (vec![a::ok(a::trabalhar()), a::ok(arvore)], trilha)
        } else {
            (a::abertura(arvore), a::pedidos_da_abertura())
        };
        let (aberto, trilha) = a::rodar_com(&ambiente, respostas, |sessao, nup, indice, rede| {
            let pedido = leitura(nup, Some(a::UNIDADE), false);
            obter_processo(sessao, &pedido, indice, rede).unwrap()
        });
        assert_eq!(aberto.arvore.processo.id, a::ID);
        assert_eq!(aberto.unidade.as_deref(), Some(a::UNIDADE));
        assert_eq!(trilha, trilha_esperada);
        assert_eq!(usize::from(aberto.requisicoes), trilha.len());
        assert_eq!(
            aberto.resolvido_por,
            if usa_indice {
                ResolvidoPor::IndiceTrabalhar
            } else {
                ResolvidoPor::Caixa
            }
        );
        eprintln!(
            "abertura após troca: índice={usa_indice}, requisições={}",
            aberto.requisicoes
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
