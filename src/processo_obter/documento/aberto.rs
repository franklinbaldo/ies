use super::{NaturezaDoDocumento, ProcessoNaArvore, ResolvidoPor};

/// O documento conferido na árvore e o HTML dela (com URLs assinadas:
/// `Debug` redigido).
#[derive(PartialEq, Eq)]
pub(crate) struct DocumentoNaArvoreAberto {
    pub(crate) numero: String,
    pub(crate) id_documento: String,
    pub(crate) rotulo: String,
    pub(crate) natureza: NaturezaDoDocumento,
    pub(crate) processo: ProcessoNaArvore,
    pub(crate) unidade: Option<String>,
    pub(crate) resolvido_por: ResolvidoPor,
    pub(crate) html: crate::tela_html::HtmlServido,
    pub(crate) requisicoes: u8,
    /// O cookie que a abertura leu e conferiu: a escrita não o relê.
    pub(crate) cookie: crate::transporte::sessao::CookieLido,
    pub(crate) trabalho: Option<crate::pesquisa_web::redirecionamento::UrlDeTrabalho>,
    pub(crate) endereco_da_arvore: Option<crate::arvore_processo::EnderecoDaArvore>,
}

impl std::fmt::Debug for DocumentoNaArvoreAberto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentoNaArvoreAberto")
            .field("numero", &self.numero)
            .field("id_documento", &self.id_documento)
            .field("processo", &self.processo)
            .field("html", &"<redigido>")
            .finish_non_exhaustive()
    }
}
