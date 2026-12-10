use super::*;

const NOVA: &str = "Especificação conferida com o cadastro relido";
const PREVIA: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "processo",
    "alterar",
    NUP,
    "--especificacao",
    NOVA,
];
const ABERTURA_FRIA: &[&str] = &[
    "GET procedimento_controlar 200",
    "GET procedimento_trabalhar 200",
    "GET procedimento_visualizar 200",
];
const ABERTURA_QUENTE: &[&str] = &[
    "GET procedimento_trabalhar 200",
    "GET procedimento_visualizar 200",
];
const FORMULARIO: &[&str] = &["GET procedimento_alterar 200"];
const SALVAR: &[&str] = &["POST procedimento_alterar 302"];
const RELEITURA: &[&str] = &["GET arvore_visualizar 200", "GET procedimento_alterar 200"];

fn json(saida: &Output, trilha: &[String]) -> serde_json::Value {
    assert!(
        saida.status.success(),
        "{}: {trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn medir_alteracao_com_link_de_trabalho_da_mesma_unidade() {
    let confirmar = [PREVIA, &["--confirmar"]].concat();
    let sem_indice = [confirmar.as_slice(), &["__sem_indice"]].concat();
    let (fria, _, fria_trilha, fria_antes, fria_depois) =
        executar_em_bancada(&sem_indice, false, false, banco_com_processo, observar);
    let fria = json(&fria, &fria_trilha);
    assert_eq!(fria["requisicoes"], 7, "{fria_trilha:?}");
    assert_eq!(
        fria_trilha,
        [ABERTURA_FRIA, FORMULARIO, SALVAR, RELEITURA].concat()
    );

    let (previa, quente, (trilha_previa, trilha_quente), antes, depois) =
        executar_em_bancada_com_jornada(
            PREVIA,
            false,
            banco_com_processo,
            observar,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM,
                corpo_post: None,
            },
            |executar, primeira, _, trilha| {
                let inicio = trilha.lock().unwrap().len();
                let resultado = executar(PREVIA);
                let pedidos = trilha.lock().unwrap();
                let resultado = json(&resultado, &pedidos[inicio..]);
                let primeira = json(primeira, &pedidos[..inicio]);
                assert_eq!(resultado["requisicoes"], 3, "{pedidos:?}");
                assert_eq!(
                    resultado["especificacao_anterior"],
                    primeira["especificacao_anterior"]
                );
                drop(pedidos);
                Some(executar(&confirmar))
            },
        );
    let previa = json(&previa, &trilha_previa);
    assert_eq!(previa["requisicoes"], 4, "{trilha_previa:?}");
    assert_eq!(trilha_previa, [ABERTURA_FRIA, FORMULARIO].concat());
    let quente = json(&quente.unwrap(), &trilha_quente);
    assert_eq!(quente["requisicoes"], 6, "{trilha_quente:?}");
    assert_eq!(
        trilha_quente,
        [
            ABERTURA_QUENTE,
            FORMULARIO,
            ABERTURA_QUENTE,
            FORMULARIO,
            SALVAR,
            RELEITURA
        ]
        .concat()
    );
    for campo in [
        "numero",
        "id_procedimento",
        "especificacao_anterior",
        "especificacao_pedida",
        "alterado",
    ] {
        assert_eq!(quente[campo], fria[campo]);
    }
    assert_eq!(antes, fria_antes);
    assert_eq!(depois, fria_depois);
    let mut esperado = antes;
    esperado.especificacao = NOVA.to_owned();
    assert_eq!(depois, esperado);
}

#[test]
fn redirecionamento_de_outro_processo_cai_no_fallback_sem_repetir_post() {
    let args = [
        "--json",
        "--unidade",
        "TESTE",
        "processo",
        "alterar",
        NUP,
        "--especificacao",
        "Forçar fallback da releitura",
        "--confirmar",
    ];
    let (saida, _, trilha, antes, depois) =
        executar_em_bancada(&args, false, false, banco_com_processo, observar);
    let resultado = json(&saida, &trilha);
    assert_eq!(
        trilha,
        [
            ABERTURA_FRIA,
            FORMULARIO,
            SALVAR,
            ABERTURA_QUENTE,
            FORMULARIO
        ]
        .concat()
    );
    assert_eq!(resultado["requisicoes"], 8, "{trilha:?}");
    assert_eq!(
        trilha
            .iter()
            .filter(|passo| passo.starts_with("POST procedimento_alterar "))
            .count(),
        1,
        "{trilha:?}"
    );
    assert_eq!(
        resultado["especificacao_pedida"],
        "Forçar fallback da releitura"
    );
    assert_eq!(depois.especificacao, "Forçar fallback da releitura");
    assert_eq!(antes.especificacao, "Cadastro anterior");
}
