//! Classificação do POST e comprovação por releitura independente.
use super::{ErroEditorNativo, Protocolo, VersaoDocumento};
use crate::documento_salvar_cli::html_para_envio;

/// Falha do transporte ou da decodificação após a tentativa de POST
/// NÃO comprova ausência de gravação. Recusas de forma anteriores ao
/// envio continuam sendo erros determinísticos.
pub(super) enum RespostaDoPost {
    Aceite(Option<VersaoDocumento>),
    Incerta,
}

pub(super) fn classificar_resposta_do_post(
    resposta: Result<Option<VersaoDocumento>, ErroEditorNativo>,
) -> Result<RespostaDoPost, ErroEditorNativo> {
    match resposta {
        Ok(versao) => Ok(RespostaDoPost::Aceite(versao)),
        Err(
            ErroEditorNativo::EnvioSemAceite(_)
            | ErroEditorNativo::Tela(_)
            | ErroEditorNativo::JsonDoEditor(_),
        ) => Ok(RespostaDoPost::Incerta),
        Err(erro) => Err(erro),
    }
}

/// Releitura do editor pode emitir vários GETs (inclusive assinatura).
/// Só a realiza quando o POST recebeu aceite da versão esperada.
/// Um erro ou aceite inconclusivo não justifica GET descartado.
pub(super) fn reabrir_apos_aceite<T>(
    aceite: Result<Option<VersaoDocumento>, ErroEditorNativo>,
    esperada: u32,
    reler: impl FnOnce() -> T,
) -> Result<Option<T>, ErroEditorNativo> {
    if aceite?.map(VersaoDocumento::numero) != Some(esperada) {
        return Ok(None);
    }
    Ok(Some(reler()))
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Conferencia {
    Inconclusiva,
    PrincipalComprovada,
    Integral,
}

pub(super) fn conferir(
    anterior: &Protocolo,
    persistido: &Protocolo,
    nova: u32,
    editado: &str,
) -> Conferencia {
    let Some(principal) = anterior.principal() else {
        return Conferencia::Inconclusiva;
    };
    let confere_secao = |nome: &str, html: &str| {
        let esperado = html_para_envio(html);
        persistido
            .secoes()
            .iter()
            .any(|secao| secao.nome == nome && html_para_envio(&secao.html) == esperado)
    };
    if persistido.versao().map(VersaoDocumento::numero) != Some(nova)
        || persistido.principal() != Some(principal)
        || !confere_secao(principal, editado)
    {
        return Conferencia::Inconclusiva;
    }
    let vizinhas_conferem = anterior
        .secoes()
        .iter()
        .filter(|secao| secao.nome != principal)
        .all(|secao| confere_secao(&secao.nome, &secao.html));
    if vizinhas_conferem {
        Conferencia::Integral
    } else {
        Conferencia::PrincipalComprovada
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tela_html::HtmlServido;
    use std::fmt::Write as _;

    // Hipótese sintética: versão e principal corretas não bastam se uma
    // seção vizinha desaparece ou diverge do conteúdo transportado.
    fn protocolo(versao: u32, campos: &[(&str, &str)]) -> Protocolo {
        let mut html = format!(
            "<form id='frmEditor' method='post'><input type='hidden' name='hdnVersao' value='{versao}'>\
             <input type='hidden' name='hdnIgnorarNovaVersao' value='N'>"
        );
        for (id, corpo) in campos {
            write!(html, "<textarea name='txaEditor_{id}'>{corpo}</textarea>").unwrap();
        }
        html.push_str(
            "</form><script>CKEDITOR.replace('txaEditor_12', {\"readOnly\":false});</script>",
        );
        Protocolo::ler(&HtmlServido::de_teste(&html)).unwrap()
    }

    const ANTERIOR: [(&str, &str); 5] = [
        ("4", "&lt;h1&gt;Fixo\r\r\n&lt;/h1&gt;"),
        ("5", ""),
        ("12", "&lt;p&gt;Antes&lt;/p&gt;"),
        ("6", ""),
        ("7", "&lt;hr&gt;"),
    ];
    const NOVA: [(&str, &str); 5] = [
        ("4", "&lt;h1&gt;Fixo\n&lt;/h1&gt;"),
        ("5", ""),
        ("12", "&lt;p&gt;Depois&lt;/p&gt;"),
        ("6", ""),
        ("7", "&lt;hr&gt;"),
    ];
    const EDITADO: &str = "<p>Depois</p>";

    #[test]
    fn confirma_versao_e_todas_as_secoes_transportadas() {
        let anterior = protocolo(1, &ANTERIOR);
        assert_eq!(
            conferir(&anterior, &protocolo(2, &NOVA), 2, EDITADO),
            Conferencia::Integral
        );
        let mut reordenada = NOVA;
        reordenada.reverse();
        assert_eq!(
            conferir(&anterior, &protocolo(2, &reordenada), 2, EDITADO),
            Conferencia::Integral
        );
        assert_eq!(
            conferir(&anterior, &protocolo(3, &NOVA), 2, EDITADO),
            Conferencia::Inconclusiva
        );
    }

    #[test]
    fn nao_confirma_se_vizinha_mudou() {
        let anterior = protocolo(1, &ANTERIOR);
        let mut divergente = NOVA;
        divergente[0].1 = "&lt;h1&gt;Outro&lt;/h1&gt;";
        assert_eq!(
            conferir(&anterior, &protocolo(2, &divergente), 2, EDITADO),
            Conferencia::PrincipalComprovada
        );
    }

    #[test]
    fn nao_confirma_se_vizinha_vazia_sumiu() {
        let anterior = protocolo(1, &ANTERIOR);
        let sem_vazia = [NOVA[0], NOVA[2], NOVA[3], NOVA[4]];
        assert_eq!(
            conferir(&anterior, &protocolo(2, &sem_vazia), 2, EDITADO),
            Conferencia::PrincipalComprovada
        );
    }

    fn editor_json(versao: u32, campos: &[(&str, &str)]) -> super::super::Editor {
        let mut dados = serde_json::Map::new();
        for (id, corpo) in campos {
            dados.insert(
                format!("txaEditor_{id}"),
                serde_json::Value::String(html_escape::decode_html_entities(corpo).into_owned()),
            );
        }
        let config = serde_json::json!({
            "sei": {"versao": versao, "urlSalvar": "controlador_rest.php"},
            "initialData": dados,
            "rootsAttributes": {"txaEditor_12": {"principal": true, "somenteLeitura": false}}
        });
        let html = format!("<script>window.INFRA_EDITOR_CONFIG = {config};</script>");
        super::super::Editor {
            url: String::new(),
            html: HtmlServido::de_teste(&html),
            codificacao: crate::formulario_web::CodificacaoDaTela::Utf8,
        }
    }

    fn protocolo_json(versao: u32, campos: &[(&str, &str)]) -> Protocolo {
        Protocolo::ler(&editor_json(versao, campos).html).unwrap()
    }

    // Projeção sintética do caso GO v4→v5: o texto principal persiste,
    // e uma vizinha editável reaparece com entidade HTML nomeada.
    #[test]
    fn relato_tipa_principal_comprovada_e_vizinhas_incertas_no_ckeditor() {
        use super::super::{ErroSalvarNoSei, Resultado, comprovar};

        let anterior = protocolo_json(4, &[("12", "<p>Antes</p>"), ("40", "<p>Mês</p>")]);
        let relido = [("12", EDITADO), ("40", "<p>M&amp;ecirc;s</p>")];
        let aceite = Some(VersaoDocumento::nova(5).unwrap());
        let resultado = comprovar(&anterior, aceite, 5, EDITADO, || {
            Ok(editor_json(5, &relido))
        });
        assert!(matches!(
            resultado,
            Err(ErroSalvarNoSei::SecoesVizinhasNaoComprovadas {
                versao_principal: 5
            })
        ));

        let principal_divergente = [("12", "<p>Ainda antes</p>"), relido[1]];
        let resultado = comprovar(&anterior, aceite, 5, EDITADO, || {
            Ok(editor_json(5, &principal_divergente))
        });
        assert!(matches!(resultado, Ok(Resultado::Incerto)));
    }

    #[test]
    fn confere_todas_as_secoes_tambem_no_ckeditor() {
        let anterior = protocolo_json(1, &ANTERIOR);
        assert_eq!(
            conferir(&anterior, &protocolo_json(2, &NOVA), 2, EDITADO),
            Conferencia::Integral
        );
        let mut divergente = NOVA;
        divergente[0].1 = "&lt;h1&gt;Outro&lt;/h1&gt;";
        assert_eq!(
            conferir(&anterior, &protocolo_json(2, &divergente), 2, EDITADO),
            Conferencia::PrincipalComprovada
        );
        let sem_vazia = [NOVA[0], NOVA[2], NOVA[3], NOVA[4]];
        assert_eq!(
            conferir(&anterior, &protocolo_json(2, &sem_vazia), 2, EDITADO),
            Conferencia::PrincipalComprovada
        );
        assert_eq!(
            conferir(&anterior, &protocolo_json(3, &NOVA), 2, EDITADO),
            Conferencia::Inconclusiva
        );
    }

    #[test]
    fn aceita_quebras_originais_nas_secoes_do_ckeditor() {
        let fixa = ("40", "<p>Fixo\r\r\nFim</p>");
        let anterior = protocolo_json(1, &[("12", "<p>Antes</p>"), fixa]);
        let guardado = protocolo_json(2, &[("12", "<p>Depois\r\nFim</p>"), fixa]);
        assert_eq!(
            conferir(&anterior, &guardado, 2, "<p>Depois\nFim</p>"),
            Conferencia::Integral
        );
    }

    #[test]
    fn releitura_sem_ancora_nao_confirma_versao_com_vinculo() {
        let anterior = protocolo_json(4, &[("12", "<p>Antes</p>")]);
        let editado = r#"<p><a class="ancora_sei" id="lnkSei42">12345678</a> e 23456789</p>"#;
        let guardado = protocolo_json(5, &[("12", editado)]);
        assert_eq!(
            conferir(&anterior, &guardado, 5, editado),
            Conferencia::Integral
        );
        let sem_ancora = protocolo_json(5, &[("12", "<p>12345678 e 23456789</p>")]);
        assert_eq!(
            conferir(&anterior, &sem_ancora, 5, editado),
            Conferencia::Inconclusiva
        );
    }
}

#[cfg(test)]
#[path = "nativo_releitura_go_testes.rs"]
mod replay_go;
