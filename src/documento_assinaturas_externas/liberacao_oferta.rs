//! Controles oferecidos pela tela de liberação do documento.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{TelaServida, localizar_formulario};
use crate::instalacao::Instalacao;
use crate::tela_html::{Documento, arvore, javascript::visitar_codigo};
use anyhow::{Context, ensure};

pub(super) const FORMULARIO: &str = "frmGerenciarAssinaturaExterna";
pub(super) const ACAO: AcaoDoSei = AcaoDoSei::AssinaturaExternaLiberar;
pub(super) const AUTOCOMPLETE: &str =
    "objAutoCompletarUsuario = new infraAjaxAutoCompletar('hdnIdUsuario','txtUsuario','";
const FUNCAO: &str = "function liberar()";
const CAMPO: &str = "document.getElementById('frmGerenciarAssinaturaExterna')";

fn destino_do_script(codigo: &str) -> Option<Option<&str>> {
    let mut dentro = false;
    let mut declarada = false;
    let mut enviada = false;
    let mut url = None;
    visitar_codigo(codigo, |posicao, c, profundidade, ultimo| {
        let trecho = codigo.get(posicao..)?;
        if c == 'f' && profundidade == 0 && trecho.starts_with(FUNCAO) {
            if declarada || matches!(ultimo, '=' | '(' | ',' | '[' | ':') {
                return None;
            }
            dentro = true;
            declarada = true;
        } else if c == '}' && profundidade == 1 {
            dentro = false;
        }
        if dentro
            && profundidade == 1
            && let Some(campo) = trecho.strip_prefix(CAMPO)
        {
            if let Some(atribuicao) = campo.strip_prefix(".action") {
                let valor = atribuicao.trim_start().strip_prefix('=')?.trim_start();
                let (endereco, resto) = valor.strip_prefix('\'')?.split_once('\'')?;
                if enviada
                    || !resto.trim_start().starts_with(';')
                    || url.replace(endereco).is_some()
                {
                    return None;
                }
            } else if campo.starts_with(".submit();") {
                if enviada || url.is_none() {
                    return None;
                }
                enviada = true;
            }
        }
        Some(())
    })?;
    if declarada && !enviada {
        return None;
    }
    Some(url)
}

pub(super) fn destino(
    instalacao: &Instalacao,
    dom: &Documento,
    identidade: (&str, &str),
) -> anyhow::Result<String> {
    let form = localizar_formulario(dom, FORMULARIO)?;
    let mut botoes = form.com_id("btnLiberar");
    let botao = botoes
        .next()
        .context("LiberacaoDeAssinaturaExternaNaoOferecida")?;
    ensure!(
        botao.nome() == "button"
            && !botao.presente("disabled")
            && botao.atributo("onclick").map(str::trim) == Some("liberar();")
            && botoes.next().is_none(),
        "BotaoDeLiberacaoDeAssinaturaExternaInvalido"
    );
    let mut encontrado = None;
    for script in dom.elementos("script").filter(|s| {
        !s.presente("src")
            && s.atributo("type")
                .is_none_or(|t| t.eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if codigo.contains(FUNCAO)
            && let Some(relativo) =
                destino_do_script(&codigo).context("ScriptDeLiberacaoInvalido")?
        {
            ensure!(
                encontrado.replace(relativo.to_owned()).is_none(),
                "ScriptDeLiberacaoAmbiguo"
            );
        }
    }
    let relativo = encontrado.context("DestinoDeLiberacaoNaoOferecido")?;
    let (_, consulta) = relativo
        .split_once('?')
        .context("DestinoDeLiberacaoInvalido")?;
    let consulta = ConsultaDoControlador::ler(consulta).context("DestinoDeLiberacaoInvalido")?;
    ensure!(
        consulta.unico("acao_origem") == Ok(super::ACAO.como_na_url())
            && consulta.unico("acao_retorno") == Ok(super::ACAO.como_na_url())
            && consulta.unico("arvore") == Ok("1"),
        "DestinoDeLiberacaoInvalido"
    );
    conferir_endereco_relativo_por(instalacao, &relativo, ACAO, "id_procedimento", identidade.1)?;
    conferir_endereco_relativo_por(instalacao, &relativo, ACAO, "id_documento", identidade.0)?;
    Ok(relativo)
}

pub(super) fn remetente(tela: &TelaServida<'_>, pedido: Option<&str>) -> anyhow::Result<String> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let mut selecoes = form.com_id("selEmailUnidade");
    let select = selecoes.next().context("RemetentesDaUnidadeAusentes")?;
    ensure!(
        select.nome() == "select" && !select.presente("disabled") && selecoes.next().is_none(),
        "RemetentesDaUnidadeInvalidos"
    );
    let opcoes: Vec<_> = select
        .elementos("option")
        .filter_map(|opcao| {
            let valor = opcao.atributo("value")?;
            (!matches!(valor, "" | "null") && !opcao.presente("disabled")).then_some((valor, opcao))
        })
        .collect();
    let candidatos: Vec<_> = opcoes
        .iter()
        .filter(|(valor, opcao)| match pedido {
            Some(pedido) => {
                *valor == pedido
                    || opcao.texto().trim().eq_ignore_ascii_case(pedido)
                    || valor
                        .rsplit_once('<')
                        .and_then(|(_, resto)| resto.strip_suffix('>'))
                        .is_some_and(|email| email.eq_ignore_ascii_case(pedido))
            }
            None => opcoes.len() == 1 || opcao.presente("selected"),
        })
        .collect();
    let [(valor, _)] = candidatos.as_slice() else {
        anyhow::bail!(
            "Remetente não identificado de forma única. Confira a oferta da unidade e use --de"
        );
    };
    Ok((*valor).to_owned())
}
