use super::{OrigemNaBancada, banco_com_tipo, executar_em_bancada_na_origem, observar_criacao};
use iesei::criacao_processo::TipoDeProcesso;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

const ORIGEM_GO: &str = "https://seitreinamento.go.gov.br/sei";
const TIPO_GO: &str = "Ação de Controle de Patrimônio";
const ESPECIFICACAO: &str = "Ensaio de paridade";

// Sequência do POST de 2026-12-06, com especificação sintética.
const CORPO: &str = concat!(
    "hdnInfraTipoPagina=1&selTipoProcedimento=989&txtDescricao=Ensaio+de+paridade",
    "&selTipoPrioridade=null&txtAssunto=&hdnIdAssunto=",
    "&txtInteressadoProcedimento=&hdnIdInteressadoProcedimento=",
    "&txtInteressadoUsuario=&hdnIdInteressadoUsuario=&txaObservacoes=",
    "&selGrauSigilo=null&rdoNivelAcesso=0&selHipoteseLegal=null",
    "&hdnFlagProcedimentoCadastro=2&hdnIdTipoProcedimento=989&hdnNomeTipoProcedimento=",
    "&hdnAssuntos=465%B103.07.01.03+-+Responsabilidade+pelo+controle+patrimonial",
    "&hdnInteressadosProcedimento=&hdnIdProcedimento=&hdnProtocoloFormatado=",
    "&hdnStaNivelAcessoGlobal=&hdnSinIndividual=N&hdnIdHipoteseLegalSugestao=",
    "&hdnDtaGeracao=06%2F12%2F2026&hdnContatoObject=&hdnContatoIdentificador=&hdnAssuntoIdentificador=",
);

fn banco_goias() -> (Connection, Instalacao) {
    banco_com_tipo(
        ORIGEM_GO,
        &TipoDeProcesso {
            id: "989".into(),
            nome: TIPO_GO.into(),
            id_assunto: "465".into(),
            assunto: "03.07.01.03 - Responsabilidade pelo controle patrimonial".into(),
        },
    )
}

#[test]
fn goias_preserva_bytes_do_post_e_confirma_a_criacao_com_releitura() {
    let argumentos = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO_GO,
        "--especificacao",
        ESPECIFICACAO,
    ];
    let executar = |args: &[&str], reler| {
        executar_em_bancada_na_origem(
            args,
            reler,
            false,
            banco_goias,
            observar_criacao,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM_GO,
                corpo_post: Some(("procedimento_gerar", CORPO)),
            },
        )
    };
    let (previa, _, (pedidos, _), antes, depois) = executar(&argumentos, false);
    assert!(previa.status.success(), "{previa:?}");
    assert_eq!(antes, depois);
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));

    let mut confirmar = argumentos.to_vec();
    confirmar.push("--confirmar");
    let (resultado, releitura, (pedidos, pedidos_releitura), antes, depois) =
        executar(&confirmar, true);
    assert!(resultado.status.success(), "{resultado:?} {pedidos:?}");
    assert_eq!((antes.0, depois.0), (0, 1));
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert!(pedidos.iter().any(|p| p == "POST procedimento_gerar 302"));
    assert!(
        pedidos_releitura
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    assert!(pedidos_releitura.iter().all(|p| !p.starts_with("POST ")));
    let criado: serde_json::Value = serde_json::from_slice(&resultado.stdout).unwrap();
    let releitura = releitura.unwrap();
    assert!(releitura.status.success(), "{releitura:?}");
    let lido: serde_json::Value = serde_json::from_slice(&releitura.stdout).unwrap();
    assert_eq!(lido["numero"], criado["nup"]);
    assert_eq!(lido["propriedades"]["tipo"], TIPO_GO);
    assert_eq!(lido["propriedades"]["especificacao"], ESPECIFICACAO);
    assert_eq!(lido["propriedades"]["nivel_de_acesso"], "publico");
    assert_eq!(lido["propriedades"]["assuntos"][0]["codigo"], "03.07.01.03");
}

#[test]
fn goias_processo_criar_com_observacao_envia_crlf_e_confere_na_releitura() {
    let obs = "Linha 1\nLinha 2";
    const CORPO_OBS: &str = concat!(
        "hdnInfraTipoPagina=1&selTipoProcedimento=989&txtDescricao=Ensaio+de+paridade",
        "&selTipoPrioridade=null&txtAssunto=&hdnIdAssunto=",
        "&txtInteressadoProcedimento=&hdnIdInteressadoProcedimento=",
        "&txtInteressadoUsuario=&hdnIdInteressadoUsuario=&txaObservacoes=Linha+1%0D%0ALinha+2",
        "&selGrauSigilo=null&rdoNivelAcesso=0&selHipoteseLegal=null",
        "&hdnFlagProcedimentoCadastro=2&hdnIdTipoProcedimento=989&hdnNomeTipoProcedimento=",
        "&hdnAssuntos=465%B103.07.01.03+-+Responsabilidade+pelo+controle+patrimonial",
        "&hdnInteressadosProcedimento=&hdnIdProcedimento=&hdnProtocoloFormatado=",
        "&hdnStaNivelAcessoGlobal=&hdnSinIndividual=N&hdnIdHipoteseLegalSugestao=",
        "&hdnDtaGeracao=06%2F12%2F2026&hdnContatoObject=&hdnContatoIdentificador=&hdnAssuntoIdentificador=",
    );
    let argumentos = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO_GO,
        "--especificacao",
        ESPECIFICACAO,
        "--observacao",
        obs,
    ];
    let (previa, _, (pedidos, _), antes, depois) = executar_em_bancada_na_origem(
        &argumentos,
        false,
        false,
        banco_goias,
        observar_criacao,
        |_, _| {},
        OrigemNaBancada {
            url: ORIGEM_GO,
            corpo_post: Some(("procedimento_gerar", CORPO_OBS)),
        },
    );
    assert!(previa.status.success(), "{previa:?}");
    assert_eq!(antes, depois);
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let previa_json: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(previa_json["observacao"], obs);

    let mut confirmar = argumentos.to_vec();
    confirmar.push("--confirmar");
    let (resultado, releitura, (pedidos, _), antes, depois) = executar_em_bancada_na_origem(
        &confirmar,
        true,
        false,
        banco_goias,
        observar_criacao,
        |_, _| {},
        OrigemNaBancada {
            url: ORIGEM_GO,
            corpo_post: Some(("procedimento_gerar", CORPO_OBS)),
        },
    );
    assert!(resultado.status.success(), "{resultado:?} {pedidos:?}");
    assert_eq!((antes.0, depois.0), (0, 1));
    let criado: serde_json::Value = serde_json::from_slice(&resultado.stdout).unwrap();
    assert_eq!(criado["observacao"], obs);
    let lido: serde_json::Value = serde_json::from_slice(&releitura.unwrap().stdout).unwrap();
    assert_eq!(lido["propriedades"]["observacoes"], obs);
}

