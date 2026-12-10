//! #60 BDD-60-05/06: testes CLI documentais contra anti-IES e SQLite.
//! Suporte TLS e estado efemero em `support/documento_interprocessos.rs`.
#![cfg(unix)]
#[path = "support/documento_interprocessos.rs"]
mod apoio;
#[path = "support/falha.rs"]
mod falha_cli;
#[path = "support/falha_por.rs"]
mod falha_por_cli;
use apoio::{
    DOC_A, DOC_B, NUP_A, NUP_B, executar, executar_cancelado, executar_numero_repetido,
    executar_revogado_ao_visualizar, executar_sem_src, json,
};

#[test]
fn bdd_60_06_lote_interprocessos_preserva_identidades_e_conteudos() {
    let (saida, trilha) = executar(true, &["--json", "documento", DOC_A, DOC_B, "--sem-cache"]);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    let documentos = valor["documentos"].as_array().expect("lista de documentos");
    assert_eq!(documentos.len(), 2, "{valor}");
    for (doc, numero, nup, exclusivo, alheio) in [
        (
            &documentos[0],
            DOC_A,
            NUP_A,
            "primeiro processo",
            "segundo processo",
        ),
        (
            &documentos[1],
            DOC_B,
            NUP_B,
            "segundo processo",
            "primeiro processo",
        ),
    ] {
        assert_eq!(doc["numero"], numero);
        assert_eq!(doc["processo"]["nup"], nup);
        assert!(doc["texto"].as_str().unwrap().contains(exclusivo), "{doc}");
        assert!(!doc["texto"].as_str().unwrap().contains(alheio), "{doc}");
    }
    assert_eq!(valor["requisicoes"].as_u64(), Some(trilha.len() as u64));
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "não há escrita, apenas navegação permitida: {trilha:?}"
    );
}

#[test]
fn bdd_60_06_lote_nao_aceita_documento_sem_identidade_comprovada() {
    let (saida, trilha) = executar(false, &["--json", "documento", DOC_A, DOC_B, "--sem-cache"]);
    assert_ne!(
        saida.status.code(),
        Some(0),
        "não pode usar o conteúdo de A como B"
    );
    falha_por_cli::falha_por(&saida, "Documento", "Processo");
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "a falha não autoriza escrita: {trilha:?}"
    );
}

#[test]
fn bdd_60_05_cli_recusa_documento_de_outro_processo() {
    let (saida, trilha) = executar(
        true,
        &[
            "--json",
            "documento",
            DOC_B,
            "--processo",
            NUP_A,
            "--sem-cache",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(1),
        "recusa de identidade, não falha genérica de sessão: stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    falha_por_cli::falha_por(&saida, "Documento", "NumeroSeiAusenteDaArvoreDoProcesso");
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "a recusa não autoriza escrita: {trilha:?}"
    );
}

#[test]
fn pesquisa_rapida_de_documento_confere_id_antes_de_servir_conteudo() {
    let (saida, trilha) = executar(true, &["--json", "documento", DOC_A, "--sem-cache"]);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    let docs = valor["documentos"].as_array().expect("lote de documentos");
    assert_eq!(docs.len(), 1, "{valor}");
    assert_eq!(docs[0]["numero"], DOC_A);
    assert_eq!(docs[0]["processo"]["nup"], NUP_A);
    assert!(
        docs[0]["texto"]
            .as_str()
            .unwrap()
            .contains("primeiro processo")
    );
    assert_eq!(valor["requisicoes"].as_u64(), Some(trilha.len() as u64));
    assert!(
        trilha.iter().any(|p| p == "POST protocolo_pesquisa_rapida"),
        "exercitar pesquisa por número, não o cache: {trilha:?}"
    );
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "somente navegação de leitura: {trilha:?}"
    );
}

