//! Testes unitários da trava central de sessão em `rotas/sessao.rs`.
use super::*;
use crate::protocolo_sintetico::INFRA_HASH;
use iesei::assinaturas_externas::{self, Escopo, Oferta, Usuario};
use iesei::banco_cassettes::{ControleResumido, guardar as guardar_controle, iniciar};
use iesei::documento_versoes::{DocumentoSimulado, Revisao, guardar as guardar_documento};
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{ProcessoSimulado, guardar as guardar_processo};
use std::num::NonZeroU32;

const CENARIO: &str = "trava-sessao";

fn origem() -> Instalacao {
    Instalacao::interpretar("https://sei.test/sei").unwrap()
}

fn banco_com_assinatura_externa() -> (Connection, Instalacao, String) {
    let mut banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let instalacao = origem();
    guardar_controle(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    guardar_processo(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    guardar_documento(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "21".into(),
            id_procedimento: "10".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: "0000101".into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Teste".into(),
                unidade: "TESTE".into(),
                modificacao: "26/11/2026".into(),
                html_corpo: "<p>Corpo</p>".into(),
            }],
        },
    )
    .unwrap();
    let escopo = Escopo {
        instalacao: &instalacao,
        cenario: CENARIO,
        processo: "10",
        documento: "21",
        unidade: "TESTE",
    };
    assinaturas_externas::semear(
        &banco,
        &escopo,
        &Oferta {
            remetente: "rem@sei.test".into(),
            usuarios: vec![Usuario {
                id: "1".into(),
                nome: "Pessoa".into(),
                email: "p@sei.test".into(),
            }],
        },
    )
    .unwrap();
    let liberacao = assinaturas_externas::liberar(&banco, &escopo, "1", 10)
        .unwrap()
        .unwrap();
    (banco, instalacao, liberacao)
}

