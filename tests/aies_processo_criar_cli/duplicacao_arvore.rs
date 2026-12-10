//! Abertura independente da árvore copiada depois da duplicação.
use super::super::{OrigemNaBancada, executar_em_bancada_com_jornada};
use super::{COMANDO, ID_ORIGEM, NUP, observar, preparar, total};
use serde_json::Value;

#[test]
fn duplicacao_guarda_a_arvore_para_abrir_a_copia_na_mesma_sessao() {
    let mut resultados = Vec::new();
    for reusar_indice in [false, true] {
        let mut args = COMANDO.to_vec();
        args.push("--confirmar");
        if !reusar_indice {
            args.push("__sem_indice");
        }
        let (confirmacao, consulta, (escrita, leitura), antes, depois) =
            executar_em_bancada_com_jornada(
                &args,
                false,
                preparar,
                observar,
                |_, _| {},
                OrigemNaBancada {
                    url: super::super::ORIGEM,
                    corpo_post: None,
                },
                |executar, saida, _, _| {
                    let recibo = serde_json::from_slice::<Value>(&saida.stdout).ok()?;
                    let nup = recibo["novo_nup"].as_str()?;
                    let mut ler = vec![
                        "--json",
                        "processo",
                        nup,
                        "--sem-andamentos",
                        "--sem-marcadores",
                        "--sem-propriedades",
                    ];
                    if !reusar_indice {
                        ler.push("__sem_indice");
                    }
                    Some(executar(&ler))
                },
            );
        resultados.push((
            reusar_indice,
            confirmacao,
            consulta,
            escrita,
            leitura,
            antes,
            depois,
        ));
    }

    let totais: Vec<_> = resultados
        .iter()
        .flat_map(|(_, confirmacao, consulta, ..)| {
            [total(Some(confirmacao)), total(consulta.as_ref())]
        })
        .collect();
    let trilhas: Vec<_> = resultados
        .iter()
        .map(|(indice, confirmacao, consulta, escrita, leitura, ..)| {
            format!(
                "índice={indice}: {:?} {:?}; {:?} {:?}",
                total(Some(confirmacao)),
                escrita,
                total(consulta.as_ref()),
                leitura
            )
        })
        .collect();
    assert_eq!(totais, [Some(7), Some(4), Some(7), Some(1)], "{trilhas:?}");

    for (reusar_indice, confirmacao, consulta, escrita, leitura, antes, depois) in resultados {
        assert!(confirmacao.status.success(), "{escrita:?}");
        let recibo: Value = serde_json::from_slice(&confirmacao.stdout).unwrap();
        assert_eq!(recibo["confirmado"], true);
        assert_eq!(recibo["nup"], NUP);
        assert_eq!(recibo["id_procedimento"], ID_ORIGEM);
        assert_eq!(recibo["requisicoes"], escrita.len());
        assert_eq!(escrita.iter().filter(|p| p.starts_with("POST ")).count(), 1);
        let posicao_post = escrita
            .iter()
            .position(|p| p == "POST procedimento_duplicar 200")
            .unwrap();
        assert_eq!(
            &escrita[posicao_post + 1..],
            [
                "GET procedimento_trabalhar 200".to_owned(),
                "GET procedimento_visualizar 200".to_owned(),
            ]
        );

        let consulta = consulta.as_ref().unwrap();
        assert!(
            consulta.status.success(),
            "{} {leitura:?}",
            String::from_utf8_lossy(&consulta.stderr)
        );
        let json: Value = serde_json::from_slice(&consulta.stdout).unwrap();
        assert_eq!(json["numero"], recibo["novo_nup"]);
        assert_eq!(json["id_procedimento"], recibo["novo_id_procedimento"]);
        assert_eq!(json["requisicoes"], leitura.len());
        assert_eq!(
            json["documentos"][0]["numero_sei"],
            recibo["novo_documento"]
        );
        assert_eq!(
            json["documentos"][0]["id_documento"],
            recibo["novo_id_documento"]
        );
        if reusar_indice {
            assert_eq!(leitura, ["GET procedimento_visualizar 200".to_owned()]);
        } else {
            assert_eq!(
                leitura,
                [
                    "GET procedimento_controlar 200".to_owned(),
                    "POST protocolo_pesquisa_rapida 302".to_owned(),
                    "GET procedimento_trabalhar 200".to_owned(),
                    "GET procedimento_visualizar 200".to_owned(),
                ]
            );
        }
        assert_eq!(antes.len(), 1);
        assert_eq!(depois.len(), 2);
        let novo = depois
            .iter()
            .find(|foto| foto.processo.id == recibo["novo_id_procedimento"])
            .unwrap();
        assert_eq!(novo.processo.numero, recibo["novo_nup"]);
        assert_eq!(novo.documentos[0].numero, recibo["novo_documento"]);
        assert_eq!(novo.documentos[0].id_documento, recibo["novo_id_documento"]);
    }
}
