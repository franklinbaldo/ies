//! Controle de prazo da tela Web observada nas cassettes UnB/GO/UFRJ.
//! O núcleo não faz rede, não avalia JavaScript e não publica URLs assinadas.
//! Caso de testes: `Todos` `tests/test_ciclo_prazo_010.py` @323eb01.
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{
    ConsultaDoControlador, ErroConsultaDoControlador, ErroParametroDaUrl,
};

use crate::unidade_retornos::DataCivil;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PedidoDePrazo {
    Ler,
    Ate(DataCivil),
    Dias { dias: u16, uteis: bool },
    Excluir,
}

/// Prazo programado de retorno ou reabertura (`--*-ate` ou `--*-dias`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrazoProgramado {
    Ate(DataCivil),
    Dias { dias: u16, uteis: bool },
}

pub(crate) fn interpretar_prazo_programado(
    ate: Option<DataCivil>,
    dias: Option<u16>,
    uteis: bool,
) -> Option<PrazoProgramado> {
    match (ate, dias, uteis) {
        (Some(data), None, false) => Some(PrazoProgramado::Ate(data)),
        (None, Some(dias), uteis) => Some(PrazoProgramado::Dias { dias, uteis }),
        (None, None, false) => None,
        _ => unreachable!("o clap ja validou a combinacao de prazo programado"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroPrazo {
    OpcoesIncompativeis,
    DataInvalida,
    DiasInvalidos,
    /// O `action` do formulário não é `controle_prazo_definir` em `controlador.php`.
    FormularioDeOutroDestino,
    /// A consulta do `action` não se lê em pares `chave=valor`.
    ConsultaDoDestinoIlegivel(#[source] ErroConsultaDoControlador),
    /// O `action` não tem exatamente um `acao` aceito nem um `id_procedimento`.
    ChaveDoDestinoIlegivel(#[source] ErroParametroDaUrl),
    AcaoDoDestinoIlegivel(#[source] crate::consulta_do_controlador::ErroAcaoDaUrl),
    /// O formulário não publica as opções `rdoPrazo`: não há estado a ler.
    OpcoesDoPrazoAusentes,
    /// A opção marcada ou o valor de dias não formam um prazo.
    PrazoAtualIlegivel,
    /// O formulário não traz `hdnIdProcedimentos`: o processo não é conferido.
    IdDoProcessoAusenteNoFormulario,
    /// O formulário de cadastro do prazo não foi localizado de forma única.
    FormularioDoPrazoAusente(#[source] crate::formulario_web::ErroSubmissaoFormulario),
    OutroProcesso,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EstadoDoPrazo {
    SemPrazo,
    Data(DataCivil),
    Dias(u16),
    Concluido,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TelaDoPrazo {
    pub(crate) estado: EstadoDoPrazo,
    pub(crate) valor_dos_uteis: String,
    pub(crate) uteis_publicado: bool,
    pub(crate) uteis_marcado: bool,
}

/// `--ate`: o clap recusa a data inexistente (saída 2) antes da sessão.
pub(crate) fn data_do_prazo(valor: &str) -> Result<DataCivil, ErroPrazo> {
    DataCivil::ler(valor).ok_or(ErroPrazo::DataInvalida)
}

/// `--dias`: de 1 a 999; o clap recusa o resto (saída 2).
pub(crate) fn dias_do_prazo(valor: &str) -> Result<u16, ErroPrazo> {
    match valor.parse::<u16>() {
        Ok(dias @ 1..=999) => Ok(dias),
        _ => Err(ErroPrazo::DiasInvalidos),
    }
}

pub(crate) fn interpretar_pedido(
    ate: Option<DataCivil>,
    dias: Option<u16>,
    dias_uteis: bool,
    excluir: bool,
) -> Result<PedidoDePrazo, ErroPrazo> {
    let quantas = u8::from(ate.is_some()) + u8::from(dias.is_some()) + u8::from(excluir);
    if quantas > 1 || (dias_uteis && dias.is_none()) {
        return Err(ErroPrazo::OpcoesIncompativeis);
    }
    if excluir {
        return Ok(PedidoDePrazo::Excluir);
    }
    if let Some(dias) = dias {
        if !(1..=999).contains(&dias) {
            return Err(ErroPrazo::DiasInvalidos);
        }
        return Ok(PedidoDePrazo::Dias {
            dias,
            uteis: dias_uteis,
        });
    }
    if let Some(data) = ate {
        return Ok(PedidoDePrazo::Ate(data));
    }
    Ok(PedidoDePrazo::Ler)
}

/// Lê a tela do prazo. Só o que protege a escrita é conferido: o `action`
/// aponta para `controle_prazo_definir` deste processo e
/// `hdnIdProcedimentos` é o dele. A forma dos controles fica com a
/// derivação do formulário.
pub(crate) fn ler_tela(
    html: &crate::tela_html::HtmlServido,
    id_procedimento: &str,
) -> Result<TelaDoPrazo, ErroPrazo> {
    let dom = crate::tela_html::arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmControlePrazoCadastro")
        .map_err(ErroPrazo::FormularioDoPrazoAusente)?;
    conferir_destino(form, id_procedimento)?;
    ler_controles_da_tela(form, id_procedimento)
}

/// O `action` do formulário é `controlador.php?acao=controle_prazo_definir`
/// com o `id_procedimento` pedido; outro destino recusa antes de qualquer escrita.
fn conferir_destino(
    form: crate::tela_html::Elemento<'_>,
    id_procedimento: &str,
) -> Result<(), ErroPrazo> {
    let action = form
        .atributo("action")
        .ok_or(ErroPrazo::FormularioDeOutroDestino)?;
    let (caminho, consulta) = action
        .split_once('?')
        .ok_or(ErroPrazo::FormularioDeOutroDestino)?;
    if !caminho.ends_with("controlador.php") {
        return Err(ErroPrazo::FormularioDeOutroDestino);
    }
    let consulta =
        ConsultaDoControlador::ler(consulta).map_err(ErroPrazo::ConsultaDoDestinoIlegivel)?;
    let acao = consulta.acao().map_err(ErroPrazo::AcaoDoDestinoIlegivel)?;
    if acao != AcaoDoSei::ControlePrazoDefinir.como_na_url() {
        return Err(ErroPrazo::FormularioDeOutroDestino);
    }
    let id = consulta
        .unico("id_procedimento")
        .map_err(ErroPrazo::ChaveDoDestinoIlegivel)?;
    if id != id_procedimento {
        return Err(ErroPrazo::OutroProcesso);
    }
    Ok(())
}

/// O estado lido das opções publicadas; sem as opções, não há o que ler.
fn estado_dos_controles(
    opcoes_publicadas: bool,
    marcada: Option<&str>,
    data: &str,
    dias: &str,
) -> Result<EstadoDoPrazo, ErroPrazo> {
    if !opcoes_publicadas {
        return Err(ErroPrazo::OpcoesDoPrazoAusentes);
    }
    match marcada {
        Some("1") => DataCivil::ler(data)
            .map(EstadoDoPrazo::Data)
            .ok_or(ErroPrazo::PrazoAtualIlegivel),
        Some("2") => dias
            .parse::<u16>()
            .ok()
            .filter(|n| (1..=999).contains(n))
            .map(EstadoDoPrazo::Dias)
            .ok_or(ErroPrazo::PrazoAtualIlegivel),
        Some("3") => Ok(EstadoDoPrazo::Concluido),
        None => Ok(EstadoDoPrazo::SemPrazo),
        Some(_) => Err(ErroPrazo::PrazoAtualIlegivel),
    }
}

/// Os valores atuais publicados no formulário e o id do processo.
fn ler_controles_da_tela(
    form: crate::tela_html::Elemento<'_>,
    id_procedimento: &str,
) -> Result<TelaDoPrazo, ErroPrazo> {
    let mut opcoes_publicadas = false;
    let mut marcadas: Vec<Option<&str>> = Vec::new();
    let mut data = "";
    let mut dias = "";
    let mut valor_dos_uteis = "on".to_owned();
    let mut uteis_publicado = false;
    let mut uteis_marcado = false;
    let mut id_conferido = false;
    for tag in form.descendentes() {
        let Some(nome) = tag.atributo("name") else {
            continue;
        };
        let valor = tag.atributo("value");
        match nome {
            "rdoPrazo" => {
                opcoes_publicadas = true;
                if tag.presente("checked") {
                    marcadas.push(valor);
                }
            }
            "hdnIdProcedimentos" => {
                if valor != Some(id_procedimento) {
                    return Err(ErroPrazo::OutroProcesso);
                }
                id_conferido = true;
            }
            "txtPrazo" => data = valor.unwrap_or_default(),
            "txtDias" => dias = valor.unwrap_or_default(),
            "chkSinDiasUteis" => {
                uteis_publicado = true;
                uteis_marcado = tag.presente("checked");
                if let Some(v) = valor.filter(|v| !v.is_empty()) {
                    v.clone_into(&mut valor_dos_uteis);
                }
            }
            _ => {}
        }
    }
    if !id_conferido {
        return Err(ErroPrazo::IdDoProcessoAusenteNoFormulario);
    }
    // Marcado sem `value` ou mais de um marcado não dizem qual é o prazo atual.
    let marcada = match marcadas.as_slice() {
        [] => None,
        [Some(valor)] => Some(*valor),
        [None] | [_, _, ..] => return Err(ErroPrazo::PrazoAtualIlegivel),
    };
    let estado = estado_dos_controles(opcoes_publicadas, marcada, data, dias)?;
    Ok(TelaDoPrazo {
        estado,
        valor_dos_uteis,
        uteis_publicado,
        uteis_marcado,
    })
}

/// Campos do usuário para a derivação segura do formulário observado.
/// Dias civis desde 1970-01-01 de uma data civil.
fn dias_civis(valor: DataCivil) -> Option<i64> {
    let mes = time::Month::try_from(valor.mes_ano().mes()).ok()?;
    let data =
        time::Date::from_calendar_date(i32::from(valor.mes_ano().ano()), mes, valor.dia()).ok()?;
    Some((data - time::OffsetDateTime::UNIX_EPOCH.date()).whole_days())
}

/// A releitura confirma o pedido? Para `--dias N`, o SEI da `UnB` guarda e
/// mostra a data certa calculada (cassette processo-prazo-unb, interações
/// 19→21; live de 10/11/2026: `19/11/2026`). Aceita essa data quando fica a
/// N dias corridos de hoje, com folga de um dia para o fuso de Brasília.
/// Com `--dias-uteis`, exige avanço compatível com fins de semana e feriados.
/// `hoje` é o dia civil UTC em dias desde 1970-01-01.
pub(crate) fn releitura_confirma(
    pedido: &PedidoDePrazo,
    verificada: &TelaDoPrazo,
    hoje: i64,
) -> bool {
    match (pedido, &verificada.estado) {
        (PedidoDePrazo::Ate(data_pedida), EstadoDoPrazo::Data(data_relida)) => {
            data_pedida == data_relida
        }
        (PedidoDePrazo::Dias { dias, uteis }, EstadoDoPrazo::Dias(lidos)) => {
            dias == lidos && *uteis == verificada.uteis_marcado
        }
        (PedidoDePrazo::Dias { dias, uteis: false }, EstadoDoPrazo::Data(lida)) => {
            dias_civis(*lida).is_some_and(|d| (d - hoje - i64::from(*dias)).abs() <= 1)
        }
        (PedidoDePrazo::Dias { dias, uteis: true }, EstadoDoPrazo::Data(lida)) => {
            let n = i64::from(*dias);
            let minimo_corridos = n + 2 * ((n - 1) / 5);
            let maximo_corridos = n + 2 * (n / 5 + 1) + 15;
            dias_civis(*lida).is_some_and(|d| {
                let delta = d - hoje;
                delta >= minimo_corridos - 1 && delta <= maximo_corridos
            })
        }
        _ => false,
    }
}

pub(crate) fn campos_do_pedido(
    pedido: &PedidoDePrazo,
    valor_dos_uteis: &str,
) -> Vec<(&'static str, String)> {
    let (opcao, data, dias, uteis) = match pedido {
        PedidoDePrazo::Ate(data) => ("1", data.to_string(), String::new(), false),
        PedidoDePrazo::Dias { dias, uteis } => ("2", String::new(), dias.to_string(), *uteis),
        PedidoDePrazo::Ler | PedidoDePrazo::Excluir => return Vec::new(),
    };
    let mut campos = vec![
        ("rdoPrazo", opcao.to_owned()),
        ("txtPrazo", data),
        ("txtDias", dias),
    ];
    if uteis {
        campos.push(("chkSinDiasUteis", valor_dos_uteis.to_owned()));
    }
    campos
}

#[cfg(test)]
#[path = "processo_prazo/tests.rs"]
mod tests;
