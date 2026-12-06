use super::{
    CENARIO, OrigemNaBancada, banco_com_tipo, criacao_processo, executar_em_bancada_na_origem,
};
use iesei::criacao_processo::TipoDeProcesso;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

const ORIGEM: &str = "https://sei.orgao3.tramita.processoeletronico.gov.br/sei";
const NUP: &str = "00000.000001/2026-01";
const ESPECIFICACAO: &str = "Ensaio de assunto";
const ROTULO_NOVO: &str = "930.a - FEIRAS. SALÕES. EXPOSIÇÕES. MOSTRAS. CONCURSOS. FESTAS";

// POSTs originais de 2026-12-06. Só a especificação e os IDs foram substituídos.
const INCLUSAO: &str = concat!(
    "hdnInfraTipoPagina=2&selTipoProcedimento=12&txtDescricao=Ensaio+de+assunto",
    "&selTipoPrioridade=null&txtAssunto=&hdnIdAssunto=030&selAssuntos=030",
    "&txtInteressadoProcedimento=&hdnIdInteressadoProcedimento=&txtInteressadoUsuario=",
    "&hdnIdInteressadoUsuario=&txaObservacoes=&selGrauSigilo=null&rdoNivelAcesso=0",
    "&selHipoteseLegal=null&hdnFlagProcedimentoCadastro=2&hdnIdTipoProcedimento=12",
    "&hdnNomeTipoProcedimento=&hdnAssuntos=021%B1012.3+-+CAMPANHAS+INSTITUCIONAIS.",
    "+PUBLICIDADE+%28inclusive+Cartazes%2C+Folhetos%2C+An%FAncios%2C",
    "+Folders+e+outros+documentos+de+car%E1ter+promocional%29",
    "%A5030%B1930.a+-+FEIRAS.+SAL%D5ES.+EXPOSI%C7%D5ES.+MOSTRAS.+CONCURSOS.+FESTAS",
    "&hdnInteressadosProcedimento=&hdnIdProcedimento=91&hdnProtocoloFormatado=00000.000001%2F2026-01",
    "&hdnStaNivelAcessoGlobal=0&hdnSinIndividual=N&hdnIdHipoteseLegalSugestao=",
    "&hdnDtaGeracao=06%2F12%2F2026&hdnContatoObject=&hdnContatoIdentificador=&hdnAssuntoIdentificador=",
);
const RETIRADA: &str = concat!(
    "hdnInfraTipoPagina=2&selTipoProcedimento=12&txtDescricao=Ensaio+de+assunto",
    "&selTipoPrioridade=null&txtAssunto=&hdnIdAssunto=",
    "&txtInteressadoProcedimento=&hdnIdInteressadoProcedimento=&txtInteressadoUsuario=",
    "&hdnIdInteressadoUsuario=&txaObservacoes=&selGrauSigilo=null&rdoNivelAcesso=0",
    "&selHipoteseLegal=null&hdnFlagProcedimentoCadastro=2&hdnIdTipoProcedimento=12",
    "&hdnNomeTipoProcedimento=&hdnAssuntos=021%B1012.3+-+CAMPANHAS+INSTITUCIONAIS.",
    "+PUBLICIDADE+%28inclusive+Cartazes%2C+Folhetos%2C+An%FAncios%2C",
    "+Folders+e+outros+documentos+de+car%E1ter+promocional%29",
    "&hdnInteressadosProcedimento=&hdnIdProcedimento=91&hdnProtocoloFormatado=00000.000001%2F2026-01",
    "&hdnStaNivelAcessoGlobal=0&hdnSinIndividual=N&hdnIdHipoteseLegalSugestao=",
    "&hdnDtaGeracao=06%2F12%2F2026&hdnContatoObject=&hdnContatoIdentificador=&hdnAssuntoIdentificador=",
);

