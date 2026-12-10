//! Pesquisa em documentos (`ies documento buscar`, Refs #61): a mesma tela
//! e o mesmo fluxo de `processo buscar`, com `#optDocumentos`. Formas
//! observadas nas 26 pesquisas em documentos do acervo público e nas
//! páginas de `pesquisa-paginas-*` (sete instalações): linhas com o link do
//! processo (com `id_documento`), o do documento (`documento_visualizar` ou
//! `documento_download_anexo`) e o número SEI à direita; o número SEI exato
//! responde 302 para `procedimento_trabalhar` com `id_documento`.
use super::ErroResultadoPesquisa;
use super::redirecionamento::UrlDeTrabalho;
use super::resposta::FaixaDaPesquisa;
use crate::dominio::IdProcedimento;
use crate::processo::{NumeroProcesso, NumeroProcessoInvalido};

mod envio;
mod linhas;

pub(crate) use envio::EmDocumentos;
#[cfg(test)]
pub(crate) use envio::ler_resposta_de_documentos;
pub(crate) use linhas::ler_documentos;

/// Chave separada das ofertas de processo: uma URL `procedimento_trabalhar`
/// que seleciona documento não pode ocupar o espaço do `id_procedimento`.
pub(crate) fn alvo_do_trabalho_documental(numero: &str) -> String {
    format!("documento-numero:{numero}")
}

/// Um documento da página observada: só o que a linha mostra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DocumentoEncontrado {
    /// Texto do número SEI à direita, opaco.
    pub(crate) numero_sei: String,
    /// Texto do link do documento (tipo e número na árvore).
    pub(crate) rotulo: String,
    /// NUP do processo, opaco.
    pub(crate) processo: NumeroProcesso,
    /// Sigla de "Unidade:", lida da sub-linha de metadados (sem ela, erro).
    pub(crate) unidade: String,
    /// Data publicada nos metadados, com o sentido indicado no rótulo.
    pub(crate) data: DataObservada,
    /// O link do documento é `documento_download_anexo`.
    pub(crate) anexo: bool,
    /// Oferta assinada privada, nunca serializada na resposta da CLI.
    pub(crate) oferta_trabalho: Option<OfertaDeTrabalhoDocumental>,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct OfertaDeTrabalhoDocumental {
    pub(crate) href: String,
    pub(crate) id_documento: String,
}

impl std::fmt::Debug for OfertaDeTrabalhoDocumental {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OfertaDeTrabalhoDocumental(<redigida>)")
    }
}

/// Data da linha como publicada, sem inferir o significado de "Data:".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DataObservada {
    Inclusao(String),
    Data(String),
}

/// Uma página da lista de documentos, com total e faixa da barra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ListaDeDocumentos {
    pub(crate) documentos: Vec<DocumentoEncontrado>,
    pub(crate) total_declarado: u64,
    pub(crate) faixa: FaixaDaPesquisa,
    /// Posições da faixa da barra sem linha na tabela (Goiás 5.0.3).
    pub(crate) linhas_ausentes_da_faixa: u64,
}

/// As três respostas observadas da pesquisa em documentos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RespostaDeDocumentos {
    /// 302 interpretado sem GET, com uma oferta privada para outro comando.
    DocumentoUnico {
        documento: String,
        processo: IdProcedimento,
        oferta: UrlDeTrabalho,
    },
    Lista(ListaDeDocumentos),
    /// Nada para esta conta/unidade; não prova inexistência.
    SemResultado,
}

/// um erro por fato verificável da linha de documento.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroDocumentoDaPesquisa {
    /// Recusa da leitura comum do link do processo e da árvore.
    Linha(#[from] ErroResultadoPesquisa),
    LinhaDeDocumentoSemIdDocumentoNoLinkDoProcesso,
    LinkDoDocumentoDiferenteDoProcesso,
    NumeroSeiComLinkDiferenteDoDocumento,
    LinhaDaPesquisaForaDeUmRegistro,
    NumeroDoProcesso(#[from] NumeroProcessoInvalido),
    CelulaDoTituloDoDocumentoAusenteOuRepetida,
    DataDeInclusaoForaDaFormaObservada,
    DataDoDocumentoForaDaFormaObservada,
    /// Sub-linha de metadados sem "Unidade:" ou com o valor vazio.
    UnidadeDoDocumentoAusente,
    /// Sub-linha de metadados sem "Inclusão:" nem "Data:".
    InclusaoDoDocumentoAusente,
    LinkDaLinhaDeDocumentoNaoReconhecido,
    LinkDoDocumentoAusenteNaLinha,
    LinksDoDocumentoRepetidosNaLinha,
    MetadadoDoDocumentoRepetido,
    NumeroSeiAusenteNaLinha,
    NumeroSeiRepetidoNaPesquisa,
    RotuloDoDocumentoAusente,
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_fluxo;

#[cfg(test)]
pub(crate) mod tests_fixtures;
