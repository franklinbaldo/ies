//! Inclusão confirmada (#254): CLI real, cadastro servido pelo anti-IES,
//! um POST `acompanhamento_cadastrar` e releitura independente do gerenciador.
//! Tela e resposta 302 do cadastro são hipótese sintética mínima.
use super::*;

const OBSERVACAO: &str = "Prazo da réplica";

const ACOMPANHAR_G: Comando = Comando {
    args: &[
        "processo",
        "acompanhar",
        NUP,
        "--grupo",
        "G",
        "--observacao",
        OBSERVACAO,
    ],
    post: "POST acompanhamento_cadastrar",
};

fn posts(eventos: &[String]) -> usize {
    eventos
        .iter()
        .filter(|evento| evento.as_str() == ACOMPANHAR_G.post)
        .count()
}

#[test]
fn incluir_g_com_um_post_e_segunda_cli_ve_ja_estava() {
    let (saida, eventos, depois, segunda_cli) = executar_comando(
        ACOMPANHAR_G,
        EstadoInicial::VazioObservado,
        true,
        RespostaDeReleitura::Normal,
        false,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let itens = depois.unwrap().itens;
    assert_eq!(itens.len(), 1, "{itens:?}");
    assert_eq!(itens[0].grupo, "G");
    assert_eq!(itens[0].observacao, OBSERVACAO);
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "acompanhar");
    assert_eq!(valor["grupo"], "G");
    assert_eq!(valor["observacao"], OBSERVACAO);
    assert_eq!(valor["id_acompanhamento"], itens[0].id.as_str());
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(
        posts(&eventos),
        1,
        "a inclusão nunca repete o POST: {eventos:?}"
    );
    assert!(
        eventos.iter().any(|e| e == "GET acompanhamento_cadastrar"),
        "{eventos:?}"
    );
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
}

#[test]
fn releitura_503_apos_cadastrar_preserva_causa_sem_reenvio() {
    let (saida, eventos, depois, segunda_cli) = executar_comando(
        ACOMPANHAR_G,
        EstadoInicial::SomenteH,
        true,
        RespostaDeReleitura::Http503,
        false,
    );
    falha(&saida, "ReleituraFalhou");
    assert_eq!(
        posts(&eventos),
        1,
        "inclusão incerta não se reenvia: {eventos:?}"
    );
    let itens = depois.unwrap().itens;
    assert_eq!(itens.len(), 2, "{itens:?}");
    assert_eq!(itens[0].id, "832");
    assert_eq!(itens[0].grupo, "H");
    assert_eq!(itens[0].observacao, "Preservar");
    assert_eq!(itens[1].grupo, "G");
    assert_eq!(itens[1].observacao, OBSERVACAO);
    let outra = segunda_cli.unwrap();
    assert_eq!(
        outra.status.code(),
        Some(0),
        "stderr segunda CLI={}",
        String::from_utf8_lossy(&outra.stderr)
    );
    let relida: serde_json::Value = serde_json::from_slice(&outra.stdout).unwrap();
    assert_eq!(relida["ja_estava"], true);
    assert_eq!(relida["alterado"], false);
}

#[test]
fn abrir_processo_aquece_o_link_para_confirmar_o_acompanhamento() {
    let estado = EstadoInicial::SomenteH;
    const ABRIR: Comando = Comando {
        args: &[
            "__indice_grupos",
            "processo",
            NUP,
            "--sem-andamentos",
            "--sem-documentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ],
        post: "",
    };
    const INCLUIR: Comando = Comando {
        args: &[
            "__indice_grupos",
            "processo",
            "acompanhar",
            NUP,
            "--unidade",
            "TESTE",
            "--grupo",
            "G",
            "--observacao",
            OBSERVACAO,
        ],
        post: ACOMPANHAR_G.post,
    };
    let jornada = |indice_ligado| {
        let pasta = Pasta::nova();
        let (abertura, trilha_abertura, _, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            ABRIR,
            estado,
            false,
            RespostaDeReleitura::Normal,
            false,
            indice_ligado,
        );
        assert!(
            abertura.status.success(),
            "{}; {trilha_abertura:?}",
            String::from_utf8_lossy(&abertura.stderr)
        );
        let json_abertura: serde_json::Value = serde_json::from_slice(&abertura.stdout).unwrap();
        let requisicoes_abertura = json_abertura["requisicoes"].as_u64().unwrap() as usize;
        assert_eq!(requisicoes_abertura, trilha_abertura.len());
        let (saida, eventos, depois, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            INCLUIR,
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
    let (abertura_sem_indice, custo_abertura_sem_indice, fria, frio, depois_frio, json_frio) =
        jornada(false);
    let (
        abertura_com_indice,
        custo_abertura_com_indice,
        quente,
        aquecido,
        depois_quente,
        json_quente,
    ) = jornada(true);

    let comparar = |saida: &Output, eventos: &[String], total: usize| {
        assert!(
            saida.status.success(),
            "{}; {eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(eventos.len(), total, "{eventos:?}");
        let escrita = eventos[..total]
            .iter()
            .position(|evento| evento == ACOMPANHAR_G.post)
            .unwrap();
        assert_eq!(eventos[escrita + 1], "GET acompanhamento_gerenciar");
        assert_eq!(posts(eventos), 1);
    };
    comparar(&fria, &frio, 8);
    comparar(&quente, &aquecido, 4);
    let mut recibo_frio = json_frio.clone();
    let mut recibo_quente = json_quente.clone();
    assert_eq!(
        recibo_frio.as_object_mut().unwrap().remove("requisicoes"),
        Some(serde_json::json!(8))
    );
    assert_eq!(
        recibo_quente.as_object_mut().unwrap().remove("requisicoes"),
        Some(serde_json::json!(4))
    );
    assert_eq!(recibo_frio, recibo_quente);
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
    assert_eq!(
        frio[..4],
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert_eq!(frio[4..8], aquecido[..4]);
    assert_eq!(depois_frio.unwrap().itens, depois_quente.unwrap().itens);
    let total_sem_indice = custo_abertura_sem_indice + 8;
    let total_com_indice = custo_abertura_com_indice + 4;
    assert_eq!(total_sem_indice, 12);
    assert_eq!(total_com_indice, 10);
    assert_eq!(total_com_indice, total_sem_indice - 4);
    assert_eq!(
        total_com_indice, 8,
        "abrir só para aquecer empata com confirmar diretamente sem índice"
    );
    eprintln!(
        "Jornada processo.acompanhar inclusão: sem índice total={total_sem_indice}, abertura={abertura_sem_indice:?}, confirmação={frio:?}; com índice total={total_com_indice}, abertura={abertura_com_indice:?}, confirmação=8/4; abrir custa 4; abrir só para aquecer empata com confirmar diretamente sem índice",
    );
}
