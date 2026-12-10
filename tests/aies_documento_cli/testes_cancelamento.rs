//! BDD-273-01/02 preexistentes: CLI real → TLS local → anti-IES → SQLite.
use super::*;

#[test]
fn bdd_273_01_cli_previa_sem_cancelar_documento() {
    let pasta = Pasta::nova();
    let saida = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "cancelar",
            DOC,
            "--motivo",
            "Teste ficticio",
        ],
        5, // pesquisa, tela, árvore, formulário; nenhum POST.
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    let previa = json(&saida);
    assert_eq!(previa["numero"], DOC);
    assert_eq!(previa["motivo"], "Teste ficticio");
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    assert_eq!(previa["requisicoes"], 5);
}

#[test]
fn bdd_273_02_cli_um_cancelamento_com_releitura_e_sem_retry() {
    conferir_cancelamento_com_releitura(&[], false, false);
}

#[test]
fn cli_cancela_documento_e_rele_a_arvore_do_processo_informado() {
    conferir_cancelamento_com_releitura(&["--processo", NUP_DO_DOCUMENTO], false, false);
}

#[test]
fn cli_cancelar_com_unidade_explicitamente_conferida_rele_arvore_publicada() {
    conferir_cancelamento_com_releitura(&[], true, false);
}

#[test]
fn cli_cancelar_com_unidade_explicita_e_indice_vazio_rele_arvore_publicada() {
    conferir_cancelamento_com_releitura(&[], true, true);
}

#[test]
fn cli_cancelar_com_unidade_faz_fallback_se_a_arvore_direta_expira() {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "documento",
        "--unidade",
        "TESTE",
        "cancelar",
        DOC,
        "--motivo",
        "Teste ficticio",
        "--confirmar",
        "__sem_indice",
        "__expirada_410",
        "__eventos",
        "__medir",
    ];
    let saida = executar_com_indisponivel(&pasta, &args, 9, 6);
    assert!(
        saida.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let feito = json(&saida);
    assert_eq!(feito["confirmado"], true);
    assert_eq!(feito["unidade"], "TESTE");
    assert_eq!(feito["requisicoes"], 9);
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        eventos.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_cancelar",
            "POST documento_cancelar",
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
}

#[test]
fn cli_cancelar_com_unidade_nao_reabre_se_a_arvore_responde_503() {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "documento",
        "--unidade",
        "TESTE",
        "cancelar",
        DOC,
        "--motivo",
        "Teste ficticio",
        "--confirmar",
        "__sem_indice",
        "__eventos",
        "__medir",
    ];
    let saida = executar_com_indisponivel(&pasta, &args, 7, 6);
    assert_eq!(saida.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&saida.stderr).contains("status: 503"));
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        eventos.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_cancelar",
            "POST documento_cancelar",
            "GET procedimento_visualizar",
        ]
    );
}

fn conferir_cancelamento_com_releitura(
    processo: &[&str],
    unidade_explicita: bool,
    indice_vazio: bool,
) {
    let pasta = Pasta::nova();
    if !processo.is_empty() {
        let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
        registrar_processo_do_documento(&banco, &instalacao);
    }
    let mut args = vec!["--json", "documento"];
    args.extend_from_slice(processo);
    if unidade_explicita {
        args.extend(["--unidade", "TESTE"]);
    }
    args.extend(["cancelar", DOC, "--motivo", "Teste ficticio", "--confirmar"]);
    args.push(if indice_vazio {
        "__indice"
    } else {
        "__sem_indice"
    });
    args.extend(["__eventos", "__medir"]);
    let requisicoes = 7;
    let confirmacao = executar(&pasta, &args, requisicoes);
    assert_eq!(
        confirmacao.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&confirmacao.stderr),
        String::from_utf8_lossy(&confirmacao.stdout),
    );
    let feito = json(&confirmacao);
    assert_eq!(feito["numero"], DOC);
    assert_eq!(feito["motivo"], "Teste ficticio");
    if unidade_explicita {
        assert_eq!(feito["unidade"], "TESTE");
    }
    assert_eq!(feito["confirmado"], true);
    assert_eq!(feito["alterado"], true);
    assert_eq!(feito["reconciliado_por_leitura"], true);
    assert_eq!(feito["requisicoes"], requisicoes);
    assert!(feito.get("falha_do_envio").is_none());
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    let mut esperados = vec![
        "GET procedimento_controlar",
        "POST protocolo_pesquisa_rapida",
        "GET procedimento_trabalhar",
        "GET procedimento_visualizar",
        "GET documento_cancelar",
        "POST documento_cancelar",
    ];
    esperados.push("GET procedimento_visualizar");
    assert_eq!(eventos.lines().collect::<Vec<_>>(), esperados);
}

