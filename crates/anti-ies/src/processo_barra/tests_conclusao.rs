//! A tela e o Salvar de concluir pelo despachante, com o SQLite efêmero.
use super::*;
use crate::rotas;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::ProcessoSimulado;

const CENARIO: &str = "concluir-tela";
const URL: &str = "/sei/controlador.php?acao=procedimento_concluir&acao_origem=procedimento_concluir&id_procedimento=10&arvore=1";
const SALVAR: &str = "hdnInfraTipoPagina=2&sbmSalvar=Salvar&rdoConcluir=S&txtPrazoReaberturaProgramada=&txtDiasReaberturaProgramada=&hdnIdProtocolos=10&hdnIdProcedimentoDestino=";

fn fixture(abertas: &[&str]) -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut banco,
        &origem,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "TESTE".into(),
            aberto_em: abertas.iter().map(ToString::to_string).collect(),
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    (banco, origem)
}

fn aberto_em(banco: &Connection, origem: &Instalacao) -> Vec<String> {
    processos::ler(banco, origem, CENARIO, "10")
        .unwrap()
        .unwrap()
        .aberto_em
}

fn pedir(banco: &Connection, origem: &Instalacao, metodo: &str, corpo: &str) -> Resposta {
    rotas::responder(metodo, URL, corpo.as_bytes(), banco, origem, CENARIO)
}

#[test]
fn tela_publica_o_formulario_sem_mutar() {
    let (banco, origem) = fixture(&["TESTE"]);
    let tela = pedir(&banco, &origem, "GET", "");
    assert_eq!(tela.estado, Estado::Ok);
    assert!(tela.corpo.contains(r#"id="frmDesentranharDocumento""#));
    assert!(tela.corpo.contains(r#"name="hdnIdProtocolos" value="10""#));
    assert_eq!(aberto_em(&banco, &origem), ["TESTE"]);
}

#[test]
fn salvar_remove_so_a_unidade_da_sessao_e_redireciona_a_arvore() {
    let (banco, origem) = fixture(&["OUTRA", "TESTE"]);
    let resposta = pedir(&banco, &origem, "POST", SALVAR);
    assert_eq!(resposta.estado, Estado::Redirecionamento);
    assert_eq!(
        resposta.localizacao.as_deref(),
        Some(
            "controlador.php?acao=arvore_visualizar&acao_origem=procedimento_concluir&atualizar_arvore=1&id_procedimento=10&arvore=1"
        )
    );
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA"]);
    let repeticao = pedir(&banco, &origem, "POST", SALVAR);
    assert_eq!(repeticao.estado, Estado::RequisicaoInvalida);
    assert_eq!(
        pedir(&banco, &origem, "GET", "").estado,
        Estado::RequisicaoInvalida
    );
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA"]);
}

#[test]
fn arvore_relida_mostra_sem_andamentos_e_sem_concluir_na_barra() {
    let (banco, origem) = fixture(&["TESTE"]);
    assert_eq!(
        pedir(&banco, &origem, "POST", SALVAR).estado,
        Estado::Redirecionamento
    );
    assert_eq!(aberto_em(&banco, &origem), Vec::<String>::new());
    let arvore = rotas::responder(
        "GET",
        "/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10",
        b"",
        &banco,
        &origem,
        CENARIO,
    );
    assert_eq!(arvore.estado, Estado::Ok);
    assert!(
        arvore
            .corpo
            .contains("Processo não possui andamentos abertos."),
        "{}",
        arvore.corpo
    );
    assert!(!arvore.corpo.contains("procedimento_concluir"));
}

#[test]
fn corpo_fora_do_observado_nao_escreve() {
    let (banco, origem) = fixture(&["TESTE"]);
    for corpo in [
        SALVAR.replace("rdoConcluir=S", "rdoConcluir=V"),
        SALVAR.replace("hdnIdProtocolos=10", "hdnIdProtocolos=11"),
        SALVAR.replace(
            "txtDiasReaberturaProgramada=",
            "txtDiasReaberturaProgramada=5",
        ),
        SALVAR.replace("&hdnIdProcedimentoDestino=", ""),
        format!("{SALVAR}&rdoConcluir=S"),
        format!("{SALVAR}&chkSinDiasUteisReaberturaProgramada=on"),
    ] {
        assert_eq!(
            pedir(&banco, &origem, "POST", &corpo).estado,
            Estado::RequisicaoInvalida,
            "{corpo}"
        );
        assert_eq!(aberto_em(&banco, &origem), ["TESTE"]);
    }
}

#[test]
fn reabertura_publicada_reabre_e_atribui_uma_vez() {
    let (banco, origem) = fixture(&["OUTRA"]);
    banco
        .execute(
            "INSERT INTO sessao_usuario (origem, cenario, usuario) VALUES (?1, ?2, 'operador')",
            rusqlite::params![origem.url_base(), CENARIO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO processo_atribuicao_observada
             (origem, cenario, id_procedimento, unidade, login_atual)
             VALUES (?1, ?2, '10', 'TESTE', '')",
            rusqlite::params![origem.url_base(), CENARIO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO processo_atribuicao_opcao
             (origem, cenario, id_procedimento, unidade, id_usuario, login, nome)
             VALUES (?1, ?2, '10', 'TESTE', '1', 'operador', 'Operador')",
            rusqlite::params![origem.url_base(), CENARIO],
        )
        .unwrap();
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let arvore = "/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10";
    let no =
        format!("/sei/controlador.php?acao=arvore_visualizar&id_procedimento=10&infra_hash={hash}");
    let escrita = format!(
        "/sei/controlador.php?acao=procedimento_reabrir&id_procedimento=10&infra_hash={hash}"
    );
    let pedir =
        |metodo: &str, alvo: &str| rotas::responder(metodo, alvo, b"", &banco, &origem, CENARIO);
    assert!(pedir("GET", arvore).corpo.contains("reabrirProcesso();"));
    assert!(
        pedir("GET", &no)
            .corpo
            .contains("var linkReabrirProcesso = '")
    );
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA"]);
    assert_eq!(pedir("POST", &escrita).estado, Estado::MetodoNaoPermitido);
    assert_eq!(pedir("GET", &escrita).estado, Estado::Ok);
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA", "TESTE"]);
    let atribuicao = iesei::atribuicoes::ler(&banco, &origem, CENARIO, "10", "TESTE")
        .unwrap()
        .unwrap();
    assert_eq!(atribuicao.login_atual, "operador");
    let relida = pedir("GET", arvore);
    assert!(!relida.corpo.contains("reabrirProcesso();"));
    assert!(relida.corpo.contains("operador"));
    assert_eq!(pedir("GET", &escrita).estado, Estado::RequisicaoInvalida);
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA", "TESTE"]);
}

#[test]
fn reabertura_sem_usuario_observado_nao_e_oferecida() {
    let (banco, origem) = fixture(&["OUTRA"]);
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let arvore = "/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10";
    let escrita = format!(
        "/sei/controlador.php?acao=procedimento_reabrir&id_procedimento=10&infra_hash={hash}"
    );
    let pedir = |alvo: &str| rotas::responder("GET", alvo, b"", &banco, &origem, CENARIO);
    assert!(!pedir(arvore).corpo.contains("reabrirProcesso();"));
    assert_eq!(pedir(&escrita).estado, Estado::RequisicaoInvalida);
    assert_eq!(aberto_em(&banco, &origem), ["OUTRA"]);
}
