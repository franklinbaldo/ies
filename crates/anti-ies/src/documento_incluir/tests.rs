use super::*;
use iesei::{
    banco_cassettes::{self, ControleResumido, Linha},
    documento_versoes::{self, DocumentoSimulado, Revisao},
    documentos_simulados::{self as modelo, Processo, Tipo},
    observacao::{FaixaObservada, TabelaObservada, UnidadeExibida},
};
use std::num::NonZeroU32;

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "lote-http";
const MODELO: &str = "0011519";

fn banco_com_lote() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let linhas = [
        Linha {
            id: "7".into(),
            numero: "00001.000001/2026-01".into(),
            visualizado: false,
            sigiloso: false,
        },
        Linha {
            id: "8".into(),
            numero: "00001.000002/2026-02".into(),
            visualizado: false,
            sigiloso: false,
        },
    ];
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("U").unwrap(),
            recebidos: TabelaObservada::nova(
                Some(2),
                Some(FaixaObservada::nova(1, 2).unwrap()),
                linhas.to_vec(),
            )
            .unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    for (id, nup) in [("7", "00001.000001/2026-01"), ("8", "00001.000002/2026-02")] {
        modelo::registrar_processo(
            &banco,
            &origem,
            CENARIO,
            &Processo {
                id: id.into(),
                nup: nup.into(),
                unidade: "U".into(),
            },
        )
        .unwrap();
        modelo::registrar_tipo(
            &banco,
            &origem,
            CENARIO,
            id,
            &Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
    }
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: "42".into(),
            id_procedimento: "7".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: MODELO.into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::MIN,
                usuario: "U".into(),
                unidade: "U".into(),
                modificacao: "10/12/2026".into(),
                html_corpo: "<p>Modelo de ensaio</p>".into(),
            }],
        },
    )
    .unwrap();
    (banco, origem)
}

fn postar(banco: &Connection, origem: &Instalacao) -> Resposta {
    responder(
        "POST",
        "controlador.php?acao=documento_gerar_multiplo&acao_origem=documento_gerar_multiplo",
        concat!(
            "rdoTextoInicial=D&rdoNivelAcesso=0&sbmGerar=Salvar&",
            "hdnProcedimentos=7%C2%B100001.000001/2026-01%C2%A58%C2%B100001.000002/2026-02&",
            "selSerie=291&txtProtocoloDocumentoTextoBase=0011519"
        ),
        banco,
        origem,
        CENARIO,
    )
}

#[test]
fn endpoint_lote_reverte_falha_no_segundo_processo_e_depois_cria_ambos() {
    let (banco, origem) = banco_com_lote();
    banco
        .execute_batch(
            "CREATE TRIGGER falha_segundo BEFORE INSERT ON sim_documento
         WHEN NEW.id_procedimento='8' BEGIN SELECT RAISE(ABORT, 'falha sintética'); END;",
        )
        .unwrap();

    let resposta = postar(&banco, &origem);
    assert_eq!(resposta.estado, Estado::DadosInsuficientes);
    for id in ["7", "8"] {
        assert!(
            modelo::documentos(&banco, &origem, CENARIO, id)
                .unwrap()
                .is_empty()
        );
    }
    assert_eq!(
        documento_versoes::ids_do_processo(&banco, &origem, CENARIO, "7").unwrap(),
        ["42"]
    );
    assert!(
        documento_versoes::ids_do_processo(&banco, &origem, CENARIO, "8")
            .unwrap()
            .is_empty()
    );

    banco.execute_batch("DROP TRIGGER falha_segundo;").unwrap();
    let resposta = postar(&banco, &origem);
    assert_eq!(resposta.estado, Estado::Redirecionamento);
    let retorno = format!(
        "controlador.php?acao=procedimento_controlar&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    );
    assert_eq!(resposta.localizacao.as_deref(), Some(retorno.as_str()));
    for (id, nup) in [("7", "00001.000001/2026-01"), ("8", "00001.000002/2026-02")] {
        let documentos = modelo::documentos(&banco, &origem, CENARIO, id).unwrap();
        assert_eq!(documentos.len(), 1);
        let criado = &documentos[0];
        assert_eq!(criado.tipo, "Despacho");
        let revisao = documento_versoes::ler(&banco, &origem, CENARIO, &criado.id.to_string())
            .unwrap()
            .unwrap();
        assert_eq!(revisao.id_procedimento, id);
        assert_eq!(revisao.numero_processo, nup);
        assert_eq!(revisao.revisoes.len(), 1);
        assert_eq!(revisao.revisoes[0].html_corpo, "<p>Modelo de ensaio</p>");
    }
}

#[test]
fn endpoint_lote_aceita_texto_padrao_e_nivel_restrito() {
    let (banco, origem) = banco_com_lote();
    banco
        .execute(
            "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, conteudo_html)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                origem.url_base(),
                CENARIO,
                "U",
                "501",
                "Texto Teste",
                "<p>Texto padrao</p>"
            ],
        )
        .unwrap();
    let form = responder(
        "POST",
        "controlador.php?acao=documento_gerar_multiplo&acao_origem=procedimento_controlar",
        "chkRecebidosItem1=7&chkRecebidosItem2=8&hdnRecebidosItensSelecionados=7,8&hdnGeradosItensSelecionados=",
        &banco,
        &origem,
        CENARIO,
    );
    assert_eq!(form.estado, Estado::Ok);
    assert!(form.corpo.contains("value='T'"));
    assert!(form.corpo.contains("txtTextoPadrao"));
    assert!(form.corpo.contains("selHipoteseLegal"));

    let resposta = responder(
        "POST",
        "controlador.php?acao=documento_gerar_multiplo&acao_origem=documento_gerar_multiplo",
        concat!(
            "rdoTextoInicial=T&hdnIdTextoPadrao=501&txtTextoPadrao=Texto+Teste&",
            "rdoNivelAcesso=1&selHipoteseLegal=31&sbmGerar=Salvar&",
            "hdnProcedimentos=7%C2%B100001.000001/2026-01%C2%A58%C2%B100001.000002/2026-02&",
            "selSerie=291"
        ),
        &banco,
        &origem,
        CENARIO,
    );
    assert_eq!(resposta.estado, Estado::Redirecionamento);
    for id in ["7", "8"] {
        let documentos = modelo::documentos(&banco, &origem, CENARIO, id).unwrap();
        assert_eq!(documentos.len(), 1);
        let novo = &documentos[0];
        let revisao = documento_versoes::ler(&banco, &origem, CENARIO, &novo.id.to_string())
            .unwrap()
            .unwrap();
        assert_eq!(revisao.revisoes[0].html_corpo, "<p>Texto padrao</p>");
        let nivel = iesei::documento_nivel::ler(&banco, &origem, CENARIO, 'I', novo.id)
            .unwrap()
            .unwrap();
        assert_eq!(nivel.nivel, 1);
        assert_eq!(nivel.hipotese_id.as_deref(), Some("31"));
    }
}
