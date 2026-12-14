//! Casos sintéticos da issue #245: oráculo de cenário Todos
//! `tests/test_processo_criar_escolher_tipo_010.py`, sem portar a arquitetura.
use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::processo_concluir::tests_apoio::NUP;
use crate::processo_concluir::tests_apoio::{
    UNIDADE, ambiente, arvore, controle, ok, r302, rodar_com, trabalhar,
};
use crate::propriedades_processo::tests_apoio::{
    acao_da_barra, link_das_propriedades, tela_das_propriedades,
};
use crate::transporte::FalhaTransporte;

const TIPO: &str = "Administração Geral: Ensaio";
pub(super) const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

pub(super) fn tela_controle() -> String {
    controle().replace(
        "</body>",
        &format!(
            "<a href='controlador.php?acao=procedimento_escolher_tipo&infra_hash={HASH}'>Iniciar Processo</a></body>"
        ),
    )
}

pub(super) fn lista(versao_41: bool) -> String {
    let escolha = if versao_41 {
        "<a class='ancoraOpcao' href='#' onclick='escolher(12)'>Administração Geral: Ensaio</a>"
            .to_owned()
    } else {
        format!(
            "<a class='ancoraOpcao' href='controlador.php?acao=procedimento_gerar&amp;id_tipo_procedimento=12&amp;infra_hash={HASH}'>{TIPO}</a>"
        )
    };
    format!(
        "<form id='frmProcedimentoEscolherTipo' method='post' action='controlador.php?acao=procedimento_escolher_tipo&infra_hash={HASH}'>         <input type='hidden' name='hdnIdTipoProcedimento' value=''>         <input type='hidden' name='hdnFiltroTipoProcedimento' value='U'>         </form>         <a onclick=\"exibirTiposProcedimento('U')\">Todos</a>         <table id='tblTipoProcedimento'><tr><td>{escolha}</td></tr></table>"
    )
}

pub(super) fn cadastro() -> String {
    format!(
        "<form id='frmProcedimentoCadastro' method='post' action='controlador.php?acao=procedimento_gerar&infra_hash={HASH}'>         <input type='hidden' name='hdnIdTipoProcedimento' value='12'>         <input type='hidden' name='hdnFlagProcedimentoCadastro' value='0'>         <input type='hidden' name='hdnAssuntos' value=''>         <input type='text' name='txtDescricao' maxlength='250' value=''>         <input type='radio' name='rdoNivelAcesso' value='0' checked>         <input type='radio' name='rdoNivelAcesso' value='1'>         <select name='selAssuntos'><option value='21'>Assunto de Ensaio</option></select>         <select name='selHipoteseLegal'><option value='31'>Base Legal Teste</option></select>         </form>"
    )
}

pub(super) fn pedido(confirmar: bool) -> PedidoCriar<'static> {
    PedidoCriar {
        tipo: TIPO,
        especificacao: "Ensaio automatizado issue 245",
        interessados: &[],
        assuntos: &[],
        observacao: None,
        nivel: crate::dominio::NivelDeCriacao::Publico,
        unidade: None,
        hipotese_legal: None,
        prioridade: None,
        confirmar,
    }
}

pub(super) fn arvore_verificadora() -> String {
    arvore(
        &[UNIDADE],
        &[acao_da_barra(&link_das_propriedades(
            AcaoDoSei::ProcedimentoAlterar,
            "10",
        ))],
    )
}

pub(super) fn propriedades_verificadoras() -> String {
    tela_das_propriedades(NUP, "10")
        .replace("100000002", "12")
        .replace("Tipo Sintetico: Teste", TIPO)
        .replace(
            "Especificação sintética &amp; teste",
            "Ensaio automatizado issue 245",
        )
}

#[test]
fn lista_marcada_completa_sem_opcoes_e_recusada_sem_aplicar_filtro() {
    let amb = ambiente();
    let pagina = lista(true).replace(
        "<a class='ancoraOpcao' href='#' onclick='escolher(12)'>Administração Geral: Ensaio</a>",
        "",
    );
    let (resultado, pedidos) = rodar_com(
        &amb,
        vec![ok(tela_controle()), ok(pagina)],
        |sessao, _, _, rede| {
            criar(
                sessao.origem,
                sessao.url_do_controle,
                sessao.cookie,
                &pedido(true),
                rede,
            )
        },
    );
    assert!(matches!(
        resultado,
        Err(ErroCriar::Lista(
            crate::processo_criar_lista::ErroListaDeTipos::ListaIncompleta
        ))
    ));
    assert_eq!(pedidos.len(), 2);
    assert!(pedidos.iter().all(|pedido| pedido.metodo == "GET"));
}

/// Caso de Todos `tests/test_processo_criar_escolher_tipo_010.py`: prévia 4.0
#[test]
fn previa_40_nao_tem_post_criador() {
    let amb = ambiente();
    let respostas = vec![ok(tela_controle()), ok(lista(false)), ok(cadastro())];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(false),
            rede,
        )
    });
    let realizado = resultado.unwrap();
    assert!(!realizado.confirmado);
    assert_eq!(realizado.requisicoes, 3);
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|req| req.metodo == "GET"));
}

