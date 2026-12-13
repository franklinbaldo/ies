//! A tela "Enviar Processo" (contracts/cli/processo-enviar.md): conferência
//! do formulário servido, a consulta do autocomplete que o script declara e
//! os pares do POST.
//!
//! Evidência (cassettes públicas do Todos, 37 telas nas sete instalações):
//! `form#frmAtividadeListar` `method="post"`; ocultos `hdnInfraTipoPagina`,
//! `hdnIdProtocolos` (o id), `hdnIdAtividades`, `hdnIdUnidade` e
//! `hdnUnidades` (vazios); `sbmEnviar`; `selOrgao` com `null` e "Todos"
//! (`""`) `selected` (vale a última, como no navegador); as três caixas e
//! os prazos desmarcados. O script declara o autocomplete de `hdnIdUnidade`
//! numa linha e o corpo da consulta no `prepararExecucao`, em duas formas
//! (4.0 sem e 4.1/5.0 com `&unidade_atual=0`).
use super::Destino;
use super::erro::ErroTelaDeEnvio;
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, consulta_do_controlador, localizar_formulario,
    valor_da_lupa,
};

pub(crate) const FORMULARIO_DE_ENVIO: &str = "frmAtividadeListar";
const BOTAO_ENVIAR: &str = "sbmEnviar";
const OCULTOS: [&str; 5] = [
    "hdnInfraTipoPagina",
    "hdnIdProtocolos",
    "hdnIdAtividades",
    "hdnIdUnidade",
    "hdnUnidades",
];
const ORGAO: &str = "selOrgao";
const TEXTO_DA_UNIDADE: &str = "txtUnidade";
const MANTER_ABERTO: &str = "chkSinManterAberto";
const REMOVER_ANOTACOES: &str = "chkSinRemoverAnotacoes";
const UNIDADES: &str = "hdnUnidades";
const SELECOES: [&str; 3] = ["selProcedimentos", ORGAO, "selUnidades"];
const CAIXAS: [&str; 6] = [
    MANTER_ABERTO,
    REMOVER_ANOTACOES,
    "chkSinEnviarEmailNotificacao",
    "chkSinDiasUteis",
    "chkSinDiasUteisRetornoProgramado",
    "chkSinDiasUteisReaberturaProgramada",
];
const RADIOS: [&str; 3] = [
    "rdoPrazo",
    "rdoPrazoRetornoProgramado",
    "rdoPrazoReaberturaProgramada",
];
const DECLARACAO: &str = "objAutoCompletarUnidade = new infraAjaxAutoCompletar(";
const DECLARACAO_ATE_A_URL: &str =
    "objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','";
const PREPARAR: &str = "return 'palavras_pesquisa=";
const PREPARAR_40: &str = "return 'palavras_pesquisa='+document.getElementById('txtUnidade').value+'&id_orgao='+document.getElementById('selOrgao').value;";
const PREPARAR_41: &str = "return 'palavras_pesquisa='+document.getElementById('txtUnidade').value+'&id_orgao='+document.getElementById('selOrgao').value+'&unidade_atual=0';";
const TEXTOS: [&str; 6] = [
    "txtPrazo",
    "txtDias",
    "txtPrazoRetornoProgramado",
    "txtDiasRetornoProgramado",
    "txtPrazoReaberturaProgramada",
    "txtDiasReaberturaProgramada",
];
const USUARIO: [&str; 14] = [
    ORGAO,
    TEXTO_DA_UNIDADE,
    MANTER_ABERTO,
    REMOVER_ANOTACOES,
    "rdoPrazo",
    "rdoPrazoRetornoProgramado",
    "chkSinDiasUteis",
    "chkSinDiasUteisRetornoProgramado",
    TEXTOS[0],
    TEXTOS[1],
    TEXTOS[2],
    TEXTOS[3],
    TEXTOS[4],
    TEXTOS[5],
];

/// Enviar da tela de envio: janela sem barra da unidade, aberta pelo link
/// da barra da árvore da tela do processo conferida.
pub(crate) const ENVIAR_PROCESSO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoEnviar,
    formulario: FORMULARIO_DE_ENVIO,
    envio: EnvioDoFormulario::BotaoDeEnvio(BOTAO_ENVIAR),
    campos_ocultos_exigidos: &OCULTOS,
    campos_ocultos_reescritos: &[UNIDADES],
    campos_usuario: &USUARIO,
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::UnidadesComOProcessoAberto,
    },
};

