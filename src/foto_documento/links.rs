//! Remove os atributos que o visualizador acrescenta às referências do SEI.
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use lol_html::{HtmlRewriter, Settings, element};

const TAMANHO_DA_ASSINATURA_DA_REFERENCIA: usize = 192;

fn tem_hash(html: &str) -> bool {
    html_escape::decode_html_entities(html)
        .as_bytes()
        .windows(b"infra_hash".len())
        .any(|trecho| trecho.eq_ignore_ascii_case(b"infra_hash"))
}

fn decimal(texto: &str) -> bool {
    !texto.is_empty() && texto.bytes().all(|b| b.is_ascii_digit())
}

fn link_da_referencia(href: &str, prefixo: &str, alvo: &str, processo: &str) -> bool {
    let Some(consulta) = href.strip_prefix(prefixo) else {
        return false;
    };
    let Ok(parametros) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    consulta.split('&').count() == 6
        && parametros.acao() == Ok("protocolo_visualizar")
        && parametros.unico("id_protocolo") == Ok(alvo)
        && parametros.unico("id_procedimento_atual") == Ok(processo)
        && parametros.unico("infra_sistema").is_ok_and(decimal)
        && parametros.unico("infra_unidade_atual").is_ok_and(decimal)
        && parametros.unico("infra_hash").is_ok_and(|hash| {
            hash.len() == TAMANHO_DA_ASSINATURA_DA_REFERENCIA
                && hash.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/// Projeta a forma editorial observada em Goiás a partir do HTML servido.
/// O cache continua usando o HTML original conforme sua própria política.
pub(crate) fn preparar_html(
    html: HtmlServido,
    instalacao: &Instalacao,
    processo: &str,
) -> Option<HtmlServido> {
    if !tem_hash(&html) {
        return Some(html);
    }
    let prefixo = format!("{}/controlador.php?", instalacao.url_base());
    let mut saida = Vec::with_capacity(html.len());
    let ajustes = Settings::new().append_element_content_handler(element!(
        "a.ancora_sei[id][href][target]",
        |ancora| {
            let alvo = ancora.get_attribute("id").and_then(|id| {
                id.strip_prefix("lnkSei")
                    .filter(|s| decimal(s))
                    .map(str::to_owned)
            });
            if let (Some(alvo), Some(href)) = (alvo, ancora.get_attribute("href"))
                && ancora.get_attribute("target").as_deref() == Some("_blank")
                && link_da_referencia(
                    &html_escape::decode_html_entities(&href),
                    &prefixo,
                    &alvo,
                    processo,
                )
            {
                ancora.remove_attribute("href");
                ancora.remove_attribute("target");
            }
            Ok(())
        }
    ));
    {
        let mut leitor =
            HtmlRewriter::new(ajustes, |trecho: &[u8]| saida.extend_from_slice(trecho));
        leitor.write(html.as_bytes()).ok()?;
        leitor.end().ok()?;
    }
    let saida = String::from_utf8(saida).ok()?;
    if tem_hash(&saida) {
        return None;
    }
    HtmlServido::novo(saida).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn url(host: &str, alvo: &str, processo: &str) -> String {
        format!(
            "https://{host}/sei/controlador.php?acao=protocolo_visualizar&amp;id_protocolo={alvo}&amp;id_procedimento_atual={processo}&amp;infra_sistema=10&amp;infra_unidade_atual=20&amp;infra_hash={}",
            "a".repeat(192)
        )
    }

    fn ancora(href: &str) -> String {
        format!(
            r#"<span contenteditable="false"><a class="ancora_sei" id="lnkSei20" href="{href}" target="_blank" style="text-indent:0;">8447744</a></span>"#
        )
    }

    #[test]
    fn conserva_os_bytes_ao_redor_da_ancora_do_editor() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let html = format!("<p>trecho\r\n{}</p>", ancora(&url("sei.test", "20", "10")));
        let esperado = "<p>trecho\r\n<span contenteditable=\"false\"><a class=\"ancora_sei\" id=\"lnkSei20\" style=\"text-indent:0;\">8447744</a></span></p>";
        let foto = preparar_html(HtmlServido::de_teste(&html), &instalacao, "10").unwrap();
        assert_eq!(foto.as_str(), esperado);
        assert_eq!(
            preparar_html(foto, &instalacao, "10").unwrap().as_str(),
            esperado
        );
    }

    #[test]
    fn recusa_assinatura_fora_da_forma_da_referencia_observada() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let valida = ancora(&url("sei.test", "20", "10"));
        for html in [
            ancora(&url("outro.test", "20", "10")),
            ancora(&url("sei.test", "21", "10")),
            ancora(&url("sei.test", "20", "11")),
            ancora(&format!(
                "{}&amp;id_protocolo=20",
                url("sei.test", "20", "10")
            )),
            valida.replace("ancora_sei", "outro_link"),
            format!("{valida}<a href='?infra&#95;HASH=x'>Outro</a>"),
        ] {
            assert!(preparar_html(HtmlServido::de_teste(&html), &instalacao, "10").is_none());
        }
    }
}
