//! Confirmação: CLI real, um POST, releitura independente e mensagem humana.
use super::*;

#[test]
fn confirmar_retira_so_g_com_um_post_e_segunda_cli() {
    let (saida, eventos, depois, segunda_cli) = executar_com(EstadoInicial::GrupoG, true);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "deixar");
    assert_eq!(valor["grupo"], "G");
    assert_eq!(valor["id_acompanhamento"], "831");
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST acompanhamento_excluir")
            .count(),
        1,
        "a retirada nunca pode repetir o POST: {eventos:?}"
    );
    let restante = depois.unwrap().itens;
    assert_eq!(restante.len(), 1);
    assert_eq!(restante[0].id, "832");
    assert_eq!(restante[0].grupo, "H");
    assert_eq!(restante[0].observacao, "Preservar");
    let segunda = segunda_cli.unwrap();
    assert_eq!(
        segunda.status.code(),
        Some(0),
        "stderr segunda CLI={}",
        String::from_utf8_lossy(&segunda.stderr)
    );
    let relida: serde_json::Value = serde_json::from_slice(&segunda.stdout).unwrap();
    assert_eq!(relida["ja_estava"], true);
    assert_eq!(relida["alterado"], false);
    assert!(relida["id_acompanhamento"].is_null());
}

#[test]
fn abrir_processo_aquece_a_arvore_para_confirmar_retirada_sem_reabrir_apos_post() {
    const ABRIR: &[&str] = &[
        "__indice_grupos",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-documentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    const RETIRAR_INDEXADO: &[&str] = &[
        "__indice_grupos",
        "processo",
        "acompanhar",
        NUP,
        "--unidade",
        "TESTE",
        "--deixar",
        "--grupo",
        "G",
    ];
    let estado = EstadoInicial::GrupoG;
    let jornada = |indice_ligado| {
        let pasta = Pasta::nova();
        let (abertura, trilha_abertura, _, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            Comando {
                args: ABRIR,
                post: "",
            },
            estado,
            false,
            RespostaDeReleitura::Normal,
            false,
            indice_ligado,
        );
        assert!(
            abertura.status.success(),
            "{}; trilha={trilha_abertura:?}",
            String::from_utf8_lossy(&abertura.stderr)
        );
        let json_abertura: serde_json::Value = serde_json::from_slice(&abertura.stdout).unwrap();
        let requisicoes_abertura = json_abertura["requisicoes"].as_u64().unwrap() as usize;
        assert_eq!(requisicoes_abertura, trilha_abertura.len());
        let (saida, eventos, depois, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            Comando {
                args: RETIRAR_INDEXADO,
                post: DEIXAR_G.post,
            },
            estado,
            true,
            RespostaDeReleitura::Normal,
            false,
            indice_ligado,
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        let requisicoes = json["requisicoes"].as_u64().unwrap() as usize;
        (
            trilha_abertura,
            requisicoes_abertura,
            saida,
            eventos[..requisicoes].to_vec(),
            depois,
            json,
        )
    };
    let (
        abertura_sem_indice,
        custo_abertura_sem_indice,
        fria,
        trilha_fria,
        depois_frios,
        json_frio,
    ) = jornada(false);
    let (
        abertura_com_indice,
        custo_abertura_com_indice,
        quente,
        trilha_quente,
        depois_quentes,
        json_quente,
    ) = jornada(true);

    assert!(
        fria.status.success(),
        "{}; confirmação={trilha_fria:?}",
        String::from_utf8_lossy(&fria.stderr)
    );
    assert!(
        quente.status.success(),
        "{}; confirmação={trilha_quente:?}",
        String::from_utf8_lossy(&quente.stderr)
    );
    for valor in [&json_frio, &json_quente] {
        assert_eq!(
            valor["operacao"], "deixar",
            "confirmação={trilha_fria:?}/{trilha_quente:?}"
        );
        assert_eq!(
            valor["grupo"], "G",
            "confirmação={trilha_fria:?}/{trilha_quente:?}"
        );
        assert_eq!(
            valor["id_acompanhamento"], "831",
            "confirmação={trilha_fria:?}/{trilha_quente:?}"
        );
        assert_eq!(
            valor["confirmado"], true,
            "confirmação={trilha_fria:?}/{trilha_quente:?}"
        );
        assert_eq!(
            valor["alterado"], true,
            "confirmação={trilha_fria:?}/{trilha_quente:?}"
        );
    }
    let requisicoes_frias = json_frio["requisicoes"].as_u64().unwrap() as usize;
    let requisicoes_quentes = json_quente["requisicoes"].as_u64().unwrap() as usize;
    assert_eq!(trilha_fria.len(), requisicoes_frias);
    assert_eq!(trilha_quente.len(), requisicoes_quentes);
    for (saida, eventos, total) in [
        (&json_frio, &trilha_fria, requisicoes_frias),
        (&json_quente, &trilha_quente, requisicoes_quentes),
    ] {
        assert_eq!(saida["requisicoes"], total, "{eventos:?}");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| evento.as_str() == DEIXAR_G.post)
                .count(),
            1,
            "uma retirada consome somente um POST: {eventos:?}"
        );
        let post = eventos
            .iter()
            .position(|evento| evento.as_str() == DEIXAR_G.post)
            .unwrap();
        assert_eq!(eventos[post + 1], "GET acompanhamento_gerenciar");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| evento.as_str() == "GET acompanhamento_gerenciar")
                .count(),
            2,
            "uma leitura atual e outra após o POST: {eventos:?}"
        );
    }
    assert_eq!(
        &trilha_fria[..4],
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ],
        "abertura/frio/quente: {abertura_sem_indice:?}/{trilha_fria:?}/{trilha_quente:?}"
    );
    assert_eq!(
        &trilha_fria[4..],
        trilha_quente,
        "a árvore aberta na sessão remove só a navegação fria: {trilha_fria:?}/{trilha_quente:?}"
    );
    assert_eq!(requisicoes_frias, 7, "{trilha_fria:?}");
    assert_eq!(requisicoes_quentes, 3, "{trilha_quente:?}");
    assert_eq!(
        requisicoes_frias,
        requisicoes_quentes + 4,
        "{trilha_fria:?}/{trilha_quente:?}"
    );
    let total_sem_indice = custo_abertura_sem_indice + requisicoes_frias;
    let total_com_indice = custo_abertura_com_indice + requisicoes_quentes;
    assert_eq!(total_sem_indice, 11);
    assert_eq!(total_com_indice, 7);
    assert_eq!(total_com_indice, total_sem_indice - 4);
    assert_eq!(total_com_indice, requisicoes_frias);
    const ABERTURA_ESPERADA: [&str; 4] = [
        "GET procedimento_controlar",
        "POST protocolo_pesquisa_rapida",
        "GET procedimento_trabalhar",
        "GET procedimento_visualizar",
    ];
    assert_eq!(abertura_sem_indice, ABERTURA_ESPERADA);
    assert_eq!(abertura_com_indice, ABERTURA_ESPERADA);
    assert_eq!(custo_abertura_sem_indice, 4);
    assert_eq!(custo_abertura_com_indice, 4);
    let depois_frios = depois_frios.unwrap();
    let depois_quentes = depois_quentes.unwrap();
    assert_eq!(depois_frios.itens, depois_quentes.itens);
    assert_eq!(depois_quentes.itens.len(), 1);
    assert_eq!(depois_quentes.itens[0].id, "832");
    eprintln!(
        "Jornada processo.acompanhar --deixar: sem índice total={total_sem_indice}, abertura={abertura_sem_indice:?}, confirmação={trilha_fria:?}; com índice total={total_com_indice}, abertura={abertura_com_indice:?}, confirmação={trilha_quente:?}; abrir custa 4, confirmação=7/3; abrir só para aquecer empata com confirmar diretamente sem índice; retirada: 1 POST e releitura fresca da mesma lista",
    );
}

