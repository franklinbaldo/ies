use super::IndiceLocal;
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::formulario_web::CodificacaoDaTela;
use rusqlite::{OptionalExtension as _, params};

pub(crate) struct ChaveDoAutocomplete<'a> {
    pub(crate) origem: &'a str,
    pub(crate) geracao: &'a str,
    pub(crate) unidade: &'a str,
    pub(crate) acao: AcaoAjaxDoSei,
}

pub(crate) struct OfertaDeAutocomplete {
    pub(crate) sigla: String,
    pub(crate) referer: String,
    pub(crate) url_relativa: String,
    pub(crate) codificacao: CodificacaoDaTela,
    pub(crate) multiplo: bool,
}

impl IndiceLocal {
    pub(crate) fn oferta_autocomplete(
        &self,
        chave: &ChaveDoAutocomplete<'_>,
    ) -> Option<OfertaDeAutocomplete> {
        self.consultar(None, |banco, _| {
            banco
                .query_row(
                    "SELECT sigla, referer, url_relativa, utf8, multiplo
                     FROM oferta_autocomplete WHERE origem = ?1 AND geracao_sessao = ?2
                     AND unidade = ?3 AND acao = ?4",
                    params![
                        chave.origem,
                        chave.geracao,
                        chave.unidade,
                        chave.acao.como_na_url()
                    ],
                    |linha| {
                        Ok(OfertaDeAutocomplete {
                            sigla: linha.get(0)?,
                            referer: linha.get(1)?,
                            url_relativa: linha.get(2)?,
                            codificacao: if linha.get(3)? {
                                CodificacaoDaTela::Utf8
                            } else {
                                CodificacaoDaTela::Iso88591
                            },
                            multiplo: linha.get(4)?,
                        })
                    },
                )
                .optional()
        })
    }

    pub(crate) fn guardar_autocomplete(
        &self,
        chave: &ChaveDoAutocomplete<'_>,
        oferta: &OfertaDeAutocomplete,
    ) {
        self.executar((), |banco, _| {
            banco.execute(
                "INSERT INTO oferta_autocomplete
                     (origem, geracao_sessao, unidade, acao, sigla, referer, url_relativa, utf8, multiplo)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT (origem, geracao_sessao, unidade, acao) DO UPDATE
                 SET sigla = excluded.sigla, referer = excluded.referer, url_relativa = excluded.url_relativa,
                     utf8 = excluded.utf8, multiplo = excluded.multiplo",
                params![
                    chave.origem, chave.geracao, chave.unidade, chave.acao.como_na_url(), oferta.sigla,
                    oferta.referer, oferta.url_relativa, oferta.codificacao == CodificacaoDaTela::Utf8,
                    oferta.multiplo,
                ],
            )?;
            Ok(())
        });
    }

    pub(crate) fn esquecer_autocomplete_lido(
        &self,
        chave: &ChaveDoAutocomplete<'_>,
        oferta: &OfertaDeAutocomplete,
    ) {
        self.executar((), |banco, _| {
            banco.execute(
                "DELETE FROM oferta_autocomplete
                 WHERE origem = ?1 AND geracao_sessao = ?2 AND unidade = ?3 AND acao = ?4
                   AND sigla = ?5 AND referer = ?6 AND url_relativa = ?7 AND utf8 = ?8 AND multiplo = ?9",
                params![
                    chave.origem, chave.geracao, chave.unidade, chave.acao.como_na_url(), oferta.sigla,
                    oferta.referer, oferta.url_relativa, oferta.codificacao == CodificacaoDaTela::Utf8,
                    oferta.multiplo,
                ],
            )?;
            Ok(())
        });
    }
}
