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
