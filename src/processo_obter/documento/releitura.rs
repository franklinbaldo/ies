use super::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, ErroDocumentoObter, FimDaLeitura, IndiceLocal,
    NoLido, NumeroProcesso, PedidoDoDocumento, ResolvidoPor, SessaoDoProcesso, SoArvore,
    abrir_documento_com_unidade, localizar,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::NaturezaDoDocumento;
use crate::colheita_do_controle::compativel_com_unidade;
use crate::consulta_do_controlador::id_decimal;
use crate::processo_concluir::escrita::leitura;
use crate::processo_obter::ErroProcessoObter;
use crate::processo_obter::abertura::Lida;
use crate::processo_obter::fluxo::{
    preparar_abertura, reler_arvore_publicada_com_html, reler_arvore_publicada_com_html_e_unidade,
};
use crate::processo_obter::validacao_acesso::abrir_trabalho;
use crate::tela_html::HtmlServido;

/// Relê a árvore observada no mesmo comando e reconfirma o documento.
pub(crate) fn reler_html_do_documento_publicado<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    antes: &DocumentoNaArvoreAberto,
) -> Result<Option<HtmlServido>, ErroDocumentoObter> {
    if indice.ligado() {
        return Ok(None);
    }
    Ok(reler_documento_publicado(sessao, pedido, indice, envio, antes)?.map(|lido| lido.html))
}

pub(crate) struct DocumentoPublicadoRelido {
    pub(crate) html: HtmlServido,
    pub(crate) natureza: NaturezaDoDocumento,
}

/// Relê a árvore publicada e confere a identidade do nó antes de expor seu estado.
pub(crate) fn reler_documento_publicado<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    antes: &DocumentoNaArvoreAberto,
) -> Result<Option<DocumentoPublicadoRelido>, ErroDocumentoObter> {
    let (Some(endereco), Ok(nup)) = (
        &antes.arvore_publicada,
        NumeroProcesso::novo(&antes.processo.nup),
    ) else {
        return Ok(None);
    };
    let leitura = leitura(&nup, pedido.unidade, false);
    let Some(aberta) = reler_arvore_publicada_com_html(
        sessao,
        &leitura,
        indice,
        envio,
        endereco,
        &antes.processo.id,
    )?
    else {
        return Ok(None);
    };
    let no = localizar(&aberta.arvore.documentos, pedido.numero.as_str())?
        .ok_or(ErroDocumentoObter::DocumentoAusenteDaArvore)?;
    if no.id != antes.id_documento {
        return Err(ErroDocumentoObter::NumeroSeiDaArvoreDiferenteDoPedido);
    }
    Ok(Some(DocumentoPublicadoRelido {
        html: aberta.html,
        natureza: no.natureza.clone(),
    }))
}

/// Releitura direta depois de uma tela de trabalho que confirmou a unidade
/// pedida nesta mesma operação.
pub(crate) fn reler_html_do_documento_publicado_com_unidade<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    antes: &DocumentoNaArvoreAberto,
) -> Result<Option<HtmlServido>, ErroDocumentoObter> {
    if !pedido
        .unidade
        .is_some_and(|unidade| antes.unidade.as_deref() == Some(unidade))
    {
        return Ok(None);
    }
    let (Some(endereco), Ok(nup)) = (
        &antes.arvore_publicada,
        NumeroProcesso::novo(&antes.processo.nup),
    ) else {
        return Ok(None);
    };
    let leitura = leitura(&nup, pedido.unidade, false);
    let Some(aberta) = reler_arvore_publicada_com_html_e_unidade(
        sessao,
        &leitura,
        indice,
        envio,
        endereco,
        &antes.processo.id,
    )?
    else {
        return Ok(None);
    };
    let no = localizar(&aberta.arvore.documentos, pedido.numero.as_str())?
        .ok_or(ErroDocumentoObter::DocumentoAusenteDaArvore)?;
    if no.id != antes.id_documento {
        return Err(ErroDocumentoObter::NumeroSeiDaArvoreDiferenteDoPedido);
    }
    Ok(Some(aberta.html))
}

/// Conserva a conferência da unidade da tela de trabalho e relê a árvore
/// do mesmo documento após a escrita.
pub(crate) fn reler_documento_com_unidade<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    antes: &DocumentoNaArvoreAberto,
) -> Result<DocumentoNaArvoreAberto, ErroDocumentoObter> {
    let trabalho = antes
        .trabalho
        .as_ref()
        .map(|url| url.as_str())
        .or_else(|| antes.trabalho_da_origem(sessao));
    let (Some(trabalho), Some(unidade), Ok(nup), Ok(sistema), Ok(unidade_id)) = (
        trabalho,
        antes.unidade.as_deref(),
        NumeroProcesso::novo(&antes.processo.nup),
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return abrir_documento_com_unidade(sessao, pedido, indice, envio);
    };
    if !compativel_com_unidade(trabalho, sistema, unidade_id) {
        return abrir_documento_com_unidade(sessao, pedido, indice, envio);
    }
    let leitura = leitura(&nup, Some(unidade), true);
    let (mut contexto, mut rede) = preparar_abertura(sessao, &leitura, indice, envio)?;
    let numero = pedido.numero.as_str();
    contexto.documento_procurado = Some(numero);
    let (html, mime) = match rede.get(trabalho)? {
        Lida::Html { html, mime } => (html, mime),
        Lida::Login => {
            return Err(
                ErroProcessoObter::SessaoEncerrada(crate::erro_publico::SessaoEncerrada).into(),
            );
        }
        Lida::Redirecionamento(_) | Lida::Falha(_) => {
            contexto.esquecer_link_lido(
                AcaoDoSei::ProcedimentoTrabalhar,
                &antes.processo.id,
                trabalho,
            );
            return abrir_documento_com_unidade(sessao, pedido, indice, envio);
        }
    };
    let (aberta, unidade) = abrir_trabalho(
        &mut rede,
        &contexto,
        trabalho,
        &antes.processo.id,
        (&html, &mime),
    )?;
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
        trabalho_processual: None,
        arvore_publicada: aberta.endereco.as_ref(),
    };
    SoArvore(true).concluir(&contexto, &mut rede, lido, numero)
}
