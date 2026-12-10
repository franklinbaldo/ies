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

/// Lê outro documento pela árvore conferida neste lote, se o NUP foi
/// informado ou se o índice e a árvore concordam sobre o número SEI e o ID.
pub(crate) fn obter_documento_na_arvore_do_lote<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    versoes: PedidoDeVersoes,
    indice: &IndiceLocal,
    envio: &mut V,
    propriedades: bool,
    arvore: &ArvoreDoLote,
) -> Result<Option<DocumentoObtido>, ErroDocumentoObter> {
    ler_na_arvore_do_lote(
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
    ler_na_arvore_do_lote(sessao, pedido, indice, envio, arvore, leitura)?
        .ok_or(ErroDocumentoObter::NumeroSeiAusenteDaArvoreDoProcesso)
}

fn ler_na_arvore_do_lote<V: EnvioDoProcesso, F: FimDaLeitura>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    arvore: &ArvoreDoLote,
    leitura: F,
) -> Result<Option<F::Lido>, ErroDocumentoObter> {
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroDocumentoObter::Processo(
        ErroProcessoObter::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    ))?;
    let do_indice = match pedido.processo {
        Some(nup) if nup.as_str() == arvore.nup => None,
        Some(_) => {
            return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(
                ErroArvore::IdentidadeDoProcessoDiferenteDaPedida,
            )));
        }
        None => {
            let Some(documento) = indice.documento_por_numero(&instalacao, pedido.numero.as_str())
            else {
                return Ok(None);
            };
            if documento.id_procedimento != arvore.id_procedimento
                || pedido.unidade.is_some_and(|sigla| {
                    let normalizada = sigla.split_whitespace().collect::<Vec<_>>().join(" ");
                    arvore.unidade.as_deref() != Some(normalizada.as_str())
                })
            {
                return Ok(None);
            }
            Some(documento.id_documento)
        }
    };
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
    let aberta = match ler_arvore_aberta(&contexto, &arvore.html, &arvore.id_procedimento) {
        Ok(aberta) => aberta,
        Err(_) if do_indice.is_some() => return Ok(None),
        Err(e) => return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(e))),
    };
    if aberta.arvore.processo.id != arvore.id_procedimento
        || aberta.arvore.processo.nup != arvore.nup
    {
        if do_indice.is_some() {
            return Ok(None);
        }
        return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(
            ErroArvore::IdentidadeDoProcessoDiferenteDaPedida,
        )));
    }
    let localizado = localizar(&aberta.arvore.documentos, pedido.numero.as_str());
    let no = match do_indice.as_deref() {
        Some(esperado) => match localizado {
            Ok(Some(no)) if no.id == esperado => no,
            _ => return Ok(None),
        },
        None => localizado?.ok_or(ErroDocumentoObter::NumeroSeiAusenteDaArvoreDoProcesso)?,
    };
    let mut rede = Rede {
        envio,
        cookie,
        requisicoes: crate::transporte::contagem::ContagemDeRequisicoes::default(),
        controle_do_relogin: None,
        controle_da_abertura: None,
    };
    let lido = NoLido {
        html: &arvore.html,
        no,
        processo: &aberta.arvore.processo,
        unidade: arvore.unidade.clone(),
        resolvido_por: if do_indice.is_some() {
            ResolvidoPor::IndiceLink
        } else {
            arvore.resolvido_por
        },
        trabalho: None,
        trabalho_processual: None,
        arvore_publicada: None,
    };
    leitura
        .concluir(&contexto, &mut rede, lido, pedido.numero.as_str())
        .map(Some)
}
