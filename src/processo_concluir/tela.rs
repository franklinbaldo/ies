//! A tela "Conclusão de Processo" (forma `tela`, SEI 4.1 e 5.0) e a
//! resposta das duas formas (contracts/cli/processo-concluir.md).
//!
//! Evidência (cassettes públicas do Todos, UFRJ 4.1.5, PEN2 4.1.5, GO
//! 5.0.3, PEN3 e PEN4 5.0.4, telas idênticas): `form#frmDesentranharDocumento`
//! `method="post"`; ocultos `hdnInfraTipoPagina`, `hdnIdProtocolos` (o id) e
//! `hdnIdProcedimentoDestino`; `sbmSalvar`; `rdoConcluir` `S` marcado e `V`;
//! a reabertura programada vazia. O navegador envia `rdoConcluir=S` e os
//! dois textos vazios (teste do Todos que mediu o envio na UFRJ); o SEI
//! responde 302 para `arvore_visualizar` (ou `principal`), da conclusão do
//! mesmo processo.
use super::erro::ErroTelaDeConclusao;
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, consulta_do_controlador, localizar_formulario,
};

pub(crate) const FORMULARIO_DE_CONCLUSAO: &str = "frmDesentranharDocumento";
pub(crate) const BOTAO_SALVAR: &str = "sbmSalvar";
const OCULTOS: [&str; 3] = [
    "hdnInfraTipoPagina",
    "hdnIdProtocolos",
    "hdnIdProcedimentoDestino",
];
const OPCAO: &str = "rdoConcluir";
const SOMENTE_CONCLUIR: &str = "S";
const PRAZO: &str = "rdoPrazoReaberturaProgramada";
const DATA: &str = "txtPrazoReaberturaProgramada";
const DIAS: &str = "txtDiasReaberturaProgramada";
const UTEIS: &str = "chkSinDiasUteisReaberturaProgramada";
const PROCESSOS: &str = "selProcedimentos";

/// Salvar a tela de conclusão: janela sem barra da unidade, aberta pelo
/// link da barra da árvore da tela do processo conferida.
pub(crate) const CONCLUIR_PROCESSO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoConcluir,
    formulario: FORMULARIO_DE_CONCLUSAO,
    envio: EnvioDoFormulario::BotaoDeEnvio(BOTAO_SALVAR),
    campos_ocultos_exigidos: &OCULTOS,
    campos_ocultos_reescritos: &[],
    campos_usuario: &[OPCAO, PRAZO, DATA, DIAS, UTEIS],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AndamentoAbertoNaUnidade,
    },
};

/// Os pares do usuário: "Somente concluir" e os textos vazios.
pub(crate) const CAMPOS_DO_ENVIO: [(&str, &str); 3] =
    [(OPCAO, SOMENTE_CONCLUIR), (DATA, ""), (DIAS, "")];

const CONCLUIR_E_AGENDAR: &str = "V";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TelaDeConclusao {
    pub(crate) agendar_oferecido: bool,
    pub(crate) radios_reabertura: [bool; 2],
    pub(crate) campos_texto: bool,
    pub(crate) uteis_valor: Option<String>,
}

impl TelaDeConclusao {
    pub(crate) fn suporta_reabertura(
        &self,
        reabertura: crate::processo_prazo::PrazoProgramado,
    ) -> bool {
        if !self.agendar_oferecido || self.radios_reabertura != [true, true] || !self.campos_texto {
            return false;
        }
        match reabertura {
            crate::processo_prazo::PrazoProgramado::Ate(_) => true,
            crate::processo_prazo::PrazoProgramado::Dias { uteis, .. } => {
                !uteis || self.uteis_valor.is_some()
            }
        }
    }
}

pub(crate) fn campos_do_envio_com_reabertura(
    tela: &TelaDeConclusao,
    reabertura: Option<crate::processo_prazo::PrazoProgramado>,
) -> Vec<(&'static str, String)> {
    let Some(reabertura) = reabertura else {
        return CAMPOS_DO_ENVIO
            .iter()
            .map(|(k, v)| (*k, (*v).to_owned()))
            .collect();
    };
    let mut campos = vec![(OPCAO, CONCLUIR_E_AGENDAR.to_owned())];
    match reabertura {
        crate::processo_prazo::PrazoProgramado::Ate(data) => {
            campos.push((PRAZO, "1".to_owned()));
            campos.push((DATA, data.to_string()));
            campos.push((DIAS, String::new()));
        }
        crate::processo_prazo::PrazoProgramado::Dias { dias, uteis } => {
            campos.push((PRAZO, "2".to_owned()));
            campos.push((DATA, String::new()));
            campos.push((DIAS, dias.to_string()));
            if uteis && let Some(valor_uteis) = &tela.uteis_valor {
                campos.push((UTEIS, valor_uteis.clone()));
            }
        }
    }
    campos
}

