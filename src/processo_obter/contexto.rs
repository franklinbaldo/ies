use super::abertura::{CAMPO, PESQUISA_RAPIDA};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ArvoreLida;
use crate::formulario_web::{TelaServida, derivar_submissao};
use crate::indice_local::{ChaveDoLink, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte::sessao::CookieDaSessao;

/// O que o comando sabe antes da primeira requisição.
pub(super) struct Contexto<'a> {
    pub(super) instalacao: Instalacao,
    pub(super) nup: &'a str,
    pub(super) unidade_pedida: Option<&'a str>,
    pub(super) geracao: String,
    /// `infra_unidade_atual` da URL do Controle: a unidade dos links.
    pub(super) unidade_id: Option<String>,
    /// `infra_sistema` da URL do Controle: sistema dos links assinados.
    pub(super) sistema_id: Option<String>,
    pub(super) indice: &'a IndiceLocal,
    pub(super) cookie: &'a CookieDaSessao,
    /// `documento DOC`: o número SEI procurado. Visível na árvore, as pastas
    /// fechadas não são abertas (a requisição a mais não é necessária).
    pub(super) documento_procurado: Option<&'a str>,
    pub(super) permitir_leitura_parcial: bool,
}

impl Contexto<'_> {
    /// O mesmo contexto para o processo `nup` (o de `documento DOC`, que
    /// nasce com o número SEI, quando a árvore ou o índice dão o NUP).
    pub(super) fn com_nup<'c>(&'c self, nup: &'c str) -> Contexto<'c> {
        Contexto {
            instalacao: self.instalacao.clone(),
            nup,
            unidade_pedida: self.unidade_pedida,
            geracao: self.geracao.clone(),
            unidade_id: self.unidade_id.clone(),
            sistema_id: self.sistema_id.clone(),
            indice: self.indice,
            cookie: self.cookie,
            documento_procurado: self.documento_procurado,
            permitir_leitura_parcial: self.permitir_leitura_parcial,
        }
    }

    pub(super) fn chave<'c>(&'c self, acao: AcaoDoSei, objeto: &'c str) -> Option<ChaveDoLink<'c>> {
        Some(ChaveDoLink {
            geracao_sessao: &self.geracao,
            unidade: self.unidade_id.as_deref()?,
            acao,
            alvo: objeto,
        })
    }

    /// Guarda o link sem editar; a recusa do índice não para o comando e
    /// fica nos avisos (ADR 0003).
    pub(super) fn aprender_link(&self, acao: AcaoDoSei, objeto: &str, url: &str) {
        if let Some(chave) = self.chave(acao, objeto) {
            self.indice.guardar_link(&self.instalacao, chave, url);
        }
    }

    pub(super) fn esquecer_link_lido(&self, acao: AcaoDoSei, objeto: &str, url: &str) {
        if let Some(chave) = self.chave(acao, objeto) {
            self.indice.esquecer_link_lido(&self.instalacao, chave, url);
        }
    }

    /// Cada `DOCUMENTO` da árvore conferida com número SEI: o índice aprende
    /// número ↔ (processo, documento), sem requisição (Refs #60, fatia 2).
    pub(super) fn aprender_documentos(&self, arvore: &ArvoreLida, html: &str) {
        if !arvore.documentos_incluidos {
            return;
        }
        let documentos: Vec<(&str, &str)> = arvore
            .documentos
            .iter()
            .filter_map(|d| Some((d.numero_sei.as_deref()?, d.id.as_str())))
            .collect();
        self.indice
            .registrar_documentos(&self.instalacao, &arvore.processo.id, &documentos);
        let (Some(sistema), Some(unidade)) = (&self.sistema_id, &self.unidade_id) else {
            return;
        };
        for documento in &arvore.documentos {
            if documento.numero_sei.is_none() {
                continue;
            }
            let Ok(barra) = crate::arvore_processo::ler_barra_do_documento(
                &self.instalacao,
                html,
                &documento.id,
                &arvore.processo.id,
            ) else {
                continue;
            };
            let Some(endereco) = barra.versoes else {
                continue;
            };
            let url = endereco.as_str();
            if oferta_de_versoes_valida(url, &arvore.processo.id, &documento.id, sistema, unidade) {
                let alvo = format!("versoes:{}:{}", arvore.processo.id, documento.id);
                self.aprender_link(AcaoDoSei::DocumentoVersaoListar, &alvo, url);
            }
        }
    }

    /// O `action` da pesquisa rápida publicado nesta tela, se houver.
    pub(super) fn aprender_pesquisa_rapida(
        &self,
        url: &str,
        html: &crate::tela_html::HtmlServido,
        mime: &str,
        unidade: &str,
    ) {
        let Some(codificacao) = codificacao_da_tela(mime) else {
            return;
        };
        let tela = TelaServida {
            url,
            html,
            codificacao,
        };
        if let Ok(submissao) = derivar_submissao(
            &PESQUISA_RAPIDA,
            &self.instalacao,
            &tela,
            Some(unidade),
            &[(CAMPO, "")],
        ) {
            self.aprender_link(PESQUISA_RAPIDA.acao, "", submissao.url());
        }
    }
}

fn oferta_de_versoes_valida(
    url: &str,
    processo: &str,
    documento: &str,
    sistema: &str,
    unidade: &str,
) -> bool {
    let Ok(consulta) = crate::consulta_do_controlador::ConsultaDoControlador::da_url(
        url.split_once('?').map(|(_, consulta)| consulta),
    ) else {
        return false;
    };
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(crate::acao_do_sei::AcaoDoSei::DocumentoVersaoListar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(processo)
        && consulta.unico("id_documento") == Ok(documento)
        && consulta.unico("infra_sistema") == Ok(sistema)
        && consulta.unico("infra_unidade_atual") == Ok(unidade)
        && consulta
            .unico("infra_hash")
            .is_ok_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}
