//! Hipótese sintética, não replay de requisição original.
use super::*;

#[test]
fn previa_texto_padrao_consulta_id_sem_post_criador() {
    let ajax = format!(
        "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "7".repeat(64)
    );
    let html = cadastro_com_script(&format!(
        "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','{ajax}');"
    ))
    .replace(
        "</form>",
        r#"<input type="radio" name="rdoTextoInicial" value="T">
        <input type="text" name="txtTextoPadrao">
        <input type="hidden" name="hdnIdTextoPadrao"></form>"#,
    );
    let amb = a::ambiente();
    let mut respostas = a::abertura(arvore_inicial());
    respostas.push(a::ok(lista_de_tipos()));
    respostas.push(a::ok(html));
    respostas.push(a::ok(
        "<?xml version='1.0'?><itens><item id='007' descricao='Ofício'/></itens>".to_owned(),
    ));
    let origem = "https://sei.test/sei";
    for (_, html, _) in respostas.iter_mut().flatten() {
        *html = html.replace(a::ORIGEM, origem);
    }
    let (resultado, pedidos) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let controle = sessao.url_do_controle.replace(a::ORIGEM, origem);
        let sessao = crate::processo_obter::SessaoDoProcesso {
            url_do_controle: &controle,
            origem,
            cookie: sessao.cookie,
        };
        let pedido = PedidoCriacao {
            nup,
            unidade: None,
            tipo: "Despacho",
            descricao: None,
            nivel: None,
            hipotese_legal: None,
            texto_padrao: Some("Ofício"),
            modelo: None,
        };
        executar_criacao(&sessao, &pedido, indice, rede, false)
    });
    let previa = resultado.unwrap();
    assert!(matches!(previa.estado, EstadoCriacao::Previa));
    let texto = previa.texto_padrao.unwrap();
    assert_eq!(texto.id, "007");
    assert_eq!(texto.nome, "Ofício");
    let mut esperados = pedidos_antes_da_escrita();
    esperados.push(a::post(&url(&ajax), "palavras_pesquisa=Of%EDcio"));
    for pedido in &mut esperados {
        pedido.url = pedido.url.replace(a::ORIGEM, origem);
    }
    assert_eq!(pedidos, esperados);
}

#[test]
fn confirmar_texto_padrao_envia_rdo_t_nome_e_id_na_bancada() {
    let ajax = format!(
        "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "7".repeat(64)
    );
    let html = cadastro_com_script(&format!(
        "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','{ajax}');"
    ))
    .replace(
        "</form>",
        r#"<input type="radio" name="rdoTextoInicial" value="T">
        <input type="radio" name="rdoTextoInicial" value="D">
        <input type="radio" name="rdoTextoInicial" value="N" checked="checked">
        <input type="text" name="txtTextoPadrao">
        <input type="hidden" name="hdnIdTextoPadrao" value=""></form>"#,
    );
    let amb = a::ambiente();
    let mut respostas = a::abertura(arvore_inicial());
    respostas.push(a::ok(lista_de_tipos()));
    respostas.push(a::ok(html));
    respostas.push(a::ok(
        "<?xml version='1.0'?><itens><item id='007' descricao='Ofício'/></itens>".to_owned(),
    ));
    respostas.push(a::r302(
        "controlador.php?acao=documento_visualizar&id_documento=22",
    ));
    respostas.push(a::ok(arvore_verificadora(1)));
    let (resultado, pedidos) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let pedido = PedidoCriacao {
            nup,
            unidade: None,
            tipo: "Despacho",
            descricao: None,
            nivel: Some(crate::dominio::NivelDeAcesso::Publico),
            hipotese_legal: None,
            texto_padrao: Some("Ofício"),
            modelo: None,
        };
        executar_criacao(sessao, &pedido, indice, rede, true)
    });
    let criado = resultado.unwrap();
    assert!(
        matches!(criado.estado, EstadoCriacao::Criado { ref numero_sei, .. } if numero_sei == "0000102")
    );
    let post_cad = pedidos.iter().rfind(|p| p.metodo == "POST").unwrap();
    let corpo = post_cad.corpo.as_deref().unwrap();
    assert!(corpo.contains("rdoTextoInicial=T"), "{corpo}");
    assert!(corpo.contains("hdnIdTextoPadrao=007"), "{corpo}");
    assert!(corpo.contains("txtTextoPadrao=Of%EDcio"), "{corpo}");
}

#[test]
fn texto_padrao_acentuado_faz_fallback_para_trecho_ascii_exigindo_nome_exato() {
    let ajax = format!(
        "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "7".repeat(64)
    );
    let html = cadastro_com_script(&format!(
        "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','{ajax}');"
    ))
    .replace(
        "</form>",
        r#"<input type="radio" name="rdoTextoInicial" value="T">
        <input type="text" name="txtTextoPadrao">
        <input type="hidden" name="hdnIdTextoPadrao"></form>"#,
    );
    let amb = a::ambiente();
    let mut respostas = a::abertura(arvore_inicial());
    respostas.push(a::ok(lista_de_tipos()));
    respostas.push(a::ok(html));
    respostas.push(a::ok("<?xml version='1.0'?><itens></itens>".to_owned()));
    respostas.push(a::ok(
        "<?xml version='1.0'?><itens><item id='1' descricao='Comunicação'/></itens>".to_owned(),
    ));
    let (resultado, pedidos) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let pedido = PedidoCriacao {
            nup,
            unidade: None,
            tipo: "Despacho",
            descricao: None,
            nivel: None,
            hipotese_legal: None,
            texto_padrao: Some("Comunicação"),
            modelo: None,
        };
        executar_criacao(sessao, &pedido, indice, rede, false)
    });
    let texto = resultado.unwrap().texto_padrao.unwrap();
    assert_eq!(texto.id, "1");
    assert_eq!(texto.nome, "Comunicação");
    assert!(
        pedidos
            .iter()
            .any(|p| p.corpo.as_deref() == Some("palavras_pesquisa=Comunica"))
    );
}

#[test]
fn texto_padrao_curto_com_diacriticos_faz_busca_sem_acentos_quando_vazio() {
    let ajax = format!(
        "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_hash={}",
        "7".repeat(64)
    );
    let html = cadastro_com_script(&format!(
        "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','{ajax}');"
    ))
    .replace(
        "</form>",
        r#"<input type="radio" name="rdoTextoInicial" value="T">
        <input type="text" name="txtTextoPadrao">
        <input type="hidden" name="hdnIdTextoPadrao"></form>"#,
    );
    let amb = a::ambiente();
    let mut respostas = a::abertura(arvore_inicial());
    respostas.push(a::ok(lista_de_tipos()));
    respostas.push(a::ok(html));
    respostas.push(a::ok("<?xml version='1.0'?><itens></itens>".to_owned()));
    respostas.push(a::ok(
        "<?xml version='1.0'?><itens><item id='42' descricao='Ação'/></itens>".to_owned(),
    ));
    let (resultado, pedidos) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let pedido = PedidoCriacao {
            nup,
            unidade: None,
            tipo: "Despacho",
            descricao: None,
            nivel: None,
            hipotese_legal: None,
            texto_padrao: Some("Ação"),
            modelo: None,
        };
        executar_criacao(sessao, &pedido, indice, rede, false)
    });
    let texto = resultado.unwrap().texto_padrao.unwrap();
    assert_eq!(texto.id, "42");
    assert_eq!(texto.nome, "Ação");
    assert!(
        pedidos
            .iter()
            .any(|p| p.corpo.as_deref() == Some("palavras_pesquisa=Acao"))
    );
}
