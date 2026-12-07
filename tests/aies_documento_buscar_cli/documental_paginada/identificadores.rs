use super::*;

#[path = "pen3_identificadores.rs"]
mod pen3;

#[derive(Clone, Copy)]
pub(crate) enum Caso {
    Numero,
    Nome,
}

pub(super) fn gravacao(caso: Caso) -> Gravacao {
    let base = Gravacao {
        texto: "",
        ..InstalacaoGravada::Pen3.gravacao()
    };
    match caso {
        Caso::Numero => Gravacao {
            numero_proprio: pen3::TERMO,
            deslocamento_identidades: 400,
            post: &[pen3::POST_NUMERO],
            total: pen3::TOTAL_NUMERO,
            faixas: &[pen3::FAIXA_NUMERO],
            processos: &[pen3::PROCESSOS_NUMERO],
            ..base
        },
        Caso::Nome => Gravacao {
            nome_na_arvore: pen3::TERMO,
            post: &[pen3::POST_NOME],
            total: 0,
            faixas: &[],
            processos: &[],
            ..base
        },
    }
}

#[test]
fn mesmo_valor_no_numero_proprio_e_no_nome_da_arvore_devolve_resultados_distintos() {
    for caso in [Caso::Numero, Caso::Nome] {
        conferir_cli(InstalacaoGravada::Identificador(caso), 0);
    }
}

#[test]
fn dois_identificadores_gravados_no_mesmo_banco_nao_herdam_resultados() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(gravacao(Caso::Numero).origem).unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::DocumentalGravada(InstalacaoGravada::Identificador(Caso::Numero)),
    );
    preparar(
        &mut banco,
        &instalacao,
        InstalacaoGravada::Identificador(Caso::Nome),
    );
    let buscar = |corpo: &str| {
        anti_ies::pesquisa_documento::responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            corpo,
            &banco,
            &instalacao,
            CENARIO,
        )
    };
    let numero = buscar(pen3::POST_NUMERO);
    assert_eq!(numero.estado, anti_ies::Estado::Ok);
    assert_eq!(
        numero
            .corpo
            .matches("class='pesquisaTituloRegistro'")
            .count(),
        pen3::PROCESSOS_NUMERO.len()
    );
    let nome = buscar(pen3::POST_NOME);
    assert_eq!(nome.estado, anti_ies::Estado::Ok);
    assert!(nome.corpo.contains("class='pesquisaSemResultado'"));
    let combinado = pen3::POST_NUMERO.replace(
        "&txtNomeArvoreDocumentoPesquisa=",
        &format!("&txtNomeArvoreDocumentoPesquisa={}", pen3::TERMO),
    );
    assert_ne!(combinado, pen3::POST_NUMERO);
    assert_eq!(
        buscar(&combinado).estado,
        anti_ies::Estado::DadosInsuficientes
    );
}