/// Confere a tela servida antes de qualquer POST: lista fechada de
/// controles enviáveis, o processo, "Somente concluir" marcado e nada da
/// reabertura programada preenchido.
#[cfg(test)]
pub(crate) fn conferir_tela_de_conclusao(
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<(), ErroTelaDeConclusao> {
    conferir_tela_de_conclusao_com_reabertura(html, id).map(|_| ())
}

pub(crate) fn conferir_tela_de_conclusao_com_reabertura(
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<TelaDeConclusao, ErroTelaDeConclusao> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, FORMULARIO_DE_CONCLUSAO)
        .map_err(ErroTelaDeConclusao::FormularioDeConclusaoAusente)?;
    let mut somente_marcado = false;
    let mut outra_marcada = false;
    let mut agendar_oferecido = false;
    let mut radios_reabertura = [false; 2];
    let mut viu_data = false;
    let mut viu_dias = false;
    let mut uteis_valor: Option<String> = None;
    let mut preenchida = false;
    for tag in form.descendentes() {
        let elemento = tag.nome().to_ascii_lowercase();
        if elemento == "option" {
            preenchida |= tag.presente("selected");
            continue;
        }
        if !matches!(
            elemento.as_str(),
            "input" | "button" | "select" | "textarea"
        ) || tag.presente("disabled")
        {
            continue;
        }
        let Some(nome) = tag
            .atributo("name")
            .map(str::to_owned)
            .filter(|n| !n.is_empty())
        else {
            continue;
        };
        let padrao = if elemento == "button" {
            "submit"
        } else {
            "text"
        };
        let tipo = tag
            .atributo("type")
            .map_or_else(|| padrao.to_owned(), str::to_ascii_lowercase);
        let marcado = tag.presente("checked");
        let servido = tag.atributo("value").unwrap_or_default();
        match (elemento.as_str(), tipo.as_str(), nome.as_str()) {
            ("input", "hidden", "hdnIdProtocolos") if servido != id => {
                return Err(ErroTelaDeConclusao::TelaDeConclusaoDeOutroProcesso);
            }
            ("input", "hidden", n) if OCULTOS.contains(&n) => {}
            // `button`/`reset` não participam do envio.
            ("input" | "button", "button" | "reset", _)
            | ("input" | "button", "submit", BOTAO_SALVAR)
            | ("select", _, PROCESSOS) => {}
            ("input", "radio", OPCAO) => {
                if servido == CONCLUIR_E_AGENDAR {
                    agendar_oferecido = true;
                }
                if marcado && servido == SOMENTE_CONCLUIR {
                    somente_marcado = true;
                } else if marcado {
                    outra_marcada = true;
                }
            }
            ("input", "radio", PRAZO) => {
                preenchida |= marcado;
                if servido == "1" {
                    radios_reabertura[0] = true;
                } else if servido == "2" {
                    radios_reabertura[1] = true;
                }
            }
            ("input", "checkbox", UTEIS) => {
                preenchida |= marcado;
                uteis_valor = Some(if servido.is_empty() {
                    "on".to_owned()
                } else {
                    servido.to_owned()
                });
            }
            ("input", "text", DATA) => {
                preenchida |= !servido.is_empty();
                viu_data = true;
            }
            ("input", "text", DIAS) => {
                preenchida |= !servido.is_empty();
                viu_dias = true;
            }
            _ => return Err(ErroTelaDeConclusao::CampoNaoPrevistoNaTelaDeConclusao),
        }
    }
    if !somente_marcado || outra_marcada {
        return Err(ErroTelaDeConclusao::OpcaoSomenteConcluirNaoMarcada);
    }
    if preenchida {
        return Err(ErroTelaDeConclusao::TelaDeConclusaoComReaberturaPreenchida);
    }
    Ok(TelaDeConclusao {
        agendar_oferecido,
        radios_reabertura,
        campos_texto: viu_data && viu_dias,
        uteis_valor,
    })
}

/// O 302 do POST é o esperado: `controlador.php?acao=arvore_visualizar`
/// ou `acao=principal` (relativo, como gravado, ou no host e na pasta do
/// POST: ver `consulta_do_controlador`), com
/// `acao_origem=procedimento_concluir` e o id, cada chave uma vez.
pub(crate) fn redirecionamento_esperado(
    localizacao: Option<&str>,
    url_do_envio: &str,
    id: &str,
) -> bool {
    let Some(consulta) = localizacao.and_then(|l| consulta_do_controlador(l, url_do_envio)) else {
        return false;
    };
    ConsultaDoControlador::ler(consulta).is_ok_and(|consulta| {
        matches!(
            consulta.acao().map(AcaoDoSei::ler),
            Ok(Some(AcaoDoSei::ArvoreVisualizar | AcaoDoSei::Principal))
        ) && consulta.acao_de_origem() == Ok(AcaoDoSei::ProcedimentoConcluir.como_na_url())
            && consulta.unico("id_procedimento") == Ok(id)
    })
}
