use super::*;

#[test]
fn vincula_alvos_confirmados_e_conserva_os_demais_trechos() {
    let html = concat!(
        r#"<p title="12345678 > texto">CPF <b>12345678</b>. Ver &amp; 12345678, 99999999</p>"#,
        r#"<p>00001.000002/2026-15 e 1234<i>5678</i>.</p>"#,
        r#"<span hidden>12345678</span><script>12345678</script>"#,
        r#"<p><a class="ancoraSei" id="lnkSei44">87654321</a> 11111111</p>"#,
    );
    let destino = Destino {
        numero: "11111111",
        nup: "00001.000001/2026-00",
        id_documento: "51",
    };
    let mut consultas = Vec::new();
    let plano = vincular_com(html, &destino, |tipo, numero| {
        consultas.push((tipo, numero.to_owned()));
        Ok(match (tipo, numero) {
            (Tipo::Documento, "12345678") => Ok("42".to_owned()),
            (Tipo::Processo, "00001.000002/2026-15") => Ok("19".to_owned()),
            _ => Err((
                EstadoDaReferencia::Inacessivel,
                "a unidade não oferece acesso",
            )),
        })
    })
    .unwrap();
    assert_eq!(
        consultas,
        [
            (Tipo::Documento, "12345678".to_owned()),
            (Tipo::Documento, "99999999".to_owned()),
            (Tipo::Processo, "00001.000002/2026-15".to_owned()),
        ]
    );
    assert_eq!(plano.html.matches(r#"id="lnkSei42""#).count(), 1);
    assert_eq!(plano.html.matches(r#"id="lnkSei19""#).count(), 1);
    assert!(plano.html.contains(r#"title="12345678 > texto""#));
    assert!(plano.html.contains("CPF <b>12345678</b>"));
    assert!(plano.html.contains("1234<i>5678</i>"));
    assert!(plano.html.contains(", 99999999</p>"));
    assert!(
        plano
            .html
            .contains(r#"<span hidden>12345678</span><script>12345678</script>"#)
    );
    assert!(
        plano
            .html
            .contains(r#"<a class="ancoraSei" id="lnkSei44">87654321</a> 11111111"#)
    );

    let registros = plano.referencias.unwrap();
    let registros: Vec<_> = registros
        .iter()
        .map(|r| (r.texto.as_str(), r.estado, r.ocorrencias, r.vinculadas))
        .collect();
    assert_eq!(
        registros,
        [
            ("12345678", EstadoDaReferencia::Vinculada, 2, 1),
            ("99999999", EstadoDaReferencia::Inacessivel, 1, 0),
            ("00001.000002/2026-15", EstadoDaReferencia::Vinculada, 1, 1),
            ("87654321", EstadoDaReferencia::JaVinculada, 1, 0),
        ]
    );
}

#[test]
fn vincula_documento_de_sete_digitos_com_rotulo_sei() {
    let html = "<p>Referência 8447744. Despacho (SEI nº 8447744).</p>";
    let destino = Destino {
        numero: "8448780",
        nup: "202611867000128",
        id_documento: "51",
    };
    let plano = vincular_com(html, &destino, |tipo, numero| {
        assert_eq!((tipo, numero), (Tipo::Documento, "8447744"));
        Ok(Ok("42".to_owned()))
    })
    .unwrap();

    assert!(plano.html.contains("Referência 8447744."));
    let html = crate::tela_html::HtmlServido::de_teste(&plano.html);
    let dom = crate::tela_html::arvore(&html);
    let ancora = dom.com_id("lnkSei42").next().unwrap();
    assert_eq!((ancora.nome(), ancora.texto().as_str()), ("a", "8447744"));
    assert_eq!(plano.referencias.unwrap()[0].vinculadas, 1);
}

#[test]
fn reconhece_referencia_de_sete_digitos_que_o_editor_ja_persistiu() {
    let html = r#"<p>SEI <a class="ancora_sei" id="lnkSei42">8447744</a></p>"#;
    let destino = Destino {
        numero: "8448780",
        nup: "202611867000128",
        id_documento: "51",
    };
    let plano = vincular_com(html, &destino, |_, _| {
        panic!("a âncora já identifica o alvo")
    })
    .unwrap();
    assert_eq!(plano.html, html);
    let referencias = plano.referencias.unwrap();
    assert_eq!(referencias.len(), 1);
    assert_eq!(referencias[0].estado, EstadoDaReferencia::JaVinculada);
    assert_eq!(referencias[0].texto, "8447744");
}

#[test]
fn estado_da_referencia_serializa_contrato_json_estavel() {
    for (estado, esperado) in [
        (
            EstadoDaReferencia::SemTrechoEditavel,
            "\"sem_trecho_editavel\"",
        ),
        (EstadoDaReferencia::Vinculada, "\"vinculada\""),
        (
            EstadoDaReferencia::ProntaParaVincular,
            "\"pronta_para_vincular\"",
        ),
        (EstadoDaReferencia::JaVinculada, "\"ja_vinculada\""),
        (EstadoDaReferencia::Propria, "\"propria\""),
        (EstadoDaReferencia::Ambigua, "\"ambigua\""),
        (EstadoDaReferencia::Inacessivel, "\"inacessivel\""),
        (EstadoDaReferencia::NaoConfirmada, "\"nao_confirmada\""),
    ] {
        assert_eq!(serde_json::to_string(&estado).unwrap(), esperado);
    }
}
