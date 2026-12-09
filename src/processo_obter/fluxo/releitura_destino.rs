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
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    let trabalho = destino.trabalhar.as_str();
    if destino.numero != pedido.nup.as_str() || !compativel_com_unidade(trabalho, sistema, unidade)
    {
        return Ok(None);
    }
    let (contexto, mut rede) = preparar_abertura(sessao, pedido, indice, envio)?;
    let (arvore, _) = rede.abrir(&contexto, trabalho, &destino.id_procedimento)?;
    Ok(Some(arvore.arvore))
}
