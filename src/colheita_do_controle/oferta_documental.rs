use super::{Colheita, registrar};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::unidade_dos_links;
use crate::pesquisa_web::redirecionamento::{OrigemDoTrabalho, conferir_trabalho};

impl Colheita<'_> {
    /// Guarda a URL publicada na linha documental, em namespace separado do
    /// `id_procedimento`; a árvore será conferida pelo consumidor.
    pub(crate) fn colher_trabalho_documental(
        &self,
        url_da_pesquisa: &str,
        numero: &str,
        id_documento: &str,
        href: &str,
    ) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        if crate::indice_local::conferir_numero_sei(numero).is_err() {
            return;
        }
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let Ok(sistema) = id_decimal(&alvo.url_do_controle, "infra_sistema") else {
            return;
        };
        if id_decimal(url_da_pesquisa, "infra_unidade_atual") != Ok(unidade.as_str())
            || id_decimal(url_da_pesquisa, "infra_sistema") != Ok(sistema)
        {
            return;
        }
        let Ok(conferido) = conferir_trabalho(
            Some(href),
            url_da_pesquisa,
            &alvo.instalacao,
            OrigemDoTrabalho::Pesquisa,
        ) else {
            return;
        };
        if crate::pesquisa_web::redirecionamento::documento_do_trabalho(&conferido.trabalho)
            .as_deref()
            != Ok(id_documento)
        {
            return;
        }
        let chave = crate::pesquisa_web::documentos::alvo_do_trabalho_documental(numero);
        registrar(
            alvo,
            &unidade,
            AcaoDoSei::ProcedimentoTrabalhar,
            &chave,
            conferido.trabalho.as_str(),
        );
    }
}
