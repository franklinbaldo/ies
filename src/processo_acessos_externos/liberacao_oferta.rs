//! Oferta literal de uma disponibilização de acesso externo.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo;
use crate::instalacao::Instalacao;
use crate::tela_html::javascript::visitar_codigo;
use crate::tela_html::{HtmlServido, arvore};

pub(super) const FORMULARIO: &str = "frmAcessoExternoGerenciar";
pub(super) const ACAO: AcaoDoSei = AcaoDoSei::AcessoExternoDisponibilizar;
pub(super) const AUTOCOMPLETE: &str =
    "objAutoCompletarDestinatario = new infraAjaxAutoCompletar('hdnIdContato','txtDestinatario','";
pub(super) const COMPLEMENTO: &str =
    "objAjaxComplementarDestinatario = new infraAjaxComplementar(null,'";

fn destino_do_script(codigo: &str) -> Option<Option<&str>> {
    let mut dentro = false;
    let mut existe = false;
    let mut url = None;
    visitar_codigo(codigo, |posicao, c, profundidade, ultimo| {
        let trecho = codigo.get(posicao..)?;
        if c == 'f' && profundidade == 0 && trecho.starts_with("function disponibilizar(") {
            if existe || matches!(ultimo, '=' | '(' | ',' | '[' | ':') {
                return None;
            }
            dentro = true;
            existe = true;
        } else if c == '}' && profundidade == 1 {
            dentro = false;
        }
        if dentro
            && c == '.'
            && let Some(atribuicao) = trecho.strip_prefix(".action")
            && let Some(literal) = atribuicao.trim_start().strip_prefix('=')
        {
            let valor = literal.trim_start().strip_prefix('\'')?;
            let (endereco, depois) = valor.split_once('\'')?;
            if !depois.trim_start().starts_with(';') || url.replace(endereco).is_some() {
                return None;
            }
        }
        Some(())
    })?;
    Some(url)
}

pub(super) fn destino(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
) -> Option<String> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO).ok()?;
    let mut botoes = form.com_id("btnDisponibilizar");
    let botao = botoes.next()?;
    if botoes.next().is_some() || botao.presente("disabled") {
        return None;
    }
    if !matches!(
        botao.atributo("onclick")?.trim(),
        "disponibilizar();" | "disponibilizar()" | "return disponibilizar();"
    ) {
        return None;
    }
    let mut resultado = None;
    for script in dom.elementos("script").filter(|script| {
        !script.presente("src")
            && script
                .atributo("type")
                .is_none_or(|tipo| tipo.trim().eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if codigo.contains("function disponibilizar(")
            && let Some(relativo) = destino_do_script(&codigo)?
        {
            let url = conferir_endereco_relativo(instalacao, relativo, ACAO, processo).ok()?;
            if resultado.replace(url).is_some() {
                return None;
            }
        }
    }
    resultado
}
