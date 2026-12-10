//! Duas leituras que podem aproveitar a mesma árvore de processo.
use super::*;
use iesei::pontos_de_controle::{Observacao, Ponto};

#[test]
fn jornada_de_pontos_e_acessos_na_mesma_unidade() {
    for (primeiro, segundo) in [
        ("pontos-de-controle", "acessos-externos"),
        ("acessos-externos", "pontos-de-controle"),
    ] {
        let (saidas, trilha) = com_bancada(
            Modo::Completa,
            || {
                let (mut banco, origem) = estado(Modo::Desconhecida);
                guardar(
                    &mut banco,
                    &origem,
                    CENARIO,
                    "10",
                    "TESTE",
                    &[item("7", "")],
                )
                .unwrap();
                iesei::pontos_de_controle::guardar(
                    &mut banco,
                    &origem,
                    CENARIO,
                    "10",
                    "TESTE",
                    &Observacao {
                        ponto_atual: Some("1".into()),
                        opcoes: vec![Ponto {
                            id: "1".into(),
                            rotulo: "1 - Iniciado".into(),
                        }],
                        historico: None,
                    },
                )
                .unwrap();
                (banco, origem)
            },
            |chamar| {
                [primeiro, segundo].map(|acao| {
                    chamar(&[
                        "--json",
                        "--unidade",
                        "TESTE",
                        "processo",
                        acao,
                        NUP,
                        "__indice",
                    ])
                })
            },
        );
        let recibos = saidas.map(|saida| {
            assert!(saida.status.success(), "{saida:?}; HTTP {trilha:?}");
            serde_json::from_slice::<Value>(&saida.stdout).unwrap()
        });
        assert_eq!(recibos[0]["requisicoes"], 4, "{trilha:?}");
        assert_eq!(recibos[1]["requisicoes"], 1, "{trilha:?}");
        assert_eq!(trilha.len(), 5, "{trilha:?}");
        let [pontos, acessos] = if primeiro == "pontos-de-controle" {
            [&recibos[0], &recibos[1]]
        } else {
            [&recibos[1], &recibos[0]]
        };
        assert_eq!(pontos["ponto_atual"], "1");
        assert_eq!(acessos["itens"][0]["id"], "7");
        assert!(trilha.iter().all(|evento| evento.starts_with("GET ")));
        eprintln!(
            "{primeiro} → {segundo}: {} requisições; HTTP {trilha:?}",
            trilha.len()
        );
    }
}
