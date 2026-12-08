//! A contagem de assinaturas deve pertencer à versão e ao documento relidos.
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::tela_html::{HtmlServido, arvore};

pub(super) fn assinaturas_da_versao(
    html: &HtmlServido,
    documento: &str,
    versao: u32,
) -> Option<u32> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmEditor").ok()?;
    let (_, consulta) = form.atributo("action")?.split_once('?')?;
    let consulta = ConsultaDoControlador::ler(consulta).ok()?;
    if consulta.unico("acao") != Ok("editor_salvar")
        || consulta.unico("id_documento") != Ok(documento)
    {
        return None;
    }
    let campos: Vec<_> = form
        .elementos("input")
        .filter(|e| e.atributo("name") == Some("hdnVersao"))
        .collect();
    let [campo] = campos.as_slice() else {
        return None;
    };
    if campo.atributo("type") != Some("hidden")
        || campo.presente("disabled")
        || campo.atributo("value")?.parse::<u32>().ok()? != versao
    {
        return None;
    }
    super::assinaturas_no_editor(html)
}

/// A derivação genérica confere instalação, ação e hash, não o documento alvo.
pub(super) fn destino_do_documento(url: &str, documento: &str) -> bool {
    crate::url_observada::UrlHttps::interpretar(url)
        .and_then(|u| u.consulta)
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| q.unico("id_documento") == Ok(documento))
}