fn banco_antes_da_inclusao() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_tipo(
        ORIGEM,
        &TipoDeProcesso {
            id: "12".into(),
            nome: "Comunicação: Evento Institucional Público Externo".into(),
            id_assunto: "021".into(),
            assunto: "012.3 - CAMPANHAS INSTITUCIONAIS. PUBLICIDADE (inclusive Cartazes, Folhetos, Anúncios, Folders e outros documentos de caráter promocional)".into(),
        },
    );
    let criado =
        criacao_processo::criar(&banco, &instalacao, CENARIO, "12", ESPECIFICACAO, "TESTE")
            .unwrap();
    assert_eq!(criado.nup, NUP);
    (banco, instalacao)
}

fn banco_antes_da_retirada() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_antes_da_inclusao();
    banco
        .execute(
            "INSERT INTO processo_criado_assunto (id_processo,posicao,id_assunto,assunto)
             SELECT id,1,'030',?1 FROM processo_criado WHERE id_procedimento='91'",
            [ROTULO_NOVO],
        )
        .unwrap();
    (banco, instalacao)
}

fn observar(banco: &Connection, instalacao: &Instalacao) -> criacao_processo::Criado {
    criacao_processo::ler_criado(banco, instalacao, CENARIO, "91")
        .unwrap()
        .unwrap()
}

#[test]
fn pen3_reproduz_posts_de_assunto_e_confirma_cada_releitura() {
    type Preparar = fn() -> (Connection, Instalacao);
    let ensaios: [(_, _, _, Preparar, _); 2] = [
        (
            "--incluir-assunto",
            "930.a",
            INCLUSAO,
            banco_antes_da_inclusao,
            2,
        ),
        (
            "--retirar-assunto",
            "030",
            RETIRADA,
            banco_antes_da_retirada,
            1,
        ),
    ];
    for (flag, argumento, corpo, preparar, esperado) in ensaios {
        let args = ["--json", "processo", "alterar", NUP, flag, argumento];
        let executar = |args: &[&str], reler| {
            executar_em_bancada_na_origem(
                args,
                reler,
                false,
                preparar,
                observar,
                |_, _| {},
                OrigemNaBancada {
                    url: ORIGEM,
                    corpo_post: Some(("procedimento_alterar", corpo)),
                },
            )
        };
        let (previa, _, (pedidos, _), antes, depois) = executar(&args, false);
        assert!(previa.status.success(), "{previa:?} {pedidos:?}");
        assert!(
            !pedidos
                .iter()
                .any(|p| p.starts_with("POST procedimento_alterar "))
        );
        assert_eq!(antes, depois);

        let mut confirmar = args.to_vec();
        confirmar.push("--confirmar");
        let (saida, releitura, (pedidos, leitura), antes, depois) = executar(&confirmar, true);
        assert!(saida.status.success(), "{saida:?} {pedidos:?}");
        let post = pedidos
            .iter()
            .position(|p| p == "POST procedimento_alterar 302")
            .unwrap();
        assert_eq!(
            pedidos
                .iter()
                .chain(&leitura)
                .filter(|p| p.starts_with("POST procedimento_alterar "))
                .count(),
            1
        );
        assert!(
            pedidos[post + 1..]
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        );
        assert!(leitura.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert_eq!(antes.nup, depois.nup);
        assert_eq!(antes.especificacao, depois.especificacao);
        assert_eq!(depois.assuntos.len(), esperado);
        assert_eq!(depois.assuntos[0], antes.assuntos[0]);
        let relido = releitura.unwrap();
        assert!(relido.status.success(), "{relido:?}");
        let json: serde_json::Value = serde_json::from_slice(&relido.stdout).unwrap();
        let assuntos = json["propriedades"]["assuntos"].as_array().unwrap();
        assert_eq!(json["numero"], NUP);
        assert_eq!(assuntos.len(), esperado);
        assert_eq!(assuntos[0]["codigo"], "012.3");
        if esperado == 2 {
            assert_eq!(assuntos[1]["codigo"], "930.a");
        }
    }
}
