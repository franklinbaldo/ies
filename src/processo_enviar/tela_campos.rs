//! Montagem dos pares do usuário para submissão de `frmAtividadeListar`.
use super::super::Destino;
use super::{FamiliaRetorno, ORGAO, REMOVER_ANOTACOES, TEXTO_DA_UNIDADE, TelaDeEnvio, UNIDADES};
use crate::formulario_web::valor_da_lupa;

const MANTER_ABERTO: &str = "chkSinManterAberto";
const NOTIFICAR_EMAIL: &str = "chkSinEnviarEmailNotificacao";

/// Os pares do usuário e o `hdnUnidades` reescrito (a forma
/// `ID±DESCRIÇÃO` do `infraLupaSelect`); o primitivo os põe na ordem do
/// documento.
#[cfg(test)]
pub(crate) fn campos_do_envio(
    tela: &TelaDeEnvio,
    destinos: &[Destino],
    manter_aberto: bool,
    remover_anotacoes: bool,
) -> Vec<(&'static str, String)> {
    campos_do_envio_com_opcoes(
        tela,
        destinos,
        manter_aberto,
        remover_anotacoes,
        false,
        None,
        None,
    )
}

#[cfg(test)]
pub(crate) fn campos_do_envio_com_retorno(
    tela: &TelaDeEnvio,
    destinos: &[Destino],
    manter_aberto: bool,
    remover_anotacoes: bool,
    retorno_programado: Option<super::super::PrazoRetorno>,
) -> Vec<(&'static str, String)> {
    campos_do_envio_com_opcoes(
        tela,
        destinos,
        manter_aberto,
        remover_anotacoes,
        false,
        retorno_programado,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn campos_do_envio_com_opcoes(
    tela: &TelaDeEnvio,
    destinos: &[Destino],
    manter_aberto: bool,
    remover_anotacoes: bool,
    notificar_email: bool,
    retorno_programado: Option<super::super::PrazoRetorno>,
    reabertura_programada: Option<super::super::PrazoRetorno>,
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
    if notificar_email && let Some(valor_email) = &tela.notificar_email_valor {
        campos.push((NOTIFICAR_EMAIL, valor_email.clone()));
    }
    let mut retorno_data = "";
    let mut retorno_valor_data = String::new();
    let mut retorno_dias = "";
    let mut retorno_valor_dias = String::new();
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
            super::super::PrazoRetorno::Ate(data) => {
                campos.push((radio, "1".to_owned()));
                retorno_data = campo_data;
                retorno_valor_data = data.to_string();
            }
            super::super::PrazoRetorno::Dias { dias, uteis } => {
                campos.push((radio, "2".to_owned()));
                retorno_dias = campo_dias;
                retorno_valor_dias = dias.to_string();
                if uteis && let Some(valor_uteis) = &controles.uteis_valor {
                    campos.push((checkbox_uteis, valor_uteis.clone()));
                }
            }
        }
    }
    let mut reabertura_data = "";
    let mut reabertura_valor_data = String::new();
    let mut reabertura_dias = "";
    let mut reabertura_valor_dias = String::new();
    if let (Some(reabertura), Some(controles)) = (reabertura_programada, &tela.reabertura) {
        match reabertura {
            super::super::PrazoRetorno::Ate(data) => {
                campos.push(("rdoPrazoReaberturaProgramada", "1".to_owned()));
                reabertura_data = "txtPrazoReaberturaProgramada";
                reabertura_valor_data = data.to_string();
            }
            super::super::PrazoRetorno::Dias { dias, uteis } => {
                campos.push(("rdoPrazoReaberturaProgramada", "2".to_owned()));
                reabertura_dias = "txtDiasReaberturaProgramada";
                reabertura_valor_dias = dias.to_string();
                if uteis && let Some(valor_uteis) = &controles.uteis_valor {
                    campos.push(("chkSinDiasUteisReaberturaProgramada", valor_uteis.clone()));
                }
            }
        }
    }
    campos.extend(tela.textos.iter().map(|texto| {
        let valor = if *texto == retorno_data {
            retorno_valor_data.clone()
        } else if *texto == retorno_dias {
            retorno_valor_dias.clone()
        } else if *texto == reabertura_data {
            reabertura_valor_data.clone()
        } else if *texto == reabertura_dias {
            reabertura_valor_dias.clone()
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
