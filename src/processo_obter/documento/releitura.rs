use super::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, ErroDocumentoObter, FimDaLeitura, IndiceLocal,
    NoLido, NumeroProcesso, PedidoDoDocumento, ResolvidoPor, SessaoDoProcesso, SoArvore,
    abrir_documento_com_unidade, localizar,
};
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::processo_concluir::escrita::leitura;
use crate::processo_obter::fluxo::preparar_abertura;

/// Conserva a conferência da unidade da tela de trabalho e relê a árvore
/// do mesmo documento após a escrita.
pub(crate) fn reler_documento_com_unidade<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    antes: &DocumentoNaArvoreAberto,
) -> Result<DocumentoNaArvoreAberto, ErroDocumentoObter> {
    let (Some(trabalho), Some(unidade), Ok(nup), Ok(sistema), Ok(unidade_id)) = (
        &antes.trabalho,
        antes.unidade.as_deref(),
        NumeroProcesso::novo(&antes.processo.nup),
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return abrir_documento_com_unidade(sessao, pedido, indice, envio);
    };
    if !compativel_com_unidade(trabalho.as_str(), sistema, unidade_id) {
        return abrir_documento_com_unidade(sessao, pedido, indice, envio);
    }
    let leitura = leitura(&nup, Some(unidade), true);
    let (mut contexto, mut rede) = preparar_abertura(sessao, &leitura, indice, envio)?;
    let numero = pedido.numero.as_str();
    contexto.documento_procurado = Some(numero);
    let (aberta, unidade) = rede.abrir(&contexto, trabalho.as_str(), &antes.processo.id)?;
    let no = localizar(&aberta.arvore.documentos, numero)?
        .ok_or(ErroDocumentoObter::DocumentoAusenteDaArvore)?;
    if no.id != antes.id_documento {
        return Err(ErroDocumentoObter::NumeroSeiDaArvoreDiferenteDoPedido);
    }
    let lido = NoLido {
        html: &aberta.html,
        no,
        processo: &aberta.arvore.processo,
        unidade: Some(unidade),
        resolvido_por: ResolvidoPor::PesquisaRapida,
        trabalho: None,
    };
    SoArvore(true).concluir(&contexto.instalacao, &mut rede, lido, numero)
}