#[test]
fn bdd_60_04_cli_recusa_propriedades_sem_link_na_barra() {
    // No mesmo SQLite do processo A, a barra não oferece cadastro.
    // Pedido com --com-propriedades: o cadastro não publicado é recusa tipada,
    // sem JSON com null e sem GET de cadastro.
    let (saida, trilha) = executar(
        true,
        &[
            "--json",
            "documento",
            DOC_A,
            "--processo",
            NUP_A,
            "--com-propriedades",
            "--sem-cache",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(1),
        "deve recusar o cadastro não publicado: stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    falha_por_cli::falha_por(&saida, "Documento", "PropriedadesNaoPublicadasNaBarra");
    assert!(
        !trilha
            .iter()
            .any(|p| p.contains("documento_alterar") || p.contains("documento_consultar")),
        "sem link publicado, nenhum GET de cadastro: {trilha:?}"
    );
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "a recusa não escreve: {trilha:?}"
    );
}

#[test]
fn bdd_60_05_documento_sem_src_recusa_e_oculta_somente_quando_solicitado() {
    // Dado um documento existente na árvore de NUP_A sem src publicado,
    // quando leio esse número sem opção de ocultação, então a CLI recusa
    // a ausência observada e não usa o corpo legível de DOC_A.
    const SEM_SRC: &str = "1000001";
    let (saida, trilha) = executar_sem_src(&[
        "--json",
        "documento",
        SEM_SRC,
        "--processo",
        NUP_A,
        "--sem-cache",
    ]);
    assert_eq!(
        saida.status.code(),
        Some(1),
        "deve recusar o conteúdo não publicado: stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    falha_por_cli::falha_por(&saida, "Documento", "ConteudoNaoPublicadoNaArvore");
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "a recusa não provoca escrita: {trilha:?}"
    );

    // Com --ocultar-inacessiveis, o mesmo SQLite tem uma leitura válida.
    // Só o documento com src comprovado é apresentado, sem fallback.
    let (saida, trilha) = executar_sem_src(&[
        "--json",
        "documento",
        DOC_A,
        SEM_SRC,
        "--processo",
        NUP_A,
        "--ocultar-inacessiveis",
        "--sem-cache",
    ]);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    let documentos = valor["documentos"].as_array().expect("lista");
    assert_eq!(documentos.len(), 1, "{valor}");
    assert_eq!(documentos[0]["numero"], DOC_A);
    assert_eq!(documentos[0]["processo"]["nup"], NUP_A);
    assert_eq!(valor["documentos_omitidos"], 1, "{valor}");
    assert_eq!(valor["requisicoes"].as_u64(), Some(trilha.len() as u64));
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "somente leitura no transporte: {trilha:?}"
    );
}