/// A consulta que o `infraAjaxAutoCompletar` de `hdnIdUnidade` faz.
pub(crate) const AUTOCOMPLETAR_UNIDADE: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::UnidadeAutoCompletarEnvioProcesso,
    campos: &["palavras_pesquisa", "id_orgao", "unidade_atual"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "docs/como-o-sei-funciona/envio-do-processo.md: o histórico depois de duas consultas e duas telas só tem a criação e o envio",
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FamiliaRetorno {
    /// SEI 4.0 (`rdoPrazo`, `txtPrazo`, `txtDias`, `chkSinDiasUteis`).
    Prazo,
    /// SEI 4.1 e 5.0 (`rdoPrazoRetornoProgramado`, `txtPrazoRetornoProgramado`, ...).
    RetornoProgramado,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ControlesRetorno {
    pub(crate) familia: FamiliaRetorno,
    /// Valor do checkbox de dias úteis (`None` se não oferecido).
    pub(crate) uteis_valor: Option<String>,
}

/// O que a tela conferida publica para a consulta e o POST.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TelaDeEnvio {
    /// O valor efetivo do `selOrgao` (a última opção `selected`).
    pub(crate) orgao: String,
    /// `(value, rótulo)` de cada opção do `selOrgao`, na ordem servida
    /// (rótulo com entidades decodificadas e espaços colapsados).
    pub(crate) orgaos: Vec<(String, String)>,
    /// Os textos de prazo servidos, na ordem da lista fechada.
    pub(crate) textos: Vec<&'static str>,
    /// Controles de Retorno Programado observados na tela.
    pub(crate) retorno: Option<ControlesRetorno>,
    /// A URL relativa que o script declara (assinada: nunca publicada).
    pub(crate) autocompletar: String,
    /// O `prepararExecucao` acrescenta `&unidade_atual=0` (4.1 e 5.0).
    pub(crate) unidade_atual: bool,
    /// A opção foi oferecida habilitada no formulário real.
    pub(crate) remover_anotacoes_oferecida: bool,
}

impl TelaDeEnvio {
    pub(crate) fn suporta_retorno(&self, retorno: super::PrazoRetorno) -> bool {
        let Some(controles) = &self.retorno else {
            return false;
        };
        match retorno {
            super::PrazoRetorno::Ate(_) => true,
            super::PrazoRetorno::Dias { uteis, .. } => !uteis || controles.uteis_valor.is_some(),
        }
    }
}

/// Confere a tela servida antes de qualquer POST: lista fechada de
/// controles enviáveis, o processo, nada preenchido, o órgão efetivo e as
/// duas linhas do script.
pub(crate) fn conferir_tela_de_envio(
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<TelaDeEnvio, ErroTelaDeEnvio> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, FORMULARIO_DE_ENVIO)
        .map_err(ErroTelaDeEnvio::FormularioDeEnvioAusente)?;
    let mut preenchida = false;
    let mut remover_anotacoes_oferecida = false;
    let mut radios_v40 = [false; 2];
    let mut radios_v41 = [false; 2];
    let mut uteis_v40: Option<String> = None;
    let mut uteis_v41: Option<String> = None;
    let mut textos = Vec::new();
    let mut selecao: Option<String> = None;
    let mut orgao: Option<String> = None;
    let mut orgao_primeira: Option<String> = None;
    let mut orgaos = Vec::new();
    for tag in form.descendentes() {
        let elemento = tag.nome().to_ascii_lowercase();
        if elemento == "option" {
            let valor =
                decodificado(tag, "value").ok_or(ErroTelaDeEnvio::CampoNaoPrevistoNaTelaDeEnvio)?;
            let marcada = tag.presente("selected");
            match selecao.as_deref() {
                Some(ORGAO) => {
                    orgao_primeira.get_or_insert_with(|| valor.clone());
                    orgaos.push((valor.clone(), rotulo(tag)));
                    if marcada {
                        orgao = Some(valor);
                    }
                }
                Some("selUnidades") => preenchida = true,
                Some(_) => preenchida |= marcada,
                None => return Err(ErroTelaDeEnvio::CampoNaoPrevistoNaTelaDeEnvio),
            }
            continue;
        }
        if !matches!(
            elemento.as_str(),
            "input" | "button" | "select" | "textarea"
        ) {
            continue;
        }
        selecao = None;
        if tag.presente("disabled") {
            continue;
        }
        let Some(nome) = decodificado(tag, "name").filter(|n| !n.is_empty()) else {
            continue;
        };
        let padrao = if elemento == "button" {
            "submit"
        } else {
            "text"
        };
        let tipo =
            decodificado(tag, "type").map_or_else(|| padrao.to_owned(), |t| t.to_ascii_lowercase());
        let marcado = tag.presente("checked");
        let servido = decodificado(tag, "value").unwrap_or_default();
        match (elemento.as_str(), tipo.as_str(), nome.as_str()) {
            ("input", "hidden", "hdnIdProtocolos") if servido != id => {
                return Err(ErroTelaDeEnvio::TelaDeEnvioDeOutroProcesso);
            }
            ("input", "hidden", "hdnIdUnidade" | UNIDADES)
            | ("input", "text", TEXTO_DA_UNIDADE) => {
                preenchida |= !servido.is_empty();
            }
            ("input", "hidden", n) if OCULTOS.contains(&n) => {}
            ("input" | "button", "button" | "reset", _)
            | ("input" | "button", "submit", BOTAO_ENVIAR) => {}
            ("select", _, n) if SELECOES.contains(&n) => selecao = Some(nome.clone()),
            ("input", "checkbox" | "radio", n) if CAIXAS.contains(&n) || RADIOS.contains(&n) => {
                remover_anotacoes_oferecida |= n == REMOVER_ANOTACOES && tipo == "checkbox";
                if tipo == "radio" {
                    let destino = match n {
                        "rdoPrazo" => Some(&mut radios_v40),
                        "rdoPrazoRetornoProgramado" => Some(&mut radios_v41),
                        _ => None,
                    };
                    if let Some(par) = destino {
                        if servido == "1" {
                            par[0] = true;
                        } else if servido == "2" {
                            par[1] = true;
                        }
                    }
                } else if tipo == "checkbox" {
                    let valor = if servido.is_empty() {
                        "on".to_owned()
                    } else {
                        servido
                    };
                    if n == "chkSinDiasUteis" {
                        uteis_v40 = Some(valor);
                    } else if n == "chkSinDiasUteisRetornoProgramado" {
                        uteis_v41 = Some(valor);
                    }
                }
                preenchida |= marcado;
            }
            ("input", "text", n) if TEXTOS.contains(&n) => {
                preenchida |= !servido.is_empty();
                if let Some(texto) = TEXTOS.iter().find(|t| **t == n) {
                    textos.push(*texto);
                }
            }
            _ => return Err(ErroTelaDeEnvio::CampoNaoPrevistoNaTelaDeEnvio),
        }
    }
    if preenchida {
        return Err(ErroTelaDeEnvio::TelaDeEnvioComOpcoesPreenchidas);
    }
    let retorno = if radios_v41 == [true, true]
        && textos.contains(&"txtPrazoRetornoProgramado")
        && textos.contains(&"txtDiasRetornoProgramado")
    {
        Some(ControlesRetorno {
            familia: FamiliaRetorno::RetornoProgramado,
            uteis_valor: uteis_v41,
        })
    } else if radios_v40 == [true, true]
        && textos.contains(&"txtPrazo")
        && textos.contains(&"txtDias")
    {
        Some(ControlesRetorno {
            familia: FamiliaRetorno::Prazo,
            uteis_valor: uteis_v40,
        })
    } else {
        None
    };
    // Sem opção marcada, o navegador envia a primeira.
    let orgao = orgao
        .or(orgao_primeira)
        .filter(|valor| valor != "null")
        .ok_or(ErroTelaDeEnvio::OrgaoDaTelaDeEnvioNaoSelecionado)?;
    let (autocompletar, unidade_atual) = ler_script(html)?;
    Ok(TelaDeEnvio {
        orgao,
        orgaos,
        textos,
        retorno,
        autocompletar,
        unidade_atual,
        remover_anotacoes_oferecida,
    })
}

