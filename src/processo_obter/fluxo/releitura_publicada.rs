use super::{
    EnvioDoProcesso, ErroProcessoObter, Lida, PedidoDoProcesso, SessaoDoProcesso, preparar_abertura,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{ArvoreLida, EnderecoDaArvore};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;
use crate::processo_obter::abertura::{ArvoreAberta, ler_arvore_aberta};
use crate::tela_html::HtmlServido;

/// Relê uma árvore publicada pela tela de trabalho conferida no mesmo comando.
pub(crate) fn reler_arvore_publicada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    Ok(
        reler_arvore_publicada_com_html(sessao, pedido, indice, envio, endereco, id)?
            .map(|aberta| aberta.arvore),
    )
}

/// Relê a árvore e entrega o HTML conferido a quem ainda precisa ler uma ação.
pub(crate) fn reler_html_da_arvore_publicada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<HtmlServido>, ErroProcessoObter> {
    Ok(
        reler_arvore_publicada_com_html(sessao, pedido, indice, envio, endereco, id)?
            .map(|aberta| aberta.html),
    )
}

pub(in crate::processo_obter) fn reler_arvore_publicada_com_html<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    endereco: &EnderecoDaArvore,
    id: &str,
) -> Result<Option<ArvoreAberta>, ErroProcessoObter> {
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    let url = endereco.as_str();
    if pedido.unidade.is_some() || !compativel_com_unidade(url, sistema, unidade) {
        return Ok(None);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    match rede.get(url)? {
        Lida::Html { html, .. } => {
            let aberta = ler_arvore_aberta(&contexto, &html, id)?;
            let aberta =
                crate::processo_obter::pastas::completar(&contexto, &mut rede, &html, aberta)?;
            Ok(Some(aberta))
        }
        Lida::Login => Err(ErroProcessoObter::SessaoEncerrada(
            crate::erro_publico::SessaoEncerrada,
        )),
        Lida::Redirecionamento(_) | Lida::Falha(_) => {
            contexto.esquecer_link(AcaoDoSei::ProcedimentoVisualizar, id);
            Ok(None)
        }
    }
}