#[test]
fn releitura_503_apos_post_preserva_causa_sem_reenvio() {
    let (saida, eventos, depois, segunda_cli) =
        executar_com_falha(EstadoInicial::GrupoG, true, true);
    falha(&saida, "ReleituraFalhou");
    assert_eq!(
        eventos
            .iter()
            .filter(|v| v.as_str() == "POST acompanhamento_excluir")
            .count(),
        1,
        "não se reenvia exclusão com resultado incerto: {eventos:?}"
    );
    let itens = depois.unwrap().itens;
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].id, "832");
    assert_eq!(itens[0].grupo, "H");
    let outra = segunda_cli.unwrap();
    assert_eq!(outra.status.code(), Some(0));
    let relida: serde_json::Value = serde_json::from_slice(&outra.stdout).unwrap();
    assert_eq!(relida["ja_estava"], true);
    assert_eq!(relida["alterado"], false);
}

#[test]
fn saida_humana_retirada_confirmada_nao_anuncia_previa() {
    let (saida, eventos, depois, _) =
        executar_com_falha_modo(EstadoInicial::GrupoG, true, false, true);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let humano = String::from_utf8(saida.stdout).unwrap();
    assert!(
        humano.contains("Retirado acompanhamento do grupo: G"),
        "{humano}"
    );
    assert!(
        humano.contains("Acompanhamento retirado e confirmado por leitura."),
        "{humano}"
    );
    assert!(!humano.contains("Retiraria o acompanhamento"), "{humano}");
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST acompanhamento_excluir")
            .count(),
        1
    );
    let restante = depois.unwrap().itens;
    assert_eq!(restante.len(), 1);
    assert_eq!(restante[0].grupo, "H");
}