/// A URL do autocomplete de `hdnIdUnidade` e a forma do `prepararExecucao`,
/// cada uma numa linha exata e única.
fn ler_script(html: &str) -> Result<(String, bool), ErroTelaDeEnvio> {
    let mut urls = Vec::new();
    let mut formas = Vec::new();
    for linha in html.lines().map(str::trim) {
        if linha.starts_with(DECLARACAO) {
            urls.push(
                linha
                    .strip_prefix(DECLARACAO_ATE_A_URL)
                    .and_then(|resto| resto.strip_suffix("');"))
                    .filter(|url| {
                        !url.is_empty()
                            && url.bytes().all(|b| (33..=126).contains(&b))
                            && !url.contains(['\'', '\\', '"'])
                    }),
            );
        } else if linha.starts_with(PREPARAR) {
            formas.push(match linha {
                PREPARAR_40 => Some(false),
                PREPARAR_41 => Some(true),
                _ => None,
            });
        }
    }
    let url = match urls.as_slice() {
        [Some(url)] => (*url).to_owned(),
        _ => return Err(ErroTelaDeEnvio::AutocompletarDeUnidadeNaoDeclarado),
    };
    match formas.as_slice() {
        [Some(unidade_atual)] => Ok((url, *unidade_atual)),
        _ => Err(ErroTelaDeEnvio::ConsultaDoAutocompletarForaDaFormaObservada),
    }
}

