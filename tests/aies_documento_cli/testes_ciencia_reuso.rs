//! BDD-271-02: A/B do reaproveitamento dos links assinados no escopo da sessão.
//! A ciência ocorre só no anti-IES sintético; nenhuma escrita real no SEI.
use super::*;

fn rodar_ciencia(pasta: &Pasta, index: &str, confirmar: bool) -> Output {
    let mut args = vec!["--json", "documento", "ciente", DOC];
    if confirmar {
        args.push("--confirmar");
    }
    args.extend([index, "__eventos", "__medir"]);
    executar(pasta, &args, 16)
}

fn eventos(pasta: &Pasta) -> Vec<String> {
    fs::read_to_string(pasta.0.join("eventos"))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn conferir_efeito(saida: &Output) -> Value {
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(saida);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["verificado"], true);
    assert_eq!(valor["id_documento"], "42");
    assert_eq!(valor["processo"]["id"], "7");
    assert_eq!(valor["id_atividade"], "42457");
    valor
}

#[test]
fn ciente_compara_indice_desligado_frio_e_quente_na_mesma_sessao() {
    let sem_indice = Pasta::nova();
    let resultado_sem = rodar_ciencia(&sem_indice, "__sem_indice", true);
    let valor_sem = conferir_efeito(&resultado_sem);
    assert_eq!(valor_sem["requisicoes"], 11);
    assert_eq!(
        eventos(&sem_indice),
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET arvore_visualizar",
            "GET documento_ciencia",
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET protocolo_ciencia_listar",
        ]
    );

    let indice_frio = Pasta::nova();
    let resultado_frio = rodar_ciencia(&indice_frio, "__indice", true);
    let valor_frio = conferir_efeito(&resultado_frio);
    assert_eq!(valor_frio["requisicoes"], 8);
    assert_eq!(
        eventos(&indice_frio),
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET arvore_visualizar",
            "GET documento_ciencia",
            "GET procedimento_visualizar",
            "GET protocolo_ciencia_listar",
        ]
    );

    let indice_quente = Pasta::nova();
    let previa = rodar_ciencia(&indice_quente, "__indice", false);
    assert_eq!(previa.status.code(), Some(0));
    assert_eq!(json(&previa)["requisicoes"], 4);
    let resultado_quente = rodar_ciencia(&indice_quente, "__indice", true);
    let valor_quente = conferir_efeito(&resultado_quente);
    assert_eq!(valor_quente["requisicoes"], 5);
    assert_eq!(
        eventos(&indice_quente),
        [
            "GET procedimento_visualizar",
            "GET arvore_visualizar",
            "GET documento_ciencia",
            "GET procedimento_visualizar",
            "GET protocolo_ciencia_listar",
        ]
    );

    for campo in [
        "numero",
        "id_documento",
        "processo",
        "verificado",
        "id_atividade",
    ] {
        assert_eq!(valor_sem[campo], valor_frio[campo], "índice frio: {campo}");
        assert_eq!(
            valor_sem[campo], valor_quente[campo],
            "índice quente: {campo}"
        );
    }
    conferir_links_do_indice(&indice_frio);
    conferir_links_do_indice(&indice_quente);
}

fn conferir_links_do_indice(pasta: &Pasta) {
    let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
    let (arvores, trabalhos, unidades, sessoes): (i64, i64, i64, i64) = banco
        .query_row(
            "SELECT
                sum(acao='procedimento_visualizar'),
                sum(acao='procedimento_trabalhar'),
                count(DISTINCT unidade),
                count(DISTINCT geracao_sessao)
             FROM link_assinado
             WHERE origem=?1 AND objeto='7'
               AND acao IN ('procedimento_visualizar','procedimento_trabalhar')",
            [ORIGEM],
            |linha| Ok((linha.get(0)?, linha.get(1)?, linha.get(2)?, linha.get(3)?)),
        )
        .unwrap();
    assert_eq!((arvores, trabalhos), (1, 1));
    assert_eq!((unidades, sessoes), (1, 1));
}
