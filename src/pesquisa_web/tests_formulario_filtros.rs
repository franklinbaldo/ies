//! Filtros da pesquisa: tipo, período, assunto e identidade do interessado.
use super::*;

#[test]
fn filtro_de_tipo_exato_e_periodo_usam_mesmo_post() {
    let html = HtmlServido::de_teste(&observado()
        .replace("<option value='null'>-</option></select>",
                 "<option value='null'>-</option><option value='73'>Administrativo</option></select>")
        .replace("<input type='hidden' id='hdnInicio'",
                 "<input type='text' id='txtDataInicio' name='txtDataInicio' value=''><input type='text' id='txtDataFim' name='txtDataFim' value=''><input type='hidden' id='hdnInicio'"));
    let url = url_servida();
    let filtros = FiltrosDaPesquisa {
        tipo: Some("Administrativo"),
        de: crate::unidade_retornos::DataCivil::ler("01/01/2026"),
        ate: crate::unidade_retornos::DataCivil::ler("31/12/2026"),
        ..Default::default()
    };
    let envio = derivar_pesquisa_em_filtrada(
        PesquisarEm::Processos,
        &instalacao(),
        &tela_iso(&url, &html),
        ("UNIDADE TESTE", "0001"),
        filtros,
    )
    .unwrap();
    let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
    assert!(corpo.contains("selTipoProcedimentoPesquisa=73"), "{corpo}");
    assert!(corpo.contains("txtDataInicio=01%2F01%2F2026"), "{corpo}");
    assert!(corpo.contains("txtDataFim=31%2F12%2F2026"), "{corpo}");
}
#[test]
fn filtro_ausente_na_tela_falha_antes_do_post() {
    let url = url_servida();
    let _erro = derivar_pesquisa_em_filtrada(
        PesquisarEm::Processos,
        &instalacao(),
        &tela_iso(&url, &HtmlServido::de_teste(&observado())),
        ("UNIDADE TESTE", "0001"),
        FiltrosDaPesquisa {
            de: crate::unidade_retornos::DataCivil::ler("01/01/2026"),
            ..Default::default()
        },
    )
    .unwrap_err();
}
#[test]
fn assunto_nao_vira_texto_sem_id_de_autocompletar() {
    let url = url_servida();
    let _erro = derivar_pesquisa_em_filtrada(
        PesquisarEm::Processos,
        &instalacao(),
        &tela_iso(&url, &HtmlServido::de_teste(&observado())),
        ("UNIDADE TESTE", "0001"),
        FiltrosDaPesquisa {
            assunto: Some("023.1"),
            ..Default::default()
        },
    )
    .unwrap_err();
}

#[test]
fn interessado_resolvido_emite_identidade_e_papel_exclusivo() {
    let html = observado().replace(
        "<input type='hidden' id='hdnIdContato'",
        "<input type='text' name='txtContato' value=''>\
         <input type='checkbox' name='chkSinInteressado' value='S' checked>\
         <input type='checkbox' name='chkSinRemetente' value='S' checked>\
         <input type='checkbox' name='chkSinDestinatario' value='S' checked>\
         <input type='hidden' id='hdnIdContato'",
    );
    let url = url_servida();
    let filtros = FiltrosDaPesquisa {
        contato: Some(crate::pesquisa_web::filtros::ContatoResolvido {
            id: "007",
            rotulo: "Pessoa Teste",
        }),
        ..Default::default()
    };
    let envio = derivar_pesquisa_em_filtrada(
        PesquisarEm::Processos,
        &instalacao(),
        &tela_iso(&url, &HtmlServido::de_teste(&html)),
        ("UNIDADE TESTE", ""),
        filtros,
    )
    .unwrap();
    let corpo = std::str::from_utf8(envio.corpo()).unwrap();
    let contato: Vec<_> = corpo
        .split('&')
        .filter(|p| {
            p.starts_with("txtContato=")
                || p.starts_with("hdnIdContato=")
                || p.starts_with("chkSin")
        })
        .collect();
    assert_eq!(
        contato,
        [
            "txtContato=Pessoa+Teste",
            "chkSinInteressado=S",
            "hdnIdContato=007"
        ]
    );
    let eco = html
        .replace(
            "name='txtContato' value=''",
            "name='txtContato' value='Pessoa Teste'",
        )
        .replace(
            "name='hdnIdContato' value=''",
            "name='hdnIdContato' value='007'",
        )
        .replace(
            "name='chkSinRemetente' value='S' checked",
            "name='chkSinRemetente' value='S'",
        )
        .replace(
            "name='chkSinDestinatario' value='S' checked",
            "name='chkSinDestinatario' value='S'",
        );
    for alterado in [
        eco.replace("value='007'", "value='7'"),
        eco.replace("value='Pessoa Teste'", "value='Outra'"),
    ] {
        assert_eq!(
            derivar_pagina_em_filtrada(
                PesquisarEm::Processos,
                &instalacao(),
                &tela_iso(&url, &HtmlServido::de_teste(&alterado)),
                ("UNIDADE TESTE", ""),
                10,
                filtros,
            )
            .unwrap_err(),
            ErroPesquisaProtocolo::Filtro(ErroFiltro::IdentidadeDoContatoDiferenteNaPaginacao)
        );
    }
}