/// O texto visível da opção: entidades decodificadas, espaços colapsados.
fn rotulo(opcao: crate::tela_html::Elemento<'_>) -> String {
    opcao
        .texto()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn decodificado(tag: crate::tela_html::Elemento<'_>, nome: &'static str) -> Option<String> {
    tag.atributo(nome).map(str::to_owned)
}

/// Os pares do `prepararExecucao`: a sigla, o órgão efetivo e, no 4.1/5.0,
/// `unidade_atual=0`.
#[cfg(test)]
pub(crate) fn campos_da_consulta<'a>(
    tela: &'a TelaDeEnvio,
    sigla: &'a str,
) -> Vec<(&'static str, &'a str)> {
    campos_da_consulta_no_orgao(tela, sigla, &tela.orgao)
}

/// Os mesmos pares com `id_orgao` = `orgao` (o da tela ou o de uma opção
/// do `selOrgao`, como o navegador mandaria com ela escolhida).
pub(crate) fn campos_da_consulta_no_orgao<'a>(
    tela: &TelaDeEnvio,
    termo: &'a str,
    orgao: &'a str,
) -> Vec<(&'static str, &'a str)> {
    let mut campos = vec![("palavras_pesquisa", termo), ("id_orgao", orgao)];
    if tela.unidade_atual {
        campos.push(("unidade_atual", "0"));
    }
    campos
}

/// Os pares do usuário e o `hdnUnidades` reescrito (a forma
/// `ID±DESCRIÇÃO` do `infraLupaSelect`); o primitivo os põe na ordem do
/// documento. O Todos relata `¥` entre destinos no PEN1; o corpo original
/// não foi capturado. A forma plural ainda precisa de ensaio Web.
#[cfg(test)]
pub(crate) fn campos_do_envio(
    tela: &TelaDeEnvio,
    destinos: &[Destino],
    manter_aberto: bool,
    remover_anotacoes: bool,
) -> Vec<(&'static str, String)> {
    campos_do_envio_com_retorno(tela, destinos, manter_aberto, remover_anotacoes, None)
}

pub(crate) fn campos_do_envio_com_retorno(
    tela: &TelaDeEnvio,
    destinos: &[Destino],
    manter_aberto: bool,
    remover_anotacoes: bool,
    retorno_programado: Option<super::PrazoRetorno>,
) -> Vec<(&'static str, String)> {
    let mut campos = vec![
        (ORGAO, tela.orgao.clone()),
        (TEXTO_DA_UNIDADE, String::new()),
    ];
    if manter_aberto {
        campos.push((MANTER_ABERTO, "on".to_owned()));
    }
    if remover_anotacoes {
        campos.push((REMOVER_ANOTACOES, "on".to_owned()));
    }
    let mut texto_data = "";
    let mut valor_data = String::new();
    let mut texto_dias = "";
    let mut valor_dias = String::new();
    if let (Some(retorno), Some(controles)) = (retorno_programado, &tela.retorno) {
        let (radio, campo_data, campo_dias, checkbox_uteis) = match controles.familia {
            FamiliaRetorno::Prazo => ("rdoPrazo", "txtPrazo", "txtDias", "chkSinDiasUteis"),
            FamiliaRetorno::RetornoProgramado => (
                "rdoPrazoRetornoProgramado",
                "txtPrazoRetornoProgramado",
                "txtDiasRetornoProgramado",
                "chkSinDiasUteisRetornoProgramado",
            ),
        };
        match retorno {
            super::PrazoRetorno::Ate(data) => {
                campos.push((radio, "1".to_owned()));
                texto_data = campo_data;
                valor_data = data.to_string();
            }
            super::PrazoRetorno::Dias { dias, uteis } => {
                campos.push((radio, "2".to_owned()));
                texto_dias = campo_dias;
                valor_dias = dias.to_string();
                if uteis && let Some(valor_uteis) = &controles.uteis_valor {
                    campos.push((checkbox_uteis, valor_uteis.clone()));
                }
            }
        }
    }
    campos.extend(tela.textos.iter().map(|texto| {
        let valor = if *texto == texto_data {
            valor_data.clone()
        } else if *texto == texto_dias {
            valor_dias.clone()
        } else {
            String::new()
        };
        (*texto, valor)
    }));
    campos.push((
        UNIDADES,
        valor_da_lupa(
            destinos
                .iter()
                .map(|destino| (destino.id_unidade.as_str(), destino.descricao.as_str())),
        ),
    ));
    campos
}

/// O 302 do POST é o observado: `controlador.php?acao=arvore_visualizar`
/// (relativo, como gravado, ou no host e na pasta do POST: ver
/// `consulta_do_controlador`), com `acao_origem=procedimento_enviar` e o
/// id, cada chave uma vez.
pub(crate) fn redirecionamento_esperado(
    localizacao: Option<&str>,
    url_do_envio: &str,
    id: &str,
) -> bool {
    let Some(consulta) = localizacao.and_then(|l| consulta_do_controlador(l, url_do_envio)) else {
        return false;
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.acao_de_origem() == Ok(AcaoDoSei::ProcedimentoEnviar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(id)
}
