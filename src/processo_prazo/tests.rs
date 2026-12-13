use super::*;

#[test]
fn destino_com_par_sem_igual_ou_id_repetido_recusa_com_a_causa() {
    let html = |action: &str| {
        format!("<form id='frmControlePrazoCadastro' action='{action}' method='post'></form>")
    };
    assert_eq!(
        ler_tela(
            &crate::tela_html::HtmlServido::de_teste(&html(
                "controlador.php?acao=controle_prazo_definir&amp;lixo&amp;id_procedimento=12"
            )),
            "12"
        ),
        Err(ErroPrazo::ConsultaDoDestinoIlegivel(
            ErroConsultaDoControlador::ParSemIgual
        ))
    );
    assert_eq!(
        ler_tela(
            &crate::tela_html::HtmlServido::de_teste(&html(
                "controlador.php?acao=controle_prazo_definir&amp;id_procedimento=12&amp;id_procedimento=12"
            )),
            "12"
        ),
        Err(ErroPrazo::ChaveDoDestinoIlegivel(
            ErroParametroDaUrl::ParametroRepetido("id_procedimento")
        ))
    );
}

#[test]
fn dias_viram_data_certa_na_releitura_da_unb() {
    let d = |s| DataCivil::ler(s).unwrap();
    let tela_de = |estado, uteis_marcado| TelaDoPrazo {
        estado,
        valor_dos_uteis: "on".to_owned(),
        uteis_publicado: true,
        uteis_marcado,
    };
    // 10/11/2026 UTC; o SEI (09/11 em Brasília) gravou 19/11/2026.
    let hoje = dias_civis(d("10/11/2026")).unwrap();
    let dez = PedidoDePrazo::Dias {
        dias: 10,
        uteis: false,
    };
    for aceita in ["19/11/2026", "20/11/2026", "21/11/2026"] {
        assert!(
            releitura_confirma(&dez, &tela_de(EstadoDoPrazo::Data(d(aceita)), false), hoje),
            "{aceita}"
        );
    }
    for recusada in ["18/11/2026", "22/11/2026", "29/10/2026"] {
        assert!(
            !releitura_confirma(
                &dez,
                &tela_de(EstadoDoPrazo::Data(d(recusada)), false),
                hoje
            ),
            "{recusada}"
        );
    }
    assert!(releitura_confirma(
        &dez,
        &tela_de(EstadoDoPrazo::Dias(10), false),
        hoje
    ));
    assert!(!releitura_confirma(
        &dez,
        &tela_de(EstadoDoPrazo::Dias(10), true),
        hoje
    ));
    assert!(!releitura_confirma(
        &dez,
        &tela_de(EstadoDoPrazo::SemPrazo, false),
        hoje
    ));
    let dez_uteis = PedidoDePrazo::Dias {
        dias: 10,
        uteis: true,
    };
    assert!(releitura_confirma(
        &dez_uteis,
        &tela_de(EstadoDoPrazo::Data(d("24/11/2026")), false),
        hoje
    ));
    assert!(!releitura_confirma(
        &dez_uteis,
        &tela_de(EstadoDoPrazo::Data(d("20/11/2026")), false),
        hoje
    ));
    assert!(releitura_confirma(
        &dez_uteis,
        &tela_de(EstadoDoPrazo::Dias(10), true),
        hoje
    ));
    let ate = PedidoDePrazo::Ate(d("19/11/2026"));
    assert!(releitura_confirma(
        &ate,
        &tela_de(EstadoDoPrazo::Data(d("19/11/2026")), false),
        hoje
    ));
    assert!(!releitura_confirma(
        &ate,
        &tela_de(EstadoDoPrazo::Data(d("20/11/2026")), false),
        hoje
    ));
    assert_eq!(dias_civis(d("01/01/1970")), Some(0));
    assert_eq!(
        dias_civis(d("01/03/2024")).unwrap() - dias_civis(d("28/02/2024")).unwrap(),
        2
    );
}

// Fixture sintética da forma observada na UnB, sem URL de sessão real.
fn tela(opcao: &str, data: &str) -> String {
    let radio = |valor| if opcao == valor { " checked" } else { "" };
    format!(
        "<html><body><form id='frmControlePrazoCadastro' method='post' \
         action='controlador.php?acao=controle_prazo_definir&id_procedimento=10&infra_hash=SINTETICO'>\
         <input type='hidden' name='hdnInfraTipoPagina' value='2'>\
         <button type='submit' name='sbmDefinirControlePrazo' value='Salvar'>Salvar</button>\
         <input type='radio' name='rdoPrazo' value='1'{}>\
         <input type='text' name='txtPrazo' value='{data}'>\
         <input type='radio' name='rdoPrazo' value='2'{}>\
         <input type='text' name='txtDias' value=''>\
         <input type='checkbox' name='chkSinDiasUteis'>\
         <input type='radio' name='rdoPrazo' value='3'{}>\
         <input type='hidden' name='hdnIdControlePrazo' value=''>\
         <input type='hidden' name='hdnIdProcedimentos' value='10'>\
         </form></body></html>",
        radio("1"),
        radio("2"),
        radio("3"),
    )
}