/// Caso de Todos `tests/test_processo_criar_escolher_tipo_010.py`: escolha 4.1
#[test]
fn previa_41_envia_so_escolha_nao_criacao() {
    let amb = ambiente();
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(true)),
        r302(&format!(
            "controlador.php?acao=procedimento_gerar&infra_hash={HASH}"
        )),
        ok(cadastro()),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(false),
            rede,
        )
    });
    let feito = resultado.unwrap();
    assert_eq!(feito.requisicoes, 4);
    assert_eq!(requests.len(), 4);
    assert_eq!(
        requests.iter().filter(|req| req.metodo == "POST").count(),
        1
    );
    assert!(requests.iter().all(|req| {
        req.metodo != "POST" || req.url.contains("acao=procedimento_escolher_tipo")
    }));
}

/// Caso de Todos `tests/test_processo_criar_escolher_tipo_010.py`: confirma 4.0
#[test]
fn confirma_40_com_uma_escrita_e_duas_leituras_de_verificacao() {
    let amb = ambiente();
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(false)),
        ok(cadastro()),
        r302(&format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento=10&infra_hash={HASH}"
        )),
        ok(trabalhar()),
        ok(arvore_verificadora()),
        ok(propriedades_verificadoras()),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(true),
            rede,
        )
    });
    let feito = resultado.unwrap();
    assert!(feito.confirmado);
    assert!(feito.nup.is_some());
    assert_eq!(feito.requisicoes, 7);
    assert_eq!(requests.len(), 7);
    assert_eq!(
        requests.iter().filter(|req| req.metodo == "POST").count(),
        1
    );
}

/// Caso de Todos `tests/test_processo_criar_escolher_tipo_010.py`: falha da escrita
#[test]
fn falha_de_transporte_depois_do_post_eh_incerta_e_nao_repete() {
    let amb = ambiente();
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(false)),
        ok(cadastro()),
        Err(FalhaTransporte::Rede),
        ok(tela_controle()),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(true),
            rede,
        )
    });
    let erro = resultado.unwrap_err();
    let diagnostico = erro.diagnostico_apos_post().unwrap();
    assert_eq!(diagnostico.candidatos_observados, Some(Vec::new()));
    assert_eq!(requests.len(), 5);
    assert_eq!(
        requests.iter().filter(|req| req.metodo == "POST").count(),
        1
    );
}

/// Um interessado não resolvido deve recusar antes da escrita criadora.
#[test]
fn interessado_nao_resolvido_nao_cria() {
    let amb = ambiente();
    let interessados = vec!["Pessoa fictícia".to_owned()];
    let pedido = PedidoCriar {
        tipo: TIPO,
        especificacao: "Ensaio automatizado issue 245",
        interessados: &interessados,
        assuntos: &[],
        observacao: None,
        nivel: crate::dominio::NivelDeCriacao::Publico,
        unidade: None,
        hipotese_legal: None,
        prioridade: None,
        confirmar: true,
    };
    let respostas = vec![ok(tela_controle()), ok(lista(false)), ok(cadastro())];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido,
            rede,
        )
    });
    assert!(matches!(
        resultado,
        Err(ErroCriar::Interessado(
            crate::processo_criar_interessados::ErroInteressado::InteressadoControlesAusentes
        ))
    ));
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|req| req.metodo == "GET"));
}

/// Origem: Todos `tests/test_cadastro_010.py` — interessado resolvido
/// pela consulta que a tela publica, sem escrita criadora na prévia.
#[test]
fn previa_com_interessado_unico_conferido_por_ajax() {
    let amb = ambiente();
    let interessados = vec!["Pessoa de Teste".to_owned()];
    let pedido = PedidoCriar {
        tipo: TIPO,
        especificacao: "Ensaio de interessado",
        interessados: &interessados,
        assuntos: &[],
        observacao: None,
        nivel: crate::dominio::NivelDeCriacao::Publico,
        unidade: None,
        hipotese_legal: None,
        prioridade: None,
        confirmar: false,
    };
    let cadastro = cadastro().replace(
        "</form>",
        "<input type='hidden' name='hdnInteressadosProcedimento' value=''>         <input type='text' name='txtInteressadoProcedimento'>         <select name='selInteressadosProcedimento'></select>         </form>",
    ) + &format!(
        "\n<script>\nobjAutoCompletarInteressadoRI1225 = new infraAjaxAutoCompletar('hdnIdInteressadoProcedimento','txtInteressadoProcedimento','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&infra_hash={HASH}');\n</script>"
    );
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(false)),
        ok(cadastro),
        ok(
            "<?xml version='1.0'?><itens><item id='77' descricao='Pessoa de Teste'/></itens>"
                .to_owned(),
        ),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido,
            rede,
        )
    });
    let feito = resultado.unwrap();
    assert_eq!(feito.interessados, vec!["Pessoa de Teste"]);
    assert!(!feito.confirmado);
    assert_eq!(feito.requisicoes, 4);
    assert_eq!(
        requests.iter().filter(|req| req.metodo == "POST").count(),
        1
    );
    assert!(
        requests[3]
            .url
            .contains("acao_ajax=contato_auto_completar_contexto_RI1225")
    );
}