// BDD-60-05: cancelar no SQLite deve retirar a oferta de conteúdo
// da árvore sem permitir que --ocultar-inacessiveis masque cancelamento.
#[test]
fn bdd_60_05_cli_cancelado_nao_reaproveita_corpo_nem_e_ocultado() {
    for ocultar in [false, true] {
        let mut args = vec![
            "--json",
            "documento",
            DOC_A,
            "--processo",
            NUP_A,
            "--sem-cache",
        ];
        if ocultar {
            args.push("--ocultar-inacessiveis");
        }
        let (saida, trilha) = executar_cancelado(&args);
        assert_eq!(
            saida.status.code(),
            Some(1),
            "cancelamento não é documento legível nem omissão: stderr={} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        falha_por_cli::falha_por(&saida, "Documento", "DocumentoCancelado");
        assert!(
            !trilha
                .iter()
                .any(|pedido| pedido == "GET documento_visualizar"),
            "sem link não se requisita conteúdo cancelado: {trilha:?}"
        );
        assert!(
            trilha
                .iter()
                .all(|pedido| pedido.starts_with("GET ")
                    || pedido == "POST protocolo_pesquisa_rapida"),
            "sem POST mutador ou retry: {trilha:?}"
        );
    }
}

// BDD-60-01: o contexto NUP explícito deve selecionar o nó e o conteúdo
// do mesmo documento. O teste executa o binário real via TLS/anti-IES/SQLite,
// não apenas o parser de uma árvore sintética isolada.
#[test]
fn bdd_60_01_cli_leitura_com_processo_preserva_identidade_e_corpo() {
    let (saida, trilha) = executar(
        true,
        &[
            "--json",
            "documento",
            DOC_A,
            "--processo",
            NUP_A,
            "--sem-cache",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    let documentos = valor["documentos"].as_array().expect("lote de documentos");
    assert_eq!(documentos.len(), 1, "{valor}");
    let documento = &documentos[0];
    assert_eq!(documento["numero"], DOC_A);
    assert_eq!(documento["id_documento"], "42");
    assert_eq!(documento["processo"]["nup"], NUP_A);
    assert_eq!(documento["processo"]["id"], "7");
    assert_eq!(documento["fonte"], "documento_visualizar");
    let corpo = documento["texto"].as_str().expect("corpo do documento");
    assert!(corpo.contains("primeiro processo"), "{documento}");
    assert!(!corpo.contains("segundo processo"), "{documento}");
    assert_eq!(valor["requisicoes"].as_u64(), Some(trilha.len() as u64));
    assert!(
        trilha
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "navegação sem escrita: {trilha:?}"
    );
}

#[path = "aies_documento_interprocessos_cli/fotos.rs"]
mod fotos;

#[path = "aies_documento_interprocessos_cli/titulo_trocado.rs"]
mod titulo_trocado;

#[path = "aies_documento_interprocessos_cli/sessao_revogada.rs"]
mod sessao_revogada;

#[path = "aies_documento_interprocessos_cli/sessao_revogada_antes_da_lista.rs"]
mod sessao_revogada_antes_da_lista;

#[path = "aies_documento_interprocessos_cli/versao_revogada.rs"]
mod versao_revogada;

#[path = "aies_documento_interprocessos_cli/lista_fechada.rs"]
mod lista_fechada;

#[path = "aies_documento_interprocessos_cli/cancelado_antes_da_lista.rs"]
mod cancelado_antes_da_lista;

#[path = "aies_documento_interprocessos_cli/cancelado_sem_historico.rs"]
mod cancelado_sem_historico;

#[path = "aies_documento_interprocessos_cli/pdf_numero_repetido.rs"]
mod pdf_numero_repetido;

#[path = "aies_documento_interprocessos_cli/numero_igual_em_outro_processo.rs"]
mod numero_igual_em_outro_processo;

#[path = "aies_documento_interprocessos_cli/zeros_opacos.rs"]
mod zeros_opacos;

// BDD-60-05: duas identidades distintas com o mesmo número SEI na árvore
// não permitem selecionar arbitrariamente um corpo. Exercita a CLI real.
#[test]
fn bdd_60_05_cli_numero_repetido_na_arvore_recusa_sem_fallback() {
    for ocultar in [false, true] {
        let mut args = vec![
            "--json",
            "documento",
            DOC_A,
            "--processo",
            NUP_A,
            "--sem-cache",
        ];
        if ocultar {
            args.push("--ocultar-inacessiveis");
        }
        let (saida, trilha) = executar_numero_repetido(&args);
        assert_eq!(
            saida.status.code(),
            Some(1),
            "ambiguidade não pode escolher corpo: stderr={} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        falha_por_cli::falha_por(&saida, "Documento", "NumeroSeiRepetidoNaArvore");
        assert!(
            !trilha.iter().any(|p| p == "GET documento_visualizar"),
            "a recusa deve ocorrer antes de baixar qualquer corpo: {trilha:?}"
        );
        assert!(
            trilha
                .iter()
                .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
            "sem escrita ou retry na falha: {trilha:?}"
        );
    }
}

#[test]
fn bdd_60_05_cli_recusa_url_revogada_apos_arvore_sem_tentar_alternativa() {
    // A árvore do processo ainda publica o href. Antes do GET de conteúdo,
    // o simulador muda a situação do documento no mesmo banco.
    // Não é uma transição capturada na cassette GO: é hipótese funcional.
    let (saida, trilha) = executar_revogado_ao_visualizar(&[
        "--json",
        "documento",
        DOC_A,
        "--processo",
        NUP_A,
        "--sem-cache",
    ]);

    assert_eq!(
        saida.status.code(),
        Some(1),
        "a URL revogada não deve produzir documento: stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    falha_por_cli::falha_por(&saida, "Documento", "Status");
    assert_eq!(
        trilha
            .iter()
            .filter(|pedido| pedido.as_str() == "GET documento_visualizar")
            .count(),
        1,
        "uma única tentativa de conteúdo, sem retry/fallback: {trilha:?}"
    );
    assert!(
        trilha
            .iter()
            .any(|pedido| pedido == "GET procedimento_visualizar"),
        "a navegação deveria obter uma árvore antes da revogação: {trilha:?}"
    );
    assert!(
        trilha
            .iter()
            .all(|pedido| pedido.starts_with("GET ") || pedido == "POST protocolo_pesquisa_rapida"),
        "recusa não autoriza POST mutador: {trilha:?}"
    );
}

#[path = "aies_documento_interprocessos_cli/recusa_humana_contexto.rs"]
mod recusa_humana_contexto;

#[path = "aies_documento_interprocessos_cli/pasta_pendente.rs"]
mod pasta_pendente;

#[test]
fn cli_move_pdf_externo_e_rele_ambas_as_arvores() {
    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            apoio::DOC_PDF,
            "--para",
            NUP_B,
            "--motivo",
            "Conferência do vínculo",
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, trilha) = apoio::executar_movimento(confirmar, &args);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let resultado = json(&saida);
        assert_eq!(resultado["confirmado"], confirmar);
        assert_eq!(resultado["alterado"], confirmar);
        assert_eq!(resultado["numero"], apoio::DOC_PDF);
        assert_eq!(resultado["id_documento"], apoio::ID_PDF);
        assert_eq!(resultado["id_origem"], "7");
        assert_eq!(resultado["id_destino"], "8");
        assert_eq!(resultado["processo_origem"], NUP_A);
        assert_eq!(resultado["processo_destino"], NUP_B);
        assert_eq!(
            trilha
                .iter()
                .filter(|p| p.as_str() == "POST documento_mover")
                .count(),
            usize::from(confirmar)
        );
        assert_eq!(trilha.len(), if confirmar { 10 } else { 6 }, "{trilha:?}");
        assert_eq!(resultado["requisicoes"].as_u64(), Some(trilha.len() as u64));
    }
}

#[test]
fn cli_move_pdf_com_links_guardados_e_rele_duas_arvores_novas() {
    let args = [
        "--json",
        "documento",
        "--processo",
        NUP_A,
        "mover",
        apoio::DOC_PDF,
        "--para",
        NUP_B,
        "--motivo",
        "Conferência do vínculo",
        "--confirmar",
    ];
    let (fria, trilha_fria) = apoio::executar_movimento(true, &args);
    let (quente, trilha_quente) = apoio::mover_com_indice(&args);
    let fria = json(&fria);
    let quente = json(&quente);
    for campo in [
        "numero",
        "id_documento",
        "id_origem",
        "id_destino",
        "confirmado",
        "alterado",
    ] {
        assert_eq!(fria[campo], quente[campo], "{campo}");
    }
    assert_eq!(quente["confirmado"], true);
    assert_eq!(quente["requisicoes"], 7);
    let depois = [
        "GET procedimento_visualizar",
        "GET procedimento_trabalhar",
        "GET procedimento_visualizar",
    ];
    assert_eq!(trilha_fria.len(), 10, "{trilha_fria:?}");
    assert_eq!(fria["requisicoes"], trilha_fria.len());
    assert_eq!(trilha_fria[6], "POST documento_mover");
    assert_eq!(&trilha_fria[7..], depois);
    assert_eq!(
        &trilha_quente[..2],
        ["GET procedimento_trabalhar", "GET procedimento_visualizar"]
    );
    let post: Vec<_> = trilha_quente
        .iter()
        .enumerate()
        .filter(|(_, p)| *p == "POST documento_mover")
        .collect();
    let [(posicao, _)] = post.as_slice() else {
        panic!("esperava um POST mutador: {trilha_quente:?}");
    };
    assert_eq!(
        &trilha_quente[posicao + 1..],
        ["GET procedimento_visualizar", "GET procedimento_visualizar"]
    );
}

#[test]
fn cli_recusa_movimentacao_de_documento_nativo_sem_post() {
    let (saida, trilha) = apoio::executar_movimento(
        false,
        &[
            "--json",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_A,
            "--para",
            NUP_B,
            "--motivo",
            "Conferência do vínculo",
            "--confirmar",
        ],
    );
    assert_eq!(saida.status.code(), Some(1), "trilha={trilha:?}");
    assert!(saida.stdout.is_empty());
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("MovimentacaoNaoOferecidaOuAmbigua"), "{erro}");
    assert!(
        !trilha.iter().any(|p| p == "POST documento_mover"),
        "{trilha:?}"
    );
}

#[test]
fn cli_previa_movimento_pdf_por_pesquisa_rapida() {
    let (saida, trilha) = apoio::executar_movimento(
        false,
        &[
            "--json",
            "documento",
            "mover",
            apoio::DOC_PDF,
            "--para",
            NUP_B,
            "--motivo",
            "Conferência do vínculo",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resultado = json(&saida);
    assert_eq!(resultado["numero"], apoio::DOC_PDF);
    assert_eq!(resultado["id_documento"], apoio::ID_PDF);
    assert_eq!(resultado["processo_origem"], NUP_A);
    assert_eq!(resultado["processo_destino"], NUP_B);
    assert_eq!(resultado["confirmado"], false);
    assert_eq!(resultado["alterado"], false);
    assert!(
        trilha.iter().any(|p| p == "POST protocolo_pesquisa_rapida"),
        "{trilha:?}"
    );
    assert!(!trilha.iter().any(|p| p == "POST documento_mover"));
}

#[path = "aies_documento_interprocessos_cli/email.rs"]
mod email;

#[path = "aies_documento_interprocessos_cli/email_reuso.rs"]
mod email_reuso;

#[path = "aies_documento_interprocessos_cli/baixar_reuso.rs"]
mod baixar_reuso;

#[path = "aies_documento_interprocessos_cli/incluir_multiplo.rs"]
mod incluir_multiplo;

#[path = "aies_documento_interprocessos_cli/mesmo_processo.rs"]
mod mesmo_processo;
