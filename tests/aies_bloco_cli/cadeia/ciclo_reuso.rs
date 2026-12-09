//! Compara o ciclo de conclusão e reabertura com e sem a oferta da lista.
use super::*;

const ESCOPO: &str = "&infra_sistema=100000100&infra_unidade_atual=110000001";
const CONTROLE: (&str, &str) = ("GET", "procedimento_controlar");
const LISTA: (&str, &str) = ("GET", "bloco_assinatura_listar");
const FILTRO: (&str, &str) = ("POST", "bloco_assinatura_listar");
const CONCLUIR: (&str, &str) = ("POST", "bloco_assinatura_concluir_sintetico");
const REABRIR: (&str, &str) = ("GET", "bloco_assinatura_reabrir_sintetico");

fn medir(reusar: bool) -> Vec<serde_json::Value> {
    let (mut banco, instalacao) = preparar_conclusao();
    let inicial = Pagina {
        tipo: TIPO,
        total: 1,
        faixa: Some((1, 1)),
        linhas: vec![LinhaBloco {
            numero: ALVO.into(),
            estado: "Gerado".into(),
            descricao: "Bloco do ciclo".into(),
        }],
    };
    blocos::guardar(&mut banco, &instalacao, CENARIO, &inicial).unwrap();
    registrar_detalhe(&mut banco, &instalacao);
    let antes = detalhe(&banco, &instalacao, CENARIO).unwrap();
    let listar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "listar",
        "--tipo",
        "assinatura",
    ];
    let concluir = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "concluir",
        ALVO,
        "--confirmar",
    ];
    let reabrir = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "reabrir",
        ALVO,
        "--confirmar",
    ];
    let comandos = [
        &listar[..],
        &concluir[..6],
        &concluir[..],
        &reabrir[..6],
        &reabrir[..],
    ];
    let fria = [
        CONTROLE, LISTA, CONTROLE, LISTA, CONTROLE, LISTA, CONCLUIR, CONTROLE, LISTA, FILTRO,
        CONTROLE, LISTA, FILTRO, CONTROLE, LISTA, FILTRO, REABRIR, CONTROLE, LISTA,
    ];
    let quente = [
        CONTROLE, LISTA, LISTA, LISTA, CONCLUIR, LISTA, FILTRO, LISTA, FILTRO, LISTA, FILTRO,
        REABRIR, LISTA,
    ];
    let esperadas: &[(&str, &str)] = if reusar { &quente } else { &fria };
    let (banco, saidas, pedidos) = executar_jornada(
        banco,
        &instalacao,
        CENARIO,
        &comandos,
        esperadas.len(),
        reusar.then_some(ESCOPO),
    );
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
    assert_eq!(acoes, esperadas);
    assert_eq!(lista(&banco, &instalacao, CENARIO), inicial);
    assert_eq!(detalhe(&banco, &instalacao, CENARIO), Some(antes));
    saidas
        .iter()
        .map(|saida| {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            json(saida)
        })
        .collect()
}

#[test]
fn lista_da_sessao_reduz_a_conclusao_e_a_reabertura_com_filtro() {
    let fria = medir(false);
    let quente = medir(true);
    assert_eq!(fria, quente);
    assert_eq!(quente[1]["alterado"], false);
    assert_eq!(quente[2]["bloco"]["estado"], "Concluído");
    assert_eq!(quente[2]["alterado"], true);
    assert_eq!(quente[3]["alterado"], false);
    assert_eq!(quente[3]["filtro_consultado"], true);
    assert_eq!(quente[4]["bloco"]["estado"], "Gerado");
    assert_eq!(quente[4]["alterado"], true);
    assert_eq!(quente[4]["filtro_consultado"], true);
}
