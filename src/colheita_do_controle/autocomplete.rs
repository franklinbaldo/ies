use super::{Alvo, Colheita, id_decimal};
use crate::acao_do_sei::{AcaoAjaxDoSei, AcaoDoSei};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::indice_local::{ChaveDoAutocomplete, OfertaDeAutocomplete};

impl Colheita<'_> {
    pub(crate) fn oferta_autocomplete(
        &self,
        acao: AcaoAjaxDoSei,
        unidade_pedida: Option<&str>,
    ) -> Option<OfertaDeAutocomplete> {
        let alvo = self.alvo.as_ref()?;
        let origem = alvo.instalacao.url_base();
        let chave = alvo.chave_autocomplete(&origem, acao)?;
        let oferta = alvo.indice.oferta_autocomplete(&chave)?;
        if !alvo.confere_autocomplete(&origem, &oferta, acao) {
            alvo.indice.esquecer_autocomplete_lido(&chave, &oferta);
            return None;
        }
        if let Some(pedida) = unidade_pedida {
            let pedida = pedida.split_whitespace().collect::<Vec<_>>().join(" ");
            if pedida != oferta.sigla {
                return None;
            }
        }
        Some(oferta)
    }

    pub(crate) fn guardar_autocomplete(&self, acao: AcaoAjaxDoSei, oferta: &OfertaDeAutocomplete) {
        let Some(alvo) = &self.alvo else { return };
        let origem = alvo.instalacao.url_base();
        if let Some(chave) = alvo.chave_autocomplete(&origem, acao)
            && alvo.confere_autocomplete(&origem, oferta, acao)
        {
            alvo.indice.guardar_autocomplete(&chave, oferta);
        }
    }

    pub(crate) fn esquecer_autocomplete_lido(
        &self,
        acao: AcaoAjaxDoSei,
        oferta: &OfertaDeAutocomplete,
    ) {
        let Some(alvo) = &self.alvo else { return };
        let origem = alvo.instalacao.url_base();
        if let Some(chave) = alvo.chave_autocomplete(&origem, acao) {
            alvo.indice.esquecer_autocomplete_lido(&chave, oferta);
        }
    }
}

impl Alvo<'_> {
    fn chave_autocomplete<'a>(
        &'a self,
        origem: &'a str,
        acao: AcaoAjaxDoSei,
    ) -> Option<ChaveDoAutocomplete<'a>> {
        Some(ChaveDoAutocomplete {
            origem,
            geracao: &self.geracao,
            unidade: id_decimal(&self.url_do_controle, "infra_unidade_atual").ok()?,
            acao,
        })
    }

    fn confere_autocomplete(
        &self,
        origem: &str,
        oferta: &OfertaDeAutocomplete,
        acao: AcaoAjaxDoSei,
    ) -> bool {
        let Some(referer) = oferta
            .referer
            .strip_prefix(&format!("{origem}/controlador.php?"))
        else {
            return false;
        };
        let Some(consulta) = oferta.url_relativa.strip_prefix("controlador_ajax.php?") else {
            return false;
        };
        let (Ok(referer), Ok(consulta)) = (
            ConsultaDoControlador::ler(referer),
            ConsultaDoControlador::ler(consulta),
        ) else {
            return false;
        };
        referer.sem_chaves_repetidas()
            && referer.acao() == Ok(AcaoDoSei::ProtocoloPesquisar.como_na_url())
            && consulta.sem_chaves_repetidas()
            && consulta.unico("acao_ajax") == Ok(acao.como_na_url())
            && !oferta.sigla.is_empty()
            && !oferta.sigla.chars().any(char::is_control)
            && ["infra_sistema", "infra_unidade_atual"]
                .into_iter()
                .all(|chave| {
                    id_decimal(&self.url_do_controle, chave).is_ok_and(|valor| {
                        referer.unico(chave) == Ok(valor) && consulta.unico(chave) == Ok(valor)
                    })
                })
    }
}
