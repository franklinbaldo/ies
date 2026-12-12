use super::*;

#[test]
fn agendamento_sem_veiculo_usa_o_id_inicial_publicado() {
    let html = crate::tela_html::HtmlServido::de_teste(
        "<select><option value='7'>Diário</option><option value='007'>Boletim</option></select>",
    );
    let dom = arvore(&html);
    let select = dom.elementos("select").next().unwrap();
    let (id, nome) = escolher_veiculo(select, None, "007").unwrap();
    assert_eq!((id, nome.as_str()), ("007", "Boletim"));
    assert!(escolher_veiculo(select, Some("Boletim"), "007").is_ok());
    assert!(escolher_veiculo(select, Some("Diário"), "007").is_err());
    assert!(escolher_veiculo(select, None, "008").is_err());
}

#[test]
fn veiculo_io_nao_selecionado_e_aceito_enquanto_selecionado_e_recusado() {
    let html_ok = crate::tela_html::HtmlServido::de_teste(
        "<select><option value='null' selected='selected'>&nbsp;</option><option value='1'>DOU</option></select>",
    );
    let dom_ok = arvore(&html_ok);
    let select_ok = dom_ok.elementos("select").next().unwrap();
    assert!(conferir_veiculo_io_desmarcado(select_ok).is_ok());

    let html_err = crate::tela_html::HtmlServido::de_teste(
        "<select><option value='null'>&nbsp;</option><option value='1' selected='selected'>DOU</option></select>",
    );
    let dom_err = arvore(&html_err);
    let select_err = dom_err.elementos("select").next().unwrap();
    assert!(conferir_veiculo_io_desmarcado(select_err).is_err());
}

#[test]
fn previa_exibe_motivo_e_resumo_sem_injetar_linhas() {
    let doc = Documento {
        processo: "007",
        id: "008",
        numero: "0000101",
    };
    let pedido = Pedido {
        data: "29/02/2024".to_string(),
        resumo: "Resumo sintético\nSegunda linha",
        veiculo: None,
        motivo: "Publicação",
    };
    let texto = texto_previa(doc, "Boletim", "Publicação", &pedido);
    assert_eq!(
        texto,
        "Prévia: agendar a publicação do documento 0000101 no veículo Boletim para 29/02/2024. Motivo: \"Publicação\". Resumo: \"Resumo sintético\\nSegunda linha\". Use --confirmar no treinamento."
    );
    assert_eq!(texto.lines().count(), 1);
}