#[test]
fn caminho_relativo_sem_barra_inicial_nao_contorna_trava_de_sessao() {
    let (banco, instalacao, liberacao) = banco_com_assinatura_externa();
    let gerenciar_rel = format!(
        "controlador.php?acao=assinatura_externa_gerenciar&acao_origem=arvore_visualizar&acao_retorno=arvore_visualizar&arvore=1&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    );
    let liberar_rel = format!(
        "controlador.php?acao=assinatura_externa_liberar&acao_origem=assinatura_externa_gerenciar&acao_retorno=assinatura_externa_gerenciar&arvore=1&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    );
    let cancelar_rel = format!(
        "controlador.php?acao=assinatura_externa_cancelar&acao_origem=assinatura_externa_gerenciar&acao_retorno=assinatura_externa_gerenciar&arvore=1&id_procedimento=10&id_documento=21&id_acesso_externo={liberacao}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    );
    let ajax_rel = format!(
        "controlador_ajax.php?acao_ajax=usuario_externo_auto_completar&id_procedimento=10&id_documento=21&infra_hash={INFRA_HASH}"
    );

    // Controle positivo com sessão permitida: o caminho relativo responderia 200 OK.
    let antes = crate::rotas::responder("GET", &gerenciar_rel, b"", &banco, &instalacao, CENARIO);
    assert_eq!(antes.estado, Estado::Ok);

    acesso_sessao::bloquear(&banco, &instalacao, CENARIO).unwrap();

    for (metodo, alvo, corpo) in [
        ("GET", gerenciar_rel.as_str(), b"".as_slice()),
        ("POST", liberar_rel.as_str(), b"".as_slice()),
        ("GET", cancelar_rel.as_str(), b"".as_slice()),
        (
            "POST",
            cancelar_rel.as_str(),
            b"sbmSalvar=Salvar&txaMotivo=Teste".as_slice(),
        ),
        ("POST", ajax_rel.as_str(), b"palavras_pesquisa=p".as_slice()),
        (
            "POST",
            "controlador_ajax.php?acao_ajax=procedimento_anexacao_verificar&acao_ajax=procedimento_anexacao_verificar",
            b"",
        ),
        (
            "POST",
            "editor/editor_processar.php?acao=editor_salvar&acao=editor_salvar&id_documento=21",
            b"",
        ),
        (
            "POST",
            "/sei/controlador.php?acao=procedimento_trabalhar&acao=procedimento_trabalhar&id_procedimento=10",
            b"",
        ),
    ] {
        let resposta = crate::rotas::responder(metodo, alvo, corpo, &banco, &instalacao, CENARIO);
        assert_eq!(resposta.estado, Estado::AcessoNegado, "{metodo} {alvo}");
    }
}

#[test]
fn processo_excluido_nao_responde_404_antes_da_sessao_em_rotas_com_id_ou_pesquisa() {
    let mut banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let instalacao = origem();
    guardar_controle(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    banco
        .execute(
            "INSERT INTO processo_excluido (origem, cenario, id_procedimento, nup, unidade)
             VALUES (?1, ?2, '10', '00001.000001/2026-01', 'TESTE')",
            rusqlite::params![instalacao.url_base(), CENARIO],
        )
        .unwrap();

    // Com sessão válida, `processo_excluido` produz 404 por id e 200 sem resultado por NUP.
    assert_eq!(
        crate::rotas::responder(
            "GET",
            "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10",
            b"",
            &banco,
            &instalacao,
            CENARIO,
        )
        .estado,
        Estado::NaoEncontrado
    );
    assert_eq!(
        crate::rotas::responder(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisa_rapida",
            b"txtPesquisaRapida=00001.000001%2F2026-01",
            &banco,
            &instalacao,
            CENARIO,
        )
        .estado,
        Estado::Ok
    );

    acesso_sessao::bloquear(&banco, &instalacao, CENARIO).unwrap();

    for (metodo, alvo, corpo) in [
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=arvore_visualizar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=documento_receber&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "POST",
            "/sei/controlador.php?acao=documento_upload_anexo&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_enviar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_excluir&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=acesso_externo_gerenciar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=assinatura_externa_gerenciar&id_procedimento=10&id_documento=21",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=controle_prazo_definir&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_anexar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_relacionar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_sobrestar&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_concluir&id_procedimento=10",
            b"".as_slice(),
        ),
        (
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisa_rapida",
            b"txtPesquisaRapida=00001.000001%2F2026-01".as_slice(),
        ),
    ] {
        let resposta = crate::rotas::responder(metodo, alvo, corpo, &banco, &instalacao, CENARIO);
        assert_eq!(resposta.estado, Estado::AcessoNegado, "{metodo} {alvo}");
    }
}

#[test]
fn upload_ou_corpo_invalido_e_recusado_pela_sessao_antes_de_ler_utf8() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let instalacao = origem();
    acesso_sessao::bloquear(&banco, &instalacao, CENARIO).unwrap();
    let binario = b"\xff\xfe%PDF-1.4\x00";

    for (metodo, alvo) in [
        (
            "POST",
            "/sei/controlador.php?acao=documento_upload_anexo&id_procedimento=10",
        ),
        (
            "POST",
            "/sei/controlador.php?acao=documento_receber&id_procedimento=10",
        ),
        (
            "POST",
            "/sei/editor/editor_processar.php?acao=editor_salvar&id_documento=21",
        ),
        (
            "POST",
            "/sei/controlador_ajax.php?acao_ajax=procedimento_anexacao_verificar",
        ),
    ] {
        let resposta = crate::rotas::responder(metodo, alvo, binario, &banco, &instalacao, CENARIO);
        assert_eq!(resposta.estado, Estado::AcessoNegado, "{metodo} {alvo}");
    }
}

#[test]
fn banco_sem_tabela_de_sessao_falha_fechado_antes_de_qualquer_rota() {
    let banco = Connection::open_in_memory().unwrap();
    let instalacao = origem();

    for (metodo, alvo) in [
        ("GET", "/sei/controlador.php?acao=procedimento_controlar"),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10",
        ),
        (
            "POST",
            "/sei/controlador_ajax.php?acao_ajax=procedimento_anexacao_verificar",
        ),
        (
            "POST",
            "/sei/editor/editor_processar.php?acao=editor_salvar&id_documento=1",
        ),
    ] {
        let resposta = crate::rotas::responder(metodo, alvo, b"", &banco, &instalacao, CENARIO);
        assert_eq!(resposta.estado, Estado::DadosInsuficientes, "{alvo}");
    }

    assert_eq!(
        crate::rotas::responder(
            "GET",
            "/__anti_ies/health",
            b"",
            &banco,
            &instalacao,
            CENARIO
        )
        .estado,
        Estado::Ok
    );
}

#[test]
fn identificacao_ajax_cobre_todas_as_variantes() {
    assert!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo&acao_origem=grupo_unidade_cadastrar"
        )
        .grupo
    );
    assert!(
        !RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo"
        )
        .grupo
    );
    assert!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa"
        )
        .contato
    );
    assert!(
        RotaAjax::identificar("/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_todas")
            .pesquisa
    );
    assert!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223&infra_sistema=100"
        )
        .pesquisa
    );
    assert!(
        RotaAjax::identificar("/sei/controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223")
            .assunto
    );
    assert!(
        RotaAjax::identificar("/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_outras")
            .bloco
    );
    assert!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225"
        )
        .interessado
    );
    assert!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal"
        )
        .hipotese
    );
    assert!(
        RotaAjax::identificar("/sei/controlador_ajax.php?acao_ajax=texto_padrao_auto_completar")
            .texto_padrao
    );
    assert!(
        RotaAjax::identificar("/sei/controlador_ajax.php?acao_ajax=usuario_externo_auto_completar")
            .assinatura_externa
    );
    assert_eq!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=contato_auto_completar_acesso_externo"
        )
        .acesso_externo,
        Some("contato_auto_completar_acesso_externo")
    );
    assert_eq!(
        RotaAjax::identificar(
            "/sei/controlador_ajax.php?acao_ajax=acesso_externo_dados_destinatario"
        )
        .acesso_externo,
        Some("acesso_externo_dados_destinatario")
    );
    let saude = RotaAjax::identificar("/__anti_ies/health");
    assert!(
        !saude.grupo
            && !saude.contato
            && !saude.pesquisa
            && !saude.bloco
            && !saude.interessado
            && !saude.assunto
            && !saude.hipotese
            && !saude.texto_padrao
            && !saude.assinatura_externa
            && saude.acesso_externo.is_none()
    );
}