/// Confere a versão e a recusa de sobrescrita no corpo efetivamente derivado.
pub(super) fn base_do_post(corpo: &[u8], versao: u32) -> bool {
    let Ok(corpo) = std::str::from_utf8(corpo) else {
        return false;
    };
    let unico = |nome: &str, esperado: &str| {
        let mut valores = corpo
            .split('&')
            .filter_map(|p| p.split_once('='))
            .filter(|(chave, _)| *chave == nome)
            .map(|(_, valor)| valor);
        valores.next() == Some(esperado) && valores.next().is_none()
    };
    unico("hdnVersao", &versao.to_string()) && unico("hdnIgnorarNovaVersao", "N")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn marcador_antigo_fora_do_formulario_nao_autoriza_base_nova() {
        use crate::formulario_web::{CodificacaoDaTela, TelaServida, derivar_submissao};
        use crate::instalacao::Instalacao;

        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let url = "https://sei.test/sei/controlador.php?acao=editor_montar&id_documento=21";
        let hash = "a".repeat(64);
        for (base_real, esperado) in [(2, true), (3, false)] {
            let html = HtmlServido::de_teste(&format!(
                "<!-- name='hdnVersao' value='2' --><form id='frmEditor' method='post' action='editor/editor_processar.php?acao=editor_salvar&amp;id_procedimento=10&amp;id_documento=21&amp;infra_hash={hash}'><input type='hidden' name='hdnVersao' value='{base_real}'><input type='hidden' name='hdnIgnorarNovaVersao' value='N'><textarea name='txaEditor_1'></textarea><input type='checkbox' name='confirmar_assinaturas' value='1'></form><output id='assinaturasAtuais'>0</output>"
            ));
            assert!(super::super::editor_observado(&html, 2));
            let submissao = derivar_submissao(
                &super::super::EDITAR,
                &instalacao,
                &TelaServida {
                    url,
                    html: &html,
                    codificacao: CodificacaoDaTela::Utf8,
                },
                None,
                &[("txaEditor_1", "<p>B</p>"), ("confirmar_assinaturas", "1")],
            )
            .unwrap();
            assert!(destino_do_documento(submissao.url(), "21"));
            assert_eq!(base_do_post(submissao.corpo(), 2), esperado);
        }
    }

    #[test]
    fn base_do_post_exige_campos_unicos_e_sem_sobrescrita() {
        for (corpo, esperado) in [
            ("hdnVersao=2&hdnIgnorarNovaVersao=N", true),
            ("hdnVersao=3&hdnIgnorarNovaVersao=N", false),
            ("hdnVersao=2&hdnVersao=2&hdnIgnorarNovaVersao=N", false),
            ("hdnIgnorarNovaVersao=N", false),
            ("hdnVersao=2&hdnIgnorarNovaVersao=S", false),
            (
                "hdnVersao=2&hdnIgnorarNovaVersao=N&hdnIgnorarNovaVersao=S",
                false,
            ),
            ("hdnVersao=2&txaEditor_1=hdnIgnorarNovaVersao%3DN", false),
            ("hdnVersao=2&hdnIgnorarNovaVersao=N&txaEditor_1=a%26b", true),
        ] {
            assert_eq!(base_do_post(corpo.as_bytes(), 2), esperado);
        }
    }

    #[test]
    fn destino_do_post_deve_ser_o_documento_solicitado() {
        use crate::formulario_web::{CodificacaoDaTela, TelaServida, derivar_submissao};
        use crate::instalacao::Instalacao;

        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let url = "https://sei.test/sei/controlador.php?acao=editor_montar&id_documento=21";
        let hash = "a".repeat(64);
        for (id, esperado) in [("21", true), ("22", false)] {
            let html = HtmlServido::de_teste(&format!(
                "<form id='frmEditor' method='post' action='editor/editor_processar.php?acao=editor_salvar&amp;id_procedimento=10&amp;id_documento={id}&amp;infra_hash={hash}'><input type='hidden' name='hdnVersao' value='2'><input type='hidden' name='hdnIgnorarNovaVersao' value='N'><textarea name='txaEditor_1'></textarea><input type='checkbox' name='confirmar_assinaturas' value='1'></form>"
            ));
            let submissao = derivar_submissao(
                &super::super::EDITAR,
                &instalacao,
                &TelaServida {
                    url,
                    html: &html,
                    codificacao: CodificacaoDaTela::Utf8,
                },
                None,
                &[("txaEditor_1", "<p>B</p>"), ("confirmar_assinaturas", "1")],
            )
            .expect("a validação genérica não vincula a identidade do documento");
            assert_eq!(destino_do_documento(submissao.url(), "21"), esperado);
        }

        for (consulta, esperado) in [
            ("id_documento=21", true),
            ("id_documento=21&id_documento=21", false),
            ("id_documento=21&id_documento=22", false),
            ("id_documento=021", false),
            ("id_procedimento=10", false),
        ] {
            let alvo = format!("https://sei.test/sei/editor/editor_processar.php?{consulta}");
            assert_eq!(destino_do_documento(&alvo, "21"), esperado);
        }
    }

    const EDITOR: &str = "<form id='frmEditor' action='editor/editor_processar.php?acao=editor_salvar&amp;id_documento=21'><input type='hidden' name='hdnVersao' value='3'></form><output id='assinaturasAtuais'>0</output>";

    #[test]
    fn assinatura_pos_publicacao_exige_identidade_e_versao_do_editor() {
        for (html, esperado) in [
            (EDITOR.to_owned(), Some(0)),
            (EDITOR.replace("value='3'", "value='2'"), None),
            (EDITOR.replace("id_documento=21", "id_documento=22"), None),
            (
                EDITOR.replace("id_documento=21", "id_documento=21&amp;id_documento=22"),
                None,
            ),
            (EDITOR.replace("name='hdnVersao'", "name='outro'"), None),
            (
                EDITOR.replace("type='hidden'", "type='hidden' disabled"),
                None,
            ),
            (
                EDITOR.replace(
                    "</form>",
                    "<input type='hidden' name='hdnVersao' value='2'></form>",
                ),
                None,
            ),
            (EDITOR.replace(">0</output>", ">2</output>"), Some(2)),
            (
                EDITOR.replace(
                    "</output>",
                    "</output><output id='assinaturasAtuais'>0</output>",
                ),
                None,
            ),
        ] {
            assert_eq!(
                assinaturas_da_versao(&HtmlServido::de_teste(&html), "21", 3),
                esperado
            );
        }
    }
}
