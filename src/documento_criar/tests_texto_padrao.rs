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
fn confirmar_texto_padrao_envia_campos_e_confirma() {
    let ajax = format!(
        "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "7".repeat(64)
    );
    let html = cadastro_com_script(&format!(
        "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','{ajax}');\n\
        function submeter(){{\n\
            desabilitarBotaoSalvar(true);\n\
            document.getElementById('hdnFlagDocumentoCadastro').value = '2';\n\
            document.getElementById('frmDocumentoCadastro').submit();\n\
        }}"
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
            texto_padrao: Some("Ofício"),
            modelo: None,
        };
        executar_criacao(sessao, &pedido, indice, rede, true)
    });
    let criado = resultado.expect("confirmação com texto padrão");
    assert!(matches!(
        &criado.estado,
        EstadoCriacao::Criado { numero_sei, .. } if numero_sei == "0000102"
    ));
    let post = pedidos
        .iter()
        .find(|p| p.url.contains("acao=documento_gerar") && p.corpo.is_some())
        .expect("POST criador");
    let corpo = post.corpo.as_deref().unwrap();
    assert!(corpo.contains("rdoTextoInicial=T"), "{corpo}");
    assert!(corpo.contains("txtTextoPadrao=Of%EDcio"), "{corpo}");
    assert!(corpo.contains("hdnIdTextoPadrao=007"), "{corpo}");
}

#[test]
fn previa_texto_padrao_aceita_origem_de_producao() {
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
    let origem = "https://sei.producao.gov.br/sei";
    for (_, corpo, loc) in respostas.iter_mut().flatten() {
        *corpo = corpo.replace(a::ORIGEM, origem);
        if let Some(l) = loc {
            *l = l.replace(a::ORIGEM, origem);
        }
    }
    let (resultado, _) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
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
            texto_padrao: Some("Ofício"),
            modelo: None,
        };
        executar_criacao(&sessao, &pedido, indice, rede, false)
    });
    let previa = resultado.expect("produção autorizada");
    assert_eq!(previa.texto_padrao.unwrap().id, "007");
}

#[test]
fn texto_padrao_com_diacriticos_faz_nova_busca_sem_acentos_quando_vazio() {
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
        "<?xml version='1.0'?><itens><item id='042' descricao='Comunicação'/></itens>".to_owned(),
    ));
    let (resultado, chamadas) = a::rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let pedido = PedidoCriacao {
            nup,
            unidade: None,
            tipo: "Despacho",
            descricao: None,
            nivel: None,
            texto_padrao: Some("Comunicação"),
            modelo: None,
        };
        executar_criacao(sessao, &pedido, indice, rede, false)
    });
    let previa = resultado.expect("fallback sem diacriticos deve resolver texto padrão");
    let tp = previa.texto_padrao.unwrap();
    assert_eq!(tp.id, "042");
    assert_eq!(tp.nome, "Comunicação");
    assert_eq!(chamadas.len(), 7);
    assert!(
        chamadas[6]
            .corpo
            .as_deref()
            .unwrap_or("")
            .contains("palavras_pesquisa=Comunicacao")
    );
}
