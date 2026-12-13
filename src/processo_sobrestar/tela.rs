//! Conferência estrutural do formulário de sobrestamento observado na `UnB` (#269).
//! Fonte: `Todos tests/test_ciclo_sobrestar_010.py` @323eb01.
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{
    ConsultaDoControlador, ErroConsultaDoControlador, ErroParametroDaUrl,
};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDoProcesso, OperacaoDeFormulario, ResultadoDoEnvio, localizar_formulario,
};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroTela {
    /// O tokenizador HTML recusou a tela.
    FormularioAusente(#[source] ErroSubmissaoFormulario),
    OutroProcesso,
    /// A consulta do `action` não se lê em pares `chave=valor`.
    ConsultaDaActionIlegivel(#[source] ErroConsultaDoControlador),
    /// O `action` não tem exatamente um `id_procedimento`.
    ChaveDaActionIlegivel(#[source] ErroParametroDaUrl),
    OpcaoNaoOferecida,
    DestinoPreenchido,
    CampoInesperado,
}
pub(crate) const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoSobrestar,
    formulario: "frmDesentranharDocumento",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmSalvar"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdProtocolos",
        "hdnIdProcedimentoDestino",
    ],
    campos_ocultos_reescritos: &["hdnIdProcedimentoDestino"],
    campos_usuario: &[
        "rdoSobrestar",
        "txtProcedimentoDestino",
        "txtIdentificacaoProcedimentoDestino",
        "txaMotivo",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::Sobrestamento,
    },
};

/// URL do AJAX `protocolo_RI1023` publicada no script de `procedimento_sobrestar`.
pub(crate) fn url_consulta_destino(html: &str) -> Option<&str> {
    let mut partes = html
        .split("new infraAjaxComplementar('txtProcedimentoDestino','")
        .skip(1);
    let url = partes
        .next()
        .and_then(|p| p.split_once('\'').map(|(url, _)| url))?;
    (partes.next().is_none() && url.starts_with("controlador_ajax.php?")).then_some(url)
}

/// Confere os controles antes de derivar um único POST.
pub(crate) fn conferir_formulario(
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<(), ErroTela> {
    let dom = crate::tela_html::arvore(html);
    let form =
        localizar_formulario(&dom, OPERACAO.formulario).map_err(ErroTela::FormularioAusente)?;
    let action = form.atributo("action").ok_or(ErroTela::OutroProcesso)?;
    conferir_processo_da_action(action, id)?;
    if !form
        .atributo("method")
        .is_some_and(|v| v.eq_ignore_ascii_case("post"))
    {
        return Err(ErroTela::CampoInesperado);
    }
    // An external form-associated field changes the browser POST.
    for elemento in ["input", "button", "select", "textarea"] {
        for no in dom.elementos(elemento) {
            if no.atributo("form").is_some() {
                return Err(ErroTela::CampoInesperado);
            }
        }
    }
    let mut vistos: HashMap<String, usize> = HashMap::new();
    for tag in form.descendentes() {
        let elemento = tag.nome().to_ascii_lowercase();
        if elemento == "fieldset" && tag.presente("disabled") {
            return Err(ErroTela::CampoInesperado);
        }
        if elemento == "option" {
            if tag.presente("selected") {
                return Err(ErroTela::DestinoPreenchido);
            }
            continue;
        }
        if !matches!(
            elemento.as_str(),
            "input" | "button" | "select" | "textarea"
        ) {
            continue;
        }
        if tag.presente("disabled") || tag.atributo("form").is_some() {
            return Err(ErroTela::CampoInesperado);
        }
        conferir_campo(tag, id, &mut vistos)?;
    }
    let esperados = [
        ("hdnInfraTipoPagina", 1),
        ("hdnIdProtocolos", 1),
        ("hdnIdProcedimentoDestino", 1),
        ("sbmSalvar", 1),
        ("selProcedimentos", 1),
        ("txtProcedimentoDestino", 1),
        ("txtIdentificacaoProcedimentoDestino", 1),
        ("txaMotivo", 1),
        ("rdoSobrestar", 2),
        ("rdoSobrestar:S", 1),
        ("rdoSobrestar:V", 1),
    ];
    if esperados
        .iter()
        .all(|(nome, n)| vistos.get(*nome) == Some(n))
    {
        Ok(())
    } else if vistos.get("rdoSobrestar:S") != Some(&1) || vistos.get("rdoSobrestar:V") != Some(&1) {
        Err(ErroTela::OpcaoNaoOferecida)
    } else {
        Err(ErroTela::CampoInesperado)
    }
}

/// Um controle enviável, conferido contra a forma observada antes do POST.
fn conferir_campo(
    tag: crate::tela_html::Elemento<'_>,
    id: &str,
    vistos: &mut HashMap<String, usize>,
) -> Result<(), ErroTela> {
    let elemento = tag.nome().to_ascii_lowercase();
    let nome = tag.atributo("name").ok_or(ErroTela::CampoInesperado)?;
    let tipo = tag.atributo("type").unwrap_or(if elemento == "button" {
        "submit"
    } else {
        "text"
    });
    let valor = tag.atributo("value").unwrap_or_default();
    *vistos.entry(nome.to_owned()).or_default() += 1;
    let valido = match (elemento.as_str(), tipo, nome) {
        ("input", "hidden", "hdnIdProtocolos") => {
            if valor != id {
                return Err(ErroTela::OutroProcesso);
            }
            true
        }
        ("input", "hidden", "hdnInfraTipoPagina") => valor == "2",
        ("input", "hidden", "hdnIdProcedimentoDestino")
        | ("input", "text", "txtProcedimentoDestino" | "txtIdentificacaoProcedimentoDestino") => {
            valor.is_empty()
        }
        ("input", "radio", "rdoSobrestar") => {
            // "S" pode vir marcado (UFRJ e GO): é a opção enviada.
            let valido = valor == "S" || (valor == "V" && !tag.presente("checked"));
            if valido {
                *vistos.entry(format!("rdoSobrestar:{valor}")).or_default() += 1;
            }
            valido
        }
        ("textarea", _, "txaMotivo") => !tag.presente("readonly") && tag.texto().is_empty(),
        ("input" | "button", "submit", "sbmSalvar") => {
            valor == "Salvar"
                && !tag.presente("formaction")
                && !tag.presente("formmethod")
                && !tag.presente("formenctype")
        }
        ("input" | "button", "button", "btnCancelar" | "btnPesquisar") => true,
        ("select", _, "selProcedimentos") => tag.presente("multiple"),
        _ => false,
    };
    if valido {
        Ok(())
    } else {
        match nome {
            "hdnIdProcedimentoDestino"
            | "txtProcedimentoDestino"
            | "txtIdentificacaoProcedimentoDestino"
                if !valor.is_empty() =>
            {
                Err(ErroTela::DestinoPreenchido)
            }
            "rdoSobrestar" => Err(ErroTela::OpcaoNaoOferecida),
            _ => Err(ErroTela::CampoInesperado),
        }
    }
}

/// O `action` aponta para o processo `id`, com `id_procedimento` uma vez só.
fn conferir_processo_da_action(action: &str, id: &str) -> Result<(), ErroTela> {
    let Some((_, consulta)) = action.split_once('?') else {
        return Err(ErroTela::OutroProcesso);
    };
    let consulta =
        ConsultaDoControlador::ler(consulta).map_err(ErroTela::ConsultaDaActionIlegivel)?;
    let processo = consulta
        .unico("id_procedimento")
        .map_err(ErroTela::ChaveDaActionIlegivel)?;
    if processo != id {
        return Err(ErroTela::OutroProcesso);
    }
    Ok(())
}

/// Aceite da resposta HTTP 302 da sobrestada: mesmo processo, ação e origem.
/// A resposta não dispensa a releitura; a URL nunca é seguida.
pub(crate) fn redirecionamento_esperado(
    localizacao: Option<&str>,
    url_do_envio: &str,
    id: &str,
) -> bool {
    let Some(consulta) =
        localizacao.and_then(|l| crate::formulario_web::consulta_do_controlador(l, url_do_envio))
    else {
        return false;
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.acao_de_origem() == Ok(AcaoDoSei::ProcedimentoSobrestar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(id)
}