#[test]
fn redirecionamento_na_releitura_nao_confirma_retirada_nem_repete_post() {
    let (saida, eventos, depois, segunda_cli) = executar_com_resposta_modo(
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::Redirecionamento302,
        false,
    );
    falha(&saida, "RedirecionamentoDeAcompanhamentoInesperado");
    assert_eq!(
        eventos
            .iter()
            .filter(|v| v.as_str() == "POST acompanhamento_excluir")
            .count(),
        1
    );
    let restantes = depois.unwrap().itens;
    assert_eq!(restantes.len(), 1);
    assert_eq!(restantes[0].id, "832");
    assert_eq!(segunda_cli.unwrap().status.code(), Some(0));
}

#[test]
fn lista_ausente_apos_post_preserva_causa_sem_reenvio() {
    let (saida, eventos, depois, segunda_cli) = executar_com_resposta_modo(
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::SemTabela,
        false,
    );
    falha(&saida, "ListaNaoPublicada");
    assert_eq!(
        eventos
            .iter()
            .filter(|v| v.as_str() == "POST acompanhamento_excluir")
            .count(),
        1
    );
    let restantes = depois.unwrap().itens;
    assert_eq!(restantes.len(), 1);
    assert_eq!(restantes[0].id, "832");
    assert_eq!(segunda_cli.unwrap().status.code(), Some(0));
}

#[test]
fn confirmar_retira_ultimo_acompanhamento_com_302_para_cadastro() {
    let (saida, eventos, depois, segunda_cli) = executar_com(EstadoInicial::SomenteG, true);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "deixar");
    assert_eq!(valor["grupo"], "G");
    assert_eq!(valor["id_acompanhamento"], "831");
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST acompanhamento_excluir")
            .count(),
        1
    );
    assert!(
        eventos
            .iter()
            .any(|evento| evento.as_str() == "GET acompanhamento_cadastrar"),
        "releitura do último item deve conferir o formulário de cadastro após 302: {eventos:?}"
    );
    assert_eq!(depois.unwrap().itens, Vec::new());
    let segunda = segunda_cli.unwrap();
    assert_eq!(segunda.status.code(), Some(0));
    let relida: serde_json::Value = serde_json::from_slice(&segunda.stdout).unwrap();
    assert_eq!(relida["ja_estava"], true);
    assert_eq!(relida["alterado"], false);
}