/// A confirmação da CLI altera o mesmo SQLite usado pelas rotas do anti-IES.
/// Prova técnica complementar ao BDD-273-02: a árvore posterior deixa de
/// oferecer cancelar, e uma nova tentativa não substitui o motivo original.
#[test]
fn bdd_273_02_estado_cancelado_persiste_entre_cli_arvore_e_formulario() {
    use iesei::cancelamento_documento::{self, Situacao};

    let pasta = Pasta::nova();
    let motivo = "Cancelamento ficticio original";
    let saida = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "cancelar",
            DOC,
            "--motivo",
            motivo,
            "--confirmar",
            "__sem_indice",
            "__medir",
        ],
        7,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "a escrita inicial não foi confirmada: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["alterado"], true);

    // Esta leitura do SQLite não passa pelo renderizador HTML nem pelo
    // parser da CLI: é uma expectativa independente do efeito persistido.
    let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let estado = || cancelamento_documento::consultar(&banco, &origem, CENARIO, "42", "7").unwrap();
    assert_eq!(
        estado(),
        Some(Situacao::Cancelado {
            motivo: motivo.into()
        })
    );

    let arvore = anti_ies::documento_arvore::responder(
        "GET",
        "/sei/controlador.php?acao=procedimento_visualizar&id_documento=42&id_procedimento=7",
        &banco,
        &origem,
        CENARIO,
    );
    assert_eq!(arvore.estado, anti_ies::Estado::Ok);
    assert!(arvore.corpo.contains("documento_cancelado.svg"));
    assert!(arvore.corpo.contains(motivo));
    assert!(!arvore.corpo.contains("Cancelar Documento"));

    let alvo = "/sei/controlador.php?acao=documento_cancelar&id_procedimento=7&id_documento=42";
    let formulario =
        anti_ies::documento_cancelar::responder("GET", alvo, "", &banco, &origem, CENARIO);
    assert_eq!(formulario.estado, anti_ies::Estado::MetodoNaoPermitido);

    // Mesmo um POST sintético direto não cancela duas vezes nem troca o
    // motivo, porque o servidor consulta o estado persistido primeiro.
    let repeticao = anti_ies::documento_cancelar::responder(
        "POST",
        alvo,
        "hdnInfraTipoPagina=2&sbmSalvar=Salvar&txaMotivo=Outro",
        &banco,
        &origem,
        CENARIO,
    );
    assert_eq!(repeticao.estado, anti_ies::Estado::MetodoNaoPermitido);
    assert_eq!(
        estado(),
        Some(Situacao::Cancelado {
            motivo: motivo.into()
        })
    );
}
/// Regressão técnica do BDD-273-01/02: o texto da CLI é opaco. O form
/// urlencoded deve conservar Unicode, espaços, quebra de linha e caracteres
/// reservados, sem normalização pelo IES nem pelo anti-IES.
#[test]
fn bdd_273_02_motivo_opaco_sobrevive_previa_post_e_sqlite() {
    use iesei::cancelamento_documento::{self, Situacao};

    let pasta = Pasta::nova();
    let motivo = "  Revisão\nnecessária & conferência=1 + \"literal\"  ";
    let args = ["--json", "documento", "cancelar", DOC, "--motivo", motivo];
    let previa = executar(&pasta, &args, 5);
    assert_eq!(
        previa.status.code(),
        Some(0),
        "prévia falhou: {}",
        String::from_utf8_lossy(&previa.stderr)
    );
    assert_eq!(json(&previa)["motivo"], motivo);
    assert_eq!(json(&previa)["alterado"], false);

    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let banco = Connection::open(&caminho).unwrap();
    assert_eq!(
        cancelamento_documento::consultar(&banco, &origem, CENARIO, "42", "7").unwrap(),
        Some(Situacao::Disponivel)
    );
    drop(banco);

    let confirmado = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "cancelar",
            DOC,
            "--motivo",
            motivo,
            "--confirmar",
            "__sem_indice",
            "__medir",
        ],
        7,
    );
    assert_eq!(
        confirmado.status.code(),
        Some(0),
        "confirmação falhou: {}",
        String::from_utf8_lossy(&confirmado.stderr)
    );
    let resultado = json(&confirmado);
    assert_eq!(resultado["motivo"], motivo);
    assert_eq!(resultado["alterado"], true);
    assert_eq!(resultado["reconciliado_por_leitura"], true);
    assert_eq!(resultado["requisicoes"], 7);

    let banco = Connection::open(&caminho).unwrap();
    assert_eq!(
        cancelamento_documento::consultar(&banco, &origem, CENARIO, "42", "7").unwrap(),
        Some(Situacao::Cancelado {
            motivo: motivo.into()
        })
    );
}

#[test]
fn cli_cancela_documento_com_unidade_conferida_e_arvore_guardada() {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "documento",
        "cancelar",
        DOC,
        "--motivo",
        "Teste ficticio",
    ];
    let mut aquecer = args.to_vec();
    aquecer.extend(["__indice", "__medir"]);
    let previa_fria = json(&executar(&pasta, &aquecer, 16));
    assert_eq!(previa_fria["confirmado"], false);
    assert_eq!(previa_fria["requisicoes"], 5);

    let previa_quente = json(&executar(&pasta, &aquecer, 16));
    assert_eq!(previa_quente["confirmado"], false);
    assert_eq!(previa_quente["requisicoes"], 3);

    let mut confirmar = args.to_vec();
    confirmar.extend(["--confirmar", "__indice", "__eventos", "__medir"]);
    let feito = json(&executar(&pasta, &confirmar, 16));
    assert_eq!(feito["confirmado"], true);
    assert_eq!(feito["alterado"], true);
    assert_eq!(feito["reconciliado_por_leitura"], true);
    assert_eq!(feito["motivo"], previa_fria["motivo"]);
    assert_eq!(feito["requisicoes"], 5);
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        eventos.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_cancelar",
            "POST documento_cancelar",
            "GET procedimento_visualizar",
        ]
    );
}
