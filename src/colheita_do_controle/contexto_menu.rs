use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;

/// Alguns menus publicam apenas `acao` e `infra_hash`. A página de origem
/// ainda limita essa oferta à sessão e unidade que a publicaram.
pub(super) fn serve_a_unidade(url: &str, sistema: &str, unidade: &str, acao: AcaoDoSei) -> bool {
    if crate::consulta_do_controlador::id_decimal(url, "infra_sistema") == Ok(sistema)
        && crate::consulta_do_controlador::id_decimal(url, "infra_unidade_atual") == Ok(unidade)
    {
        return true;
    }
    acao == AcaoDoSei::AcompanhamentoListar && compativel_com_unidade(url, sistema, unidade)
}

/// Uma oferta derivada de uma página escopada pode omitir o contexto da URL.
pub(crate) fn compativel_com_unidade(url: &str, sistema: &str, unidade: &str) -> bool {
    let Some(partes) = crate::url_observada::UrlHttps::interpretar(url) else {
        return false;
    };
    let Some(consulta) = partes.consulta else {
        return false;
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    parametro_ausente_ou_igual(&consulta, "infra_sistema", sistema)
        && parametro_ausente_ou_igual(&consulta, "infra_unidade_atual", unidade)
}

fn parametro_ausente_ou_igual(
    consulta: &ConsultaDoControlador<'_>,
    chave: &str,
    esperado: &str,
) -> bool {
    let mut valores = consulta.valores(chave);
    match (valores.next(), valores.next()) {
        (None, None) => true,
        (Some(valor), None) => valor == esperado,
        _ => false,
    }
}
