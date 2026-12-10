use super::*;

#[test]
fn unidade_explicita_reaproveita_arvore_fresca_na_releitura_com_ou_sem_indice() {
    use crate::indice_local::IndiceLocal;

    let inicial = || arvore_do_documento('N', &[]);
    let assinada = || arvore_do_documento('S', &[caneta_da_sessao(CARGO)]);
    let respostas = || {
        com(
            ate_a_tela(inicial()),
            vec![ok(resposta_aceita()), ok(assinada())],
        )
    };
    for indice_ligado in [false, true] {
        let mut ambiente = ambiente();
        if !indice_ligado {
            ambiente.indice = IndiceLocal::desligado();
        }
        let (resultado, feitos) = rodar_assinar_com_unidade(&ambiente, true, respostas());
        let resultado = resultado.unwrap();
        assert_eq!(resultado.requisicoes, 7, "indice_ligado={indice_ligado}");
        assert!(matches!(
            resultado.resultado,
            super::super::ResultadoDaAssinatura::Comprovada { assinatura_depois, .. }
                if assinatura_depois == da_sessao(CARGO)
        ));
        assert_eq!(feitos, pedidos_da_escrita());
    }

    let ambiente_quente = ambiente();
    let (previa, feitos) =
        rodar_assinar_com_unidade(&ambiente_quente, false, ate_a_tela(inicial()));
    assert_eq!(previa.unwrap().requisicoes, 5);
    assert_eq!(feitos, pedidos_ate_a_tela());

    let (quente, feitos) = rodar_assinar_com_unidade(
        &ambiente_quente,
        true,
        vec![
            ok(trabalhar()),
            ok(inicial()),
            ok(tela_do_documento_50(ID, ID_DOC)),
            ok(tela_padrao()),
            ok(resposta_aceita()),
            ok(assinada()),
        ],
    );
    assert_eq!(quente.unwrap().requisicoes, 6);
    assert_eq!(
        feitos,
        [
            get(&absoluta(&trabalhar_controle(ID))),
            get(&url_arvore()),
            get(&url_da_tela_do_documento()),
            get(&url_de_assinar()),
            post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA),
            get(&url_arvore()),
        ]
    );
}

#[test]
fn releitura_de_unidade_explicita_recusada_refaz_abertura_pelo_trabalho() {
    let ambiente = {
        let mut ambiente = ambiente();
        ambiente.indice = crate::indice_local::IndiceLocal::desligado();
        ambiente
    };
    let escopo = "infra_sistema=100000100&infra_unidade_atual=110000001";
    let pesquisa = format!(
        "controlador.php?acao=protocolo_pesquisa_rapida&{escopo}&infra_hash={}",
        "b".repeat(64)
    );
    let trabalho = format!(
        "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisa_rapida&id_documento={ID_DOC}&{escopo}&infra_hash={}",
        "c".repeat(64)
    );
    let formulario = format!(
        "<form id=\"frmProtocoloPesquisaRapida\" method=\"post\" action=\"{pesquisa}\">\
         <input type=\"text\" id=\"txtPesquisaRapida\" name=\"txtPesquisaRapida\"></form>"
    );
    let controle_com_pesquisa = controle().replace("</body>", &format!("{formulario}</body>"));
    let inicial = arvore_do_documento('N', &[]);
    let assinada = arvore_do_documento('S', &[caneta_da_sessao(CARGO)]);
    let respostas = com(
        ate_a_tela(inicial),
        vec![
            ok(resposta_aceita()),
            r302(&url_arvore()),
            ok(controle_com_pesquisa),
            r302(&trabalho),
            ok(trabalhar()),
            ok(assinada),
        ],
    );
    let (resultado, feitos) = rodar_assinar_com_unidade(&ambiente, true, respostas);
    let resultado = resultado.unwrap();
    assert_eq!(resultado.requisicoes, 11);
    assert!(matches!(
        resultado.resultado,
        super::super::ResultadoDaAssinatura::Comprovada { assinatura_depois, .. }
            if assinatura_depois == da_sessao(CARGO)
    ));
    let mut esperados = pedidos_ate_a_tela();
    esperados.push(post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA));
    esperados.push(get(&url_arvore()));
    esperados.push(get(&url_controle()));
    esperados.push(post(
        &absoluta(&pesquisa),
        &format!("txtPesquisaRapida={DOC}"),
    ));
    esperados.push(get(&absoluta(&trabalho)));
    esperados.push(get(&url_arvore()));
    assert_eq!(feitos, esperados);
    assert_eq!(
        feitos
            .iter()
            .filter(|pedido| {
                pedido.metodo == "POST" && pedido.url.contains("acao=documento_assinar")
            })
            .count(),
        1
    );
}
