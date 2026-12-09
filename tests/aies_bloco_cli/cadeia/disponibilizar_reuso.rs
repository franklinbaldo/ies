//! Reuse the validated signature-block offer after the confirmed POST.
use super::*;

const ESCOPO: &str = "&infra_sistema=100000100&infra_unidade_atual=110000001";
const CONTROLE: (&str, &str) = ("GET", "procedimento_controlar");
const LISTA: (&str, &str) = ("GET", "bloco_assinatura_listar");
const ALTERAR: (&str, &str) = ("GET", "bloco_assinatura_alterar");
const DETALHE: (&str, &str) = ("GET", "rel_bloco_protocolo_listar");
const DISPONIBILIZAR: (&str, &str) = ("GET", "bloco_assinatura_disponibilizar_sintetico");
const POST: (&str, &str) = ("POST", "bloco_assinatura_disponibilizar_sintetico");

#[test]
fn disponibilizar_reusa_lista_com_escopo_publicado_apos_post() {
    let (db, instalacao) = preparar();
    let (db, saida, pedidos) = executar_cli_com_escopo(
        db,
        &instalacao,
        CENARIO,
        &[
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "disponibilizar",
            ALVO,
            "--confirmar",
        ],
        9,
        Some(ESCOPO),
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(pedidos.len(), 9);
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert_eq!(
        lista(&db, &instalacao, CENARIO).linhas[0].estado,
        "Disponibilizado"
    );
    for unidade in ["a", "b"] {
        assert_eq!(
            lista(&db, &instalacao, unidade).linhas[0].estado,
            "Recebido"
        );
    }
}

fn medir_jornada(reusar: bool) -> Medicao {
    let (db, instalacao) = preparar();
    let listar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "listar",
        "--tipo",
        "assinatura",
    ];
    let previa = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "disponibilizar",
        ALVO,
    ];
    let confirmar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "disponibilizar",
        ALVO,
        "--confirmar",
    ];
    let comandos = [&listar[..], &previa[..], &confirmar[..]];
    let frio = [
        CONTROLE,
        LISTA,
        CONTROLE,
        LISTA,
        ALTERAR,
        DETALHE,
        DISPONIBILIZAR,
        CONTROLE,
        LISTA,
        ALTERAR,
        DETALHE,
        DISPONIBILIZAR,
        POST,
        CONTROLE,
        LISTA,
        ALTERAR,
        DETALHE,
    ];
    let quente = [
        CONTROLE,
        LISTA,
        LISTA,
        ALTERAR,
        DETALHE,
        DISPONIBILIZAR,
        LISTA,
        ALTERAR,
        DETALHE,
        DISPONIBILIZAR,
        POST,
        LISTA,
        ALTERAR,
        DETALHE,
    ];
    let esperados: &[(&str, &str)] = if reusar { &quente } else { &frio };
    let etapas = if reusar {
        (
            esperados[..2].len(),
            esperados[2..6].len(),
            esperados[6..].len(),
        )
    } else {
        (
            esperados[..2].len(),
            esperados[2..7].len(),
            esperados[7..].len(),
        )
    };
    assert_eq!(etapas, if reusar { (2, 4, 8) } else { (2, 5, 10) });
    let (db, saidas, pedidos) = executar_jornada(
        db,
        &instalacao,
        CENARIO,
        &comandos,
        esperados.len(),
        reusar.then_some(ESCOPO),
    );
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let acoes: Vec<_> = pedidos
        .iter()
        .map(|pedido| {
            let (metodo, alvo) = pedido.split_once(' ').unwrap();
            let acao = alvo
                .split_once("?acao=")
                .unwrap()
                .1
                .split(['&', ' '])
                .next()
                .unwrap();
            (metodo, acao)
        })
        .collect();
    assert_eq!(acoes, esperados);
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    if reusar {
        assert!(
            pedidos
                .iter()
                .filter(|p| p.contains("acao=bloco_assinatura_listar"))
                .all(|p| p.contains("infra_sistema=100000100")
                    && p.contains("infra_unidade_atual=110000001"))
        );
    }

    Medicao {
        saidas: saidas.iter().map(json).collect(),
        pedidos: pedidos.len(),
        geradora: lista(&db, &instalacao, CENARIO).linhas[0].estado.clone(),
        receptores: [
            lista(&db, &instalacao, "a").linhas[0].estado.clone(),
            lista(&db, &instalacao, "b").linhas[0].estado.clone(),
        ],
    }
}

struct Medicao {
    saidas: Vec<serde_json::Value>,
    pedidos: usize,
    geradora: String,
    receptores: [String; 2],
}

#[test]
fn listar_previa_confirmar_reusa_oferta_na_jornada_completa() {
    let fria = medir_jornada(false);
    let quente = medir_jornada(true);
    assert_eq!(fria.pedidos, 17);
    assert_eq!(quente.pedidos, 14);
    assert_eq!(fria.saidas, quente.saidas);
    assert_eq!(fria.geradora, "Disponibilizado");
    assert_eq!(fria.receptores, ["Recebido", "Recebido"]);
    let lista = &quente.saidas[0]["lista"];
    assert_eq!(lista["itens"][0]["estado"], "Gerado");
    let previa = &quente.saidas[1];
    assert_eq!(previa["bloco"], ALVO);
    assert_eq!(previa["unidade"], "GERADORA");
    assert_eq!(previa["antes"], "Gerado");
    assert_eq!(previa["pretendido"], "Disponibilizado");
    assert_eq!(previa["disponibilizado"], false);
    let recibo = &quente.saidas[2];
    assert_eq!(recibo["bloco"], ALVO);
    assert_eq!(recibo["unidade"], "GERADORA");
    assert_eq!(recibo["antes"], "Gerado");
    assert_eq!(recibo["pretendido"], "Disponibilizado");
    assert_eq!(recibo["disponibilizado"], true);
    assert_eq!(quente.geradora, "Disponibilizado");
    assert_eq!(quente.receptores, ["Recebido", "Recebido"]);
}
