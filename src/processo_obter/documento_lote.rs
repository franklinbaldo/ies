//! Reúso efêmero de uma árvore conferida na mesma execução da CLI.
use super::*;
use crate::arvore_processo::ErroArvore;
use crate::processo_obter::abertura::ler_arvore_aberta;

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct ArvoreDoLote {
    pub(crate) nup: String,
    pub(crate) id_procedimento: String,
    pub(crate) html: crate::tela_html::HtmlServido,
    pub(crate) unidade: Option<String>,
    pub(crate) resolvido_por: ResolvidoPor,
}

impl std::fmt::Debug for ArvoreDoLote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArvoreDoLote")
            .field("nup", &self.nup)
            .field("id_procedimento", &self.id_procedimento)
            .field("html", &"<redigido>")
            .finish_non_exhaustive()
    }
}

/// Lê outro documento pela árvore já conferida neste mesmo lote. A chamada
/// só é válida quando a árvore veio de um resultado anterior do lote.
pub(crate) fn obter_documento_na_arvore_do_lote<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    versoes: PedidoDeVersoes,
    indice: &IndiceLocal,
    envio: &mut V,
    propriedades: bool,
    arvore: &ArvoreDoLote,
) -> Result<DocumentoObtido, ErroDocumentoObter> {
    concluir_na_arvore_do_lote(
        sessao,
        pedido,
        indice,
        envio,
        arvore,
        LeituraDoNo {
            anexo: pedido.anexo,
            versoes,
            propriedades,
            indice,
            url_do_controle: sessao.url_do_controle,
        },
    )
}

pub(super) fn concluir_na_arvore_do_lote<V: EnvioDoProcesso, F: FimDaLeitura>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    arvore: &ArvoreDoLote,
    leitura: F,
) -> Result<F::Lido, ErroDocumentoObter> {
    if pedido.processo.map(NumeroProcesso::as_str) != Some(arvore.nup.as_str()) {
        return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(
            ErroArvore::IdentidadeDoProcessoDiferenteDaPedida,
        )));
    }
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroDocumentoObter::Processo(
        ErroProcessoObter::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    ))?;
    let cookie = sessao
        .cookie
        .lido()
        .map_err(|f| ErroDocumentoObter::Processo(ErroProcessoObter::Transporte(f)))?;
    let contexto = Contexto {
        instalacao,
        nup: &arvore.nup,
        unidade_pedida: pedido.unidade,
        geracao: crate::sessao_login::geracao_da_sessao(&cookie),
        unidade_id: unidade_dos_links(sessao.url_do_controle).ok(),
        sistema_id: crate::consulta_do_controlador::id_decimal(
            sessao.url_do_controle,
            "infra_sistema",
        )
        .ok()
        .map(str::to_owned),
        indice,
        cookie: sessao.cookie,
        documento_procurado: Some(pedido.numero.as_str()),
        permitir_leitura_parcial: false,
    };
    let aberta = ler_arvore_aberta(&contexto, &arvore.html, &arvore.id_procedimento)
        .map_err(|e| ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(e)))?;
    if aberta.arvore.processo.id != arvore.id_procedimento
        || aberta.arvore.processo.nup != arvore.nup
    {
        return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(
            ErroArvore::IdentidadeDoProcessoDiferenteDaPedida,
        )));
    }
    let no = localizar(&aberta.arvore.documentos, pedido.numero.as_str())?
        .ok_or(ErroDocumentoObter::NumeroSeiAusenteDaArvoreDoProcesso)?;
    let mut rede = Rede {
        envio,
        cookie,
        requisicoes: crate::transporte::contagem::ContagemDeRequisicoes::default(),
    };
    let lido = NoLido {
        html: &arvore.html,
        no,
        processo: &aberta.arvore.processo,
        unidade: arvore.unidade.clone(),
        resolvido_por: arvore.resolvido_por,
        trabalho: None,
        trabalho_processual: None,
        arvore_publicada: None,
    };
    leitura.concluir(
        &contexto.instalacao,
        &mut rede,
        lido,
        pedido.numero.as_str(),
    )
}