/// Revisão da #249: a recusa HTTP do GET preserva o erro e o status do SEI.
#[test]
fn recusa_http_do_get_preserva_status_e_nao_segue() {
    let amb = ambiente();
    let respostas = vec![
        ok(tela_controle()),
        Err(FalhaTransporte::Status(
            crate::transporte::StatusHttpRecusado::sem_mensagem(503),
        )),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(true),
            rede,
        )
    });
    let erro = resultado.expect_err("recusa HTTP");
    assert_eq!(erro.status_http().map(|s| s.status), Some(503));
    assert_eq!(requests.len(), 2);
}

/// Caso de Todos `tests/test_processo_criar_escolher_tipo_010.py` @323eb01:
/// a versão 4.1 exige um POST de seleção (só abre cadastro) e somente
/// um POST criador. Após esse segundo POST, há duas leituras de verificação.
#[test]
fn confirma_41_com_post_de_escolha_e_post_criador_unicos() {
    let amb = ambiente();
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(true)),
        r302(&format!(
            "controlador.php?acao=procedimento_gerar&infra_hash={HASH}"
        )),
        ok(cadastro()),
        r302(&format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento=10&infra_hash={HASH}"
        )),
        ok(trabalhar()),
        ok(arvore_verificadora()),
        ok(propriedades_verificadoras()),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido(true),
            rede,
        )
    });
    let feito = resultado.unwrap();
    assert!(feito.confirmado);
    assert!(feito.nup.is_some());
    assert_eq!(feito.requisicoes, 8);
    assert_eq!(requests.len(), 8);
    assert_eq!(
        requests.iter().filter(|req| req.metodo == "POST").count(),
        2
    );
    assert!(requests[2].url.contains("acao=procedimento_escolher_tipo"));
    assert!(requests[4].url.contains("acao=procedimento_gerar"));
    assert!(requests[5..].iter().all(|req| req.metodo == "GET"));
}

#[test]
fn observacao_recusa_cadastro_sem_textarea_antes_do_post() {
    let amb = ambiente();
    let pedido = PedidoCriar {
        observacao: Some("Linha 1"),
        ..pedido(true)
    };
    let respostas = vec![ok(tela_controle()), ok(lista(false)), ok(cadastro())];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido,
            rede,
        )
    });
    assert!(matches!(
        resultado,
        Err(ErroCriar::Cadastro(
            ErroCadastro::ObservacaoNaoPublicadaNoCadastro
        ))
    ));
    assert_eq!(requests.len(), 3);
    assert!(requests.iter().all(|r| r.metodo == "GET"));
}

#[test]
fn observacao_valida_envia_crlf_e_confere_lf_na_releitura() {
    let amb = ambiente();
    let pedido = PedidoCriar {
        observacao: Some("Linha 1\nLinha 2"),
        ..pedido(true)
    };
    let cadastro_com_obs = cadastro().replace(
        "</form>",
        "<textarea id='txaObservacoes' name='txaObservacoes'></textarea></form>",
    );
    let props_com_obs =
        propriedades_verificadoras().replace("Observação sintética", "Linha 1\r\nLinha 2");
    let respostas = vec![
        ok(tela_controle()),
        ok(lista(false)),
        ok(cadastro_com_obs),
        r302(&format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento=10&infra_hash={HASH}"
        )),
        ok(trabalhar()),
        ok(arvore_verificadora()),
        ok(props_com_obs),
    ];
    let (resultado, requests) = rodar_com(&amb, respostas, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido,
            rede,
        )
    });
    let feito = resultado.expect("observacao verificada");
    assert_eq!(feito.observacao.as_deref(), Some("Linha 1\nLinha 2"));
    let post = requests[3].corpo.as_deref().unwrap();
    assert!(
        post.contains("txaObservacoes=Linha+1%0D%0ALinha+2"),
        "{post}"
    );

    // Se a releitura divergir na observacao, falha com PropriedadesDivergentes.
    let amb = ambiente();
    let cadastro_com_obs = cadastro().replace(
        "</form>",
        "<textarea id='txaObservacoes' name='txaObservacoes'></textarea></form>",
    );
    let respostas_divergentes = vec![
        ok(tela_controle()),
        ok(lista(false)),
        ok(cadastro_com_obs),
        r302(&format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento=10&infra_hash={HASH}"
        )),
        ok(trabalhar()),
        ok(arvore_verificadora()),
        ok(propriedades_verificadoras()),
    ];
    let (erro, _) = rodar_com(&amb, respostas_divergentes, |sessao, _, _, rede| {
        criar(
            sessao.origem,
            sessao.url_do_controle,
            sessao.cookie,
            &pedido,
            rede,
        )
    });
    assert!(matches!(
        erro,
        Err(ErroCriar::VerificacaoAposPost(interna))
            if matches!(
                interna.as_ref(),
                ErroCriar::ProvaDaCriacao(erro_fluxo::ProvaDaCriacao::PropriedadesDivergentes)
            )
    ));
}

#[path = "tests_fluxo_limites.rs"]
mod tests_fluxo_limites;
