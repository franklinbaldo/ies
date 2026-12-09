use super::*;
use crate::testes_ciencia_processo::executar_rastreando;

#[test]
fn inclusao_documental_reusa_lista_sem_reaproveitar_o_detalhe() {
    let listar = ["--json", "bloco", "listar", "--tipo", "assinatura"];
    let previa = ["--json", "bloco", "incluir", BLOCO, "--documento", DOC];
    let mut confirmar = previa.to_vec();
    confirmar.push("--confirmar");
    let lista = "GET bloco_assinatura_listar";
    let detalhe = format!("GET rel_bloco_protocolo_listar {BLOCO}");
    let controle = "GET procedimento_controlar";
    let post = "POST bloco_escolher";
    let mut totais = Vec::new();
    let mut recibos = Vec::new();
    for reusar in [false, true] {
        let pasta = Pasta::nova();
        preparar(&pasta);
        let (saida, trilha_lista) = executar_rastreando(&pasta, &listar, None, Some(reusar));
        assert!(saida.status.success(), "{saida:?}");
        assert_eq!(trilha_lista, [controle, lista]);

        let (saida, trilha_previa) = executar_rastreando(&pasta, &previa, None, Some(reusar));
        assert!(saida.status.success(), "{saida:?}; {trilha_previa:?}");
        let previa = json(&saida);
        assert_eq!(previa["requisicoes"], trilha_previa.len());
        assert_eq!(previa["alterado"], false);
        assert!(!trilha_previa.iter().any(|pedido| pedido == post));

        let (saida, trilha_confirmacao) =
            executar_rastreando(&pasta, &confirmar, None, Some(reusar));
        assert!(saida.status.success(), "{saida:?}; {trilha_confirmacao:?}");
        let confirmado = json(&saida);
        assert_eq!(confirmado["requisicoes"], trilha_confirmacao.len());
        assert_eq!(confirmado["alterado"], true);
        assert_eq!(
            trilha_confirmacao
                .iter()
                .filter(|pedido| *pedido == post)
                .count(),
            1
        );
        let releitura = if reusar {
            vec![post, lista, detalhe.as_str()]
        } else {
            vec![post, controle, lista, detalhe.as_str()]
        };
        assert!(
            trilha_confirmacao
                .ends_with(&releitura.into_iter().map(str::to_owned).collect::<Vec<_>>()),
            "{trilha_confirmacao:?}"
        );
        let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
        let bloco = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
            .unwrap()
            .unwrap();
        assert_eq!(bloco.total, 2);
        assert_eq!(
            bloco
                .itens
                .iter()
                .filter(|item| item.documento.as_deref() == Some(DOC))
                .count(),
            1
        );
        totais.push((trilha_previa.len(), trilha_confirmacao.len()));
        recibos.push([previa, confirmado].map(|mut recibo| {
            recibo.as_object_mut().unwrap().remove("requisicoes");
            recibo
        }));
    }
    assert_eq!(recibos[0], recibos[1]);
    assert_eq!(totais[0], (8, 12));
    assert_eq!(totais[1].1, 7, "confirmação aquecida na main");
    assert!(
        totais[1].0 < totais[0].0 && totais[1].1 < totais[0].1,
        "{totais:?}"
    );
}
