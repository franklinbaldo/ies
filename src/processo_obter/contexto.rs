use super::abertura::{ArvoreAberta, CAMPO, PESQUISA_RAPIDA};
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
    pub(super) fn aprender_documentos(&self, arvore: &ArvoreLida) {
        if !arvore.documentos_incluidos() {
            return;
        }
        let documentos: Vec<(&str, &str)> = arvore
            .documentos
            .iter()
            .filter_map(|d| Some((d.numero_sei.as_deref()?, d.id.as_str())))
            .collect();
        self.indice
            .registrar_documentos(&self.instalacao, &arvore.processo.id, &documentos);
    }

    pub(super) fn aprender_arvore(&self, aberta: &ArvoreAberta) {
        let arvore = &aberta.arvore;
        for anexado in &arvore.anexados {
            self.indice
                .registrar_processo(&self.instalacao, &anexado.nup, &anexado.id);
        }
        if let Some(pai) = &arvore.anexado_a {
            self.indice
                .registrar_processo(&self.instalacao, &pai.numero, &pai.id_procedimento);
            self.aprender_link(
                AcaoDoSei::ProcedimentoTrabalhar,
                &pai.id_procedimento,
                pai.trabalhar.as_str(),
            );
        }
        for destino in arvore
            .documentos_movidos
            .iter()
            .filter_map(|movido| movido.destino.as_ref())
        {
            self.indice.registrar_processo(
                &self.instalacao,
                &destino.numero,
                &destino.id_procedimento,
            );
            self.aprender_link(
                AcaoDoSei::ProcedimentoTrabalhar,
                &destino.id_procedimento,
                destino.trabalhar.as_str(),
            );
        }
        if let Ok(Some(endereco)) = &aberta.acompanhar
            && self.unidade_id.as_deref().is_some_and(|unidade| {
                crate::consulta_do_controlador::id_decimal(endereco.as_str(), "infra_unidade_atual")
                    .ok()
                    == Some(unidade)
            })
        {
            self.aprender_link(
                AcaoDoSei::AcompanhamentoGerenciar,
                &arvore.processo.id,
                endereco.as_str(),
            );
        }
        self.aprender_documentos(arvore);
        self.aprender_exportacao(&aberta.exportacao, &arvore.processo.id);
        if let Ok(Some(link)) = &aberta.relacionar {
            self.aprender_link_escopado(
                AcaoDoSei::ProcedimentoRelacionar,
                &arvore.processo.id,
                link.as_str(),
            );
        }
    }

    /// Exportação integral é uma oferta tipada por formato, processo e escopo
    /// corrente. A árvore já conferiu instalação, ação e alvo; aqui exigimos
    /// também sistema e unidade numéricos iguais aos do Controle da sessão.
    fn aprender_exportacao(&self, ofertas: &crate::arvore_processo::LinksExportacao, id: &str) {
        for (acao, oferta) in [
            (AcaoDoSei::ProcedimentoGerarPdf, &ofertas.pdf),
            (AcaoDoSei::ProcedimentoGerarZip, &ofertas.zip),
        ] {
            let Some(url) = oferta.as_ref().ok().and_then(Option::as_ref) else {
                continue;
            };
            if crate::consulta_do_controlador::id_decimal(url.as_str(), "id_procedimento").ok()
                != Some(id)
                || crate::consulta_do_controlador::id_decimal(url.as_str(), "infra_sistema").ok()
                    != self.sistema_id.as_deref()
                || crate::consulta_do_controlador::id_decimal(url.as_str(), "infra_unidade_atual")
                    .ok()
                    != self.unidade_id.as_deref()
            {
                continue;
            }
            self.aprender_link(acao, id, url.as_str());
        }
    }

    /// Guarda uma oferta cujo alvo já foi conferido pelo leitor da árvore.
    pub(super) fn aprender_link_escopado(&self, acao: AcaoDoSei, id: &str, url: &str) {
        use crate::consulta_do_controlador::id_decimal;
        if let (Some(sistema), Some(unidade)) = (&self.sistema_id, &self.unidade_id)
            && id_decimal(url, "infra_sistema") == Ok(sistema.as_str())
            && id_decimal(url, "infra_unidade_atual") == Ok(unidade.as_str())
        {
            self.aprender_link(acao, id, url);
        }
    }

    pub(super) fn aprender_ofertas_documentais(&self, html: &str, processo: &str, documento: &str) {
        if !self.indice.ligado() {
            return;
        }
        if let Ok(url) =
            crate::documento_publicacoes::link(&self.instalacao, html, documento, processo)
        {
            self.aprender_link_escopado(AcaoDoSei::PublicacaoListar, documento, &url);
        }
        if let Some((alvo, url)) = crate::documento_comentarios::oferta_da_arvore(
            &self.instalacao,
            html,
            documento,
            processo,
        ) {
            self.aprender_link_escopado(AcaoDoSei::ComentarioListar, &alvo, &url);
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
