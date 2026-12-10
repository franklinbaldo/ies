use super::{Colheita, registrar};
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::unidade_dos_links;
use crate::pesquisa_web::redirecionamento::{
    UrlDeTrabalho, conferir_trabalho_processual_da_pesquisa,
};

impl Colheita<'_> {
    /// Guarda a oferta exata sem promover o termo pesquisado a NUP confirmado.
    pub(crate) fn colher_trabalho_processual_exato(&self, nup: &str, trabalho: &UrlDeTrabalho) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        let Some(nup) = iesei::processos::nup_da_pesquisa(nup) else {
            return;
        };
        let chave = chave_processual(&nup);
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let Some(oferta) = conferir_trabalho_processual_da_pesquisa(
            trabalho.as_str(),
            &alvo.url_do_controle,
            &alvo.instalacao,
        ) else {
            return;
        };
        registrar(
            alvo,
            &unidade,
            AcaoDoSei::ProcedimentoTrabalhar,
            &chave,
            oferta.trabalho.as_str(),
        );
    }
}

pub(crate) fn alvo_do_trabalho_processual(nup: &str) -> Option<String> {
    iesei::processos::nup_formatado(nup).then(|| chave_processual(nup))
}

fn chave_processual(nup: &str) -> String {
    format!("processo-nup:{nup}")
}
