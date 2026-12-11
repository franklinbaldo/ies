use super::*;

#[test]
fn matriz_r319_e_r320_primeira_parte() {
    conferir_casos(&[
        ("0012345678", &["0012345678"]),
        ("23106.001630/2026-66", &["23106.001630/2026-66"]),
        ("<a>12345678</a>", &[]),
        ("1234<b>5678</b>", &["12345678"]),
        ("1234<br>5678", &[]),
        ("1234&#53;678", &["12345678"]),
        ("<input value=\"12345678\">", &[]),
        ("ABC12345678XYZ", &[]),
        ("á12345678β", &[]),
        ("X23106.001630/2026-66Y", &[]),
        ("<p hidden>12345678</p>", &[]),
        ("<p hidden=\"false\">12345678</p>", &[]),
        ("<p style=\"display:none\">12345678</p>", &["12345678"]),
        ("<select><option>12345678</option></select>", &[]),
        ("<noscript>12345678</noscript>", &[]),
        ("<div hidden><p>12345678</p></div>", &[]),
        ("<p>12345678 e 12345678.</p>", &["12345678", "12345678"]),
        ("0012345678 e 12345678", &["0012345678", "12345678"]),
        ("Despacho (SEI 8447744)", &["8447744"]),
        ("<strong>SEI nº</strong> 8447744", &["8447744"]),
        ("Despacho 8447744, SEI 8447744A e CPF 8447744", &[]),
        (
            "0016.005764/2024-06; 23106.001630/2026-66",
            &["0016.005764/2024-06", "23106.001630/2026-66"],
        ),
        (
            "<p>PJe ids. 56542243 e 56542244.</p><p>guia nº 12345678</p><p>CPF 87654321</p>",
            &[],
        ),
        ("<strong>ID</strong> 56542243", &[]),
        ("<a>33333333</a> <a>44444444</a> 33333333", &["33333333"]),
        (
            "<!-- 44444444 --><script>x=55555555;</script><style>x{z:66666666}</style>",
            &[],
        ),
        (
            "123.456.789-01 01/02/2026 0020.018553/2026-2 123456789012345678 1234567",
            &[],
        ),
        ("<p title=\"a > 12345678\">22222222</p>", &["22222222"]),
        ("<p>CPF</p><p>12345678</p>", &["12345678"]),
        ("1<strong>23456789</strong>", &[]),
        ("CPF&nbsp;12345678", &[]),
        ("１２３４５６７８", &[]),
        (
            "<head><title>12345678</title></head><template>23456789</template><textarea>34567890</textarea><p>45678901</p>",
            &["45678901"],
        ),
        (
            "22222222 e 11111111 e 22222222",
            &["22222222", "22222222", "11111111"],
        ),
    ]);
}

#[test]
fn matriz_r319_e_r320_segunda_parte() {
    conferir_casos(&[
        ("12345.123456/2026-123", &[]),
        ("<p>12345678 <a href=\"#\">23456789", &["12345678"]),
        (
            "<div hidden><div hidden>12345678</div>23456789</div>34567890",
            &["34567890"],
        ),
        ("<img hidden>12345678", &["12345678"]),
        ("<input>12345678", &["12345678"]),
        ("<button>12345678</button>23456789", &["23456789"]),
        ("<form><input>12345678</form>", &["12345678"]),
        ("1234<span hidden>x</span>5678", &[]),
        ("_12345678_", &[]),
        ("９12345678", &[]),
        ("<p hidden>12345678<p>23456789", &["23456789"]),
        ("<p hidden>12345678</p><p>23456789</p>", &["23456789"]),
        ("<ul><li hidden>12345678<li>23456789</ul>", &["23456789"]),
        (
            "<ul><li hidden>12345678</li><li>23456789</li></ul>",
            &["23456789"],
        ),
        (
            "<table><tr><td hidden>12345678<td>23456789</table>",
            &["23456789"],
        ),
        (
            "<table><tr><td hidden>12345678</td><td>23456789</td></tr></table>",
            &["23456789"],
        ),
        ("a\u{0301}12345678", &[]),
        ("12345678\u{0301}a", &[]),
        ("<dl><dt>1234</dt><dd>5678</dd></dl>", &[]),
        (
            "<dl><dt>12345678</dt><dd>23456789</dd></dl>",
            &["12345678", "23456789"],
        ),
        ("<address>1234</address>5678", &[]),
        ("<figure>1234<figcaption>5678</figcaption></figure>", &[]),
        (
            "<figure>12345678<figcaption>23456789</figcaption></figure>",
            &["12345678", "23456789"],
        ),
        ("<header>1234</header><footer>5678</footer>", &[]),
        (
            "<nav>12345678</nav><aside>23456789</aside>",
            &["12345678", "23456789"],
        ),
        ("<main>1234</main><hgroup>5678</hgroup>", &[]),
        ("<details><summary>1234</summary>5678</details>", &[]),
        ("<details>1234</details>5678", &[]),
        (
            "<details><summary>12345678</summary>23456789</details>",
            &["12345678", "23456789"],
        ),
        ("1234<span>56</span><b>78</b>", &["12345678"]),
        ("1234<ul>5678</ul>", &[]),
        ("1234<ol>5678</ol>", &[]),
        ("1234<menu>5678</menu>", &[]),
    ]);
}

fn conferir_casos(casos: &[(&str, &[&str])]) {
    for (html, esperado) in casos {
        let fonte = HtmlServido::de_teste(html);
        let candidatos = inventariar(&fonte, "", "").unwrap();
        let textos: Vec<_> = candidatos
            .iter()
            .flat_map(|c| {
                assert_eq!(c.estado, EstadoCandidato::Candidato);
                std::iter::repeat_n(c.texto.as_str(), c.ocorrencias)
            })
            .collect();
        assert_eq!(&textos, esperado, "{html}");
        assert_eq!(fonte.as_str(), *html);
    }
}

#[test]
fn exclui_autorreferencia_e_preserva_tipo_e_contagem() {
    let html = HtmlServido::de_teste("11111111 e 23106.001630/2026-66; 22222222");
    let candidatos = inventariar(&html, "11111111", "23106.001630/2026-66").unwrap();
    assert_eq!(candidatos.len(), 1);
    assert_eq!(candidatos[0].texto, "22222222");
    let html = HtmlServido::de_teste("0012345678 e 23106.001630/2026-66 e 0012345678");
    let candidatos = inventariar(&html, "", "").unwrap();
    assert_eq!(candidatos.len(), 2);
    assert_eq!(candidatos[0].tipo, Tipo::Documento);
    assert_eq!(candidatos[0].texto, "0012345678");
    assert_eq!(candidatos[0].ocorrencias, 2);
    assert_eq!(candidatos[1].tipo, Tipo::Processo);
    assert_eq!(candidatos[1].texto, "23106.001630/2026-66");
}

#[test]
fn recibo_referencias_preserva_json_legado() {
    let novo = serde_json::json!({
        "escopo": EscopoReferencias::TextoExtraidoOffline,
        "candidatos": [Candidato {
            tipo: Tipo::Documento,
            texto: "0012345678".to_owned(),
            ocorrencias: 1,
            estado: EstadoCandidato::Candidato,
        }],
    });
    let legado = serde_json::json!({
        "escopo": "texto_extraido_offline",
        "candidatos": [{
            "tipo": "documento",
            "texto": "0012345678",
            "ocorrencias": 1,
            "estado": "candidato",
        }],
    });
    assert_eq!(novo, legado);
}
