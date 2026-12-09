use super::{NaturezaDoDocumento, ProcessoNaArvore, ResolvidoPor};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::processo_obter::SessaoDoProcesso;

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
    pub(crate) trabalho_processual: Option<String>,
}

impl DocumentoNaArvoreAberto {
    // Um link de trabalho associado ao documento pode deixar de abrir a
    // origem após excluir ou mover o documento.
    pub(crate) fn trabalho_da_origem(&self, sessao: &SessaoDoProcesso<'_>) -> Option<&str> {
        let url = self.trabalho_processual.as_deref()?;
        let consulta = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q)).ok()?;
        let sistema = id_decimal(sessao.url_do_controle, "infra_sistema").ok()?;
        let unidade = id_decimal(sessao.url_do_controle, "infra_unidade_atual").ok()?;
        let mut ids = consulta
            .valores("id_protocolo")
            .chain(consulta.valores("id_procedimento"));
        (consulta.sem_chaves_repetidas()
            && consulta.acao() == Ok(AcaoDoSei::ProcedimentoTrabalhar.como_na_url())
            && ids.next() == Some(self.processo.id.as_str())
            && ids.next().is_none()
            && consulta.valores("id_documento").next().is_none()
            && consulta.unico("infra_sistema") == Ok(sistema)
            && consulta.unico("infra_unidade_atual") == Ok(unidade))
        .then_some(url)
    }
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
