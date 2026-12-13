//! Consulta read-only de tipos de documento externo, extensões e conferências.
use crate::documento_externo_incluir::cadastro::{
    conferencias_oferecidas, extensoes_permitidas, series_oferecidas,
};
use crate::documento_externo_incluir::fluxo::abrir_cadastro_inicial;
use crate::indice_local::IndiceLocal;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso};
use crate::tela_html::arvore;
use anyhow::ensure;
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct TipoDocumentoExterno {
    pub(crate) id: String,
    pub(crate) nome: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ExtensaoPermitida {
    pub(crate) extensao: String,
    pub(crate) limite_mb: u64,
    pub(crate) limite_bytes: u64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct TipoConferencia {
    pub(crate) id: String,
    pub(crate) nome: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ListaTiposDocumentoExterno {
    pub(crate) processo: String,
    pub(crate) unidade: String,
    pub(crate) requisicoes: u32,
    pub(crate) tipos: Vec<TipoDocumentoExterno>,
    pub(crate) total: usize,
    pub(crate) extensoes_permitidas: Vec<ExtensaoPermitida>,
    pub(crate) tipos_conferencia: Vec<TipoConferencia>,
}

pub(crate) fn listar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade_pedida: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> anyhow::Result<ListaTiposDocumentoExterno> {
    let mut rede = Contador::novo(envio);
    let inicial = abrir_cadastro_inicial(sessao, nup, unidade_pedida, indice, &mut rede)?;
    let dom = arvore(&inicial.html);
    if let Some(unidade_tela) = crate::controle_contexto::unidade_html(&dom)? {
        ensure!(
            unidade_tela == inicial.unidade,
            "Unidade da tela diferente da unidade ativa"
        );
    }
    let tipos: Vec<_> = series_oferecidas(&dom)?
        .into_iter()
        .map(|(id, nome)| TipoDocumentoExterno { id, nome })
        .collect();
    let extensoes_permitidas = extensoes_permitidas(&dom)?
        .into_iter()
        .map(|(extensao, limite_mb)| ExtensaoPermitida {
            extensao,
            limite_mb,
            limite_bytes: limite_mb.saturating_mul(1024 * 1024),
        })
        .collect();
    let tipos_conferencia = conferencias_oferecidas(&dom)
        .into_iter()
        .map(|(id, nome)| TipoConferencia { id, nome })
        .collect();
    let total = tipos.len();
    Ok(ListaTiposDocumentoExterno {
        processo: nup.as_str().to_owned(),
        unidade: inicial.unidade,
        requisicoes: u32::from(rede.feitas()),
        tipos,
        total,
        extensoes_permitidas,
        tipos_conferencia,
    })
}