// Casos de Todos tests/test_ciclo_prazo_010.py @323eb01.
#[test]
fn pedido_data_bissexta_valida_e_data_inexistente_recusada() {
    let bissexta = DataCivil::ler("29/02/2028").unwrap();
    assert_eq!(data_do_prazo("29/02/2028"), Ok(bissexta));
    assert_eq!(
        interpretar_pedido(Some(bissexta), None, false, false),
        Ok(PedidoDePrazo::Ate(bissexta))
    );
    assert_eq!(data_do_prazo("29/02/2027"), Err(ErroPrazo::DataInvalida));
}

#[test]
fn opcoes_exclusivas_e_dias_positivos() {
    assert_eq!(
        interpretar_pedido(None, None, false, false),
        Ok(PedidoDePrazo::Ler)
    );
    assert_eq!(
        interpretar_pedido(None, None, false, true),
        Ok(PedidoDePrazo::Excluir)
    );
    assert_eq!(
        interpretar_pedido(None, Some(15), false, false),
        Ok(PedidoDePrazo::Dias {
            dias: 15,
            uteis: false,
        })
    );
    assert_eq!(
        interpretar_pedido(None, Some(5), true, false),
        Ok(PedidoDePrazo::Dias {
            dias: 5,
            uteis: true,
        })
    );
    assert_eq!(
        interpretar_pedido(None, None, true, false),
        Err(ErroPrazo::OpcoesIncompativeis)
    );
    assert_eq!(
        interpretar_pedido(
            Some(DataCivil::ler("15/11/2026").unwrap()),
            Some(3),
            false,
            false
        ),
        Err(ErroPrazo::OpcoesIncompativeis)
    );
    assert_eq!(
        interpretar_pedido(None, Some(0), false, false),
        Err(ErroPrazo::DiasInvalidos)
    );
}

#[test]
fn tela_le_prazo_atual_sem_escrita_e_concluido() {
    let lida = ler_tela(
        &crate::tela_html::HtmlServido::de_teste(&tela("1", "30/10/2026")),
        "10",
    )
    .unwrap();
    assert_eq!(
        lida.estado,
        EstadoDoPrazo::Data(DataCivil::ler("30/10/2026").unwrap())
    );
    assert!(lida.uteis_publicado);
    assert!(!lida.uteis_marcado);
    assert_eq!(
        ler_tela(
            &crate::tela_html::HtmlServido::de_teste(&tela("3", "")),
            "10"
        )
        .unwrap()
        .estado,
        EstadoDoPrazo::Concluido
    );
    assert_eq!(
        ler_tela(
            &crate::tela_html::HtmlServido::de_teste(&tela("", "")),
            "10"
        )
        .unwrap()
        .estado,
        EstadoDoPrazo::SemPrazo
    );
}

#[test]
fn radio_de_prazo_marcado_sem_valor_nao_e_sem_prazo() {
    let html = tela("1", "30/10/2026").replace(
        "name='rdoPrazo' value='1' checked",
        "name='rdoPrazo' checked",
    );
    assert_eq!(
        ler_tela(&crate::tela_html::HtmlServido::de_teste(&html), "10"),
        Err(ErroPrazo::PrazoAtualIlegivel)
    );
}

#[test]
fn dois_radios_de_prazo_marcados_nao_escolhem_o_ultimo() {
    let html = tela("1", "30/10/2026").replace(
        "name='rdoPrazo' value='3'",
        "name='rdoPrazo' value='3' checked",
    );
    assert_eq!(
        ler_tela(&crate::tela_html::HtmlServido::de_teste(&html), "10"),
        Err(ErroPrazo::PrazoAtualIlegivel)
    );
}

#[test]
fn tela_le_prazo_em_dias_sem_inferir_data_de_calendario() {
    let por_dias = tela("2", "").replace("name='txtDias' value=''", "name='txtDias' value='15'");
    assert_eq!(
        ler_tela(&crate::tela_html::HtmlServido::de_teste(&por_dias), "10")
            .unwrap()
            .estado,
        EstadoDoPrazo::Dias(15)
    );
}

#[test]
fn processo_estranho_falha_fechado() {
    assert_eq!(
        ler_tela(
            &crate::tela_html::HtmlServido::de_teste(&tela("1", "30/10/2026")),
            "11"
        ),
        Err(ErroPrazo::OutroProcesso)
    );
}

#[test]
fn dias_limpam_data_anterior_e_enviam_uteis_somente_quando_pedidos() {
    assert_eq!(
        campos_do_pedido(
            &PedidoDePrazo::Dias {
                dias: 15,
                uteis: false,
            },
            "on"
        ),
        vec![
            ("rdoPrazo", "2".to_owned()),
            ("txtPrazo", String::new()),
            ("txtDias", "15".to_owned())
        ]
    );
    assert_eq!(
        campos_do_pedido(
            &PedidoDePrazo::Dias {
                dias: 5,
                uteis: true,
            },
            "S"
        ),
        vec![
            ("rdoPrazo", "2".to_owned()),
            ("txtPrazo", String::new()),
            ("txtDias", "5".to_owned()),
            ("chkSinDiasUteis", "S".to_owned())
        ]
    );
    assert_eq!(
        campos_do_pedido(
            &PedidoDePrazo::Ate(DataCivil::ler("15/11/2026").unwrap()),
            "on"
        ),
        vec![
            ("rdoPrazo", "1".to_owned()),
            ("txtPrazo", "15/11/2026".to_owned()),
            ("txtDias", String::new())
        ]
    );
}
