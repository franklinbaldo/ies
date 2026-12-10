use super::{
    EnvioDoProcesso, ErroProcessoObter, PedidoDoProcesso, SessaoDoProcesso, preparar_abertura,
};
use crate::arvore_processo::{ArvoreLida, DestinoDoMovido};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;

/// O link vem da árvore fresca da origem, após o POST de movimentação.
pub(crate) fn reler_arvore_do_destino<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    destino: &DestinoDoMovido,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    if destino.numero != pedido.nup.as_str() {
        return Ok(None);
    }
    abrir_arvore_pelo_trabalho(
        sessao,
        pedido,
        indice,
        envio,
        destino.trabalhar.as_str(),
        &destino.id_procedimento,
    )
}

/// Abre trabalho e árvore a partir de uma oferta já conferida da sessão.
pub(crate) fn abrir_arvore_pelo_trabalho<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    trabalho: &str,
    id: &str,
) -> Result<Option<ArvoreLida>, ErroProcessoObter> {
    Ok(
        abrir_arvore_pelo_trabalho_com_html(sessao, pedido, indice, envio, trabalho, id)?
            .map(|(arvore, _)| arvore),
    )
}

/// Variante que também devolve o HTML fresco da árvore para uma leitura
/// independente do formulário publicado nela.
pub(crate) fn abrir_arvore_pelo_trabalho_com_html<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    trabalho: &str,
    id: &str,
) -> Result<Option<(ArvoreLida, crate::tela_html::HtmlServido)>, ErroProcessoObter> {
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    if !compativel_com_unidade(trabalho, sistema, unidade) {
        return Ok(None);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    let (arvore, _) = rede.abrir(&contexto, trabalho, id)?;
    Ok(Some((arvore.arvore, arvore.html)))
}
