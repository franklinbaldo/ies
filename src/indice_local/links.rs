//! Tabela `link_assinado`: URLs assinadas **literais**, válidas só na
//! geração de sessão em que foram vistas. A unidade faz parte da chave: o
//! hash cobre `infra_unidade_atual`, e trocar de unidade invalida os links
//! do menu (medido pelo Todos). O índice nunca monta nem edita uma URL
//! assinada: guarda a que a tela publicou e a devolve igual.
use super::IndiceLocal;
use super::validacao::{RegistroRecusado, UrlAssinada, conferir_chave, conferir_url};
use crate::acao_do_sei::AcaoDoSei;
use crate::instalacao::Instalacao;
use rusqlite::OptionalExtension;

/// Chave de um link assinado. `geracao_sessao` é opaca (o SHA-256 do cookie);
/// `unidade` é o id de `infra_unidade_atual`; `alvo` identifica o alvo
/// (por exemplo o `id_procedimento`), vazio quando a tela não tem alvo.
/// Sem `Debug`: a geração deriva do cookie.
#[derive(Clone, Copy)]
pub(crate) struct ChaveDoLink<'a> {
    pub(crate) geracao_sessao: &'a str,
    pub(crate) unidade: &'a str,
    pub(crate) acao: AcaoDoSei,
    pub(crate) alvo: &'a str,
}

/// Unidade da chave dos links: o `infra_unidade_atual` único e decimal da
/// URL privada do Controle. `None` se ausente, repetido ou não decimal.
pub(crate) fn unidade_dos_links(
    url_do_controle: &str,
) -> Result<String, crate::consulta_do_controlador::ErroIdDaUrl> {
    crate::consulta_do_controlador::id_decimal(url_do_controle, "infra_unidade_atual")
        .map(str::to_owned)
}

impl IndiceLocal {
    /// A URL assinada já vista nesta geração de sessão e unidade, literal.
    /// A linha que não passa mais na conferência da gravação não volta.
    pub(crate) fn link(
        &self,
        instalacao: &Instalacao,
        chave: ChaveDoLink<'_>,
    ) -> Option<UrlAssinada> {
        // Cache local é melhor esforço: registro fora da forma é ignorado.
        conferir_chave(chave).ok()?;
        let origem = instalacao.url_base();
        let url: Option<String> = self.consultar(None, |banco, _| {
            banco
                .query_row(
                    "SELECT url FROM link_assinado WHERE origem = ?1 AND geracao_sessao = ?2 \
                     AND unidade = ?3 AND acao = ?4 AND objeto = ?5",
                    [
                        origem.as_str(),
                        chave.geracao_sessao,
                        chave.unidade,
                        chave.acao.como_na_url(),
                        chave.alvo,
                    ],
                    |l| l.get(0),
                )
                .optional()
        });
        let url = url?;
        // Cache local é melhor esforço: registro fora da forma é ignorado.
        conferir_url(instalacao, chave, &url).ok()?;
        Some(UrlAssinada::guardada(url))
    }

    /// Guarda a URL absoluta que a tela publicou, sem editá-la. A mesma
    /// chave observada de novo substitui a anterior.
    pub(crate) fn registrar_link(
        &self,
        instalacao: &Instalacao,
        chave: ChaveDoLink<'_>,
        url: &str,
    ) -> Result<(), RegistroRecusado> {
        conferir_chave(chave)?;
        conferir_url(instalacao, chave, url)?;
        let origem = instalacao.url_base();
        self.executar((), |banco, agora| {
            banco.execute(
                "INSERT INTO link_assinado \
                 (origem, geracao_sessao, unidade, acao, objeto, url, observado_em) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
                 ON CONFLICT (origem, geracao_sessao, unidade, acao, objeto) \
                 DO UPDATE SET url = excluded.url, observado_em = excluded.observado_em",
                rusqlite::params![
                    origem,
                    chave.geracao_sessao,
                    chave.unidade,
                    chave.acao.como_na_url(),
                    chave.alvo,
                    url,
                    agora
                ],
            )?;
            Ok(())
        });
        Ok(())
    }

    /// [`Self::registrar_link`] para quem não decide pela recusa: ela fica nos
    /// avisos. `true` se a entrada passou na conferência.
    pub(crate) fn guardar_link(
        &self,
        instalacao: &Instalacao,
        chave: ChaveDoLink<'_>,
        url: &str,
    ) -> bool {
        self.anotar_recusa(self.registrar_link(instalacao, chave, url))
    }

    /// Remove a oferta consultada se outro comando ainda não tiver trocado a URL.
    pub(crate) fn esquecer_link_lido(
        &self,
        instalacao: &Instalacao,
        chave: ChaveDoLink<'_>,
        url: &str,
    ) {
        let origem = instalacao.url_base();
        self.executar((), |banco, _| {
            banco.execute(
                "DELETE FROM link_assinado WHERE origem = ?1 AND geracao_sessao = ?2 \
                 AND unidade = ?3 AND acao = ?4 AND objeto = ?5
                 AND url = ?6",
                rusqlite::params![
                    origem.as_str(),
                    chave.geracao_sessao,
                    chave.unidade,
                    chave.acao.como_na_url(),
                    chave.alvo,
                    url,
                ],
            )?;
            Ok(())
        });
    }

    /// Apaga os links da instalação de toda geração diferente da atual
    /// (depois de um `ies login`).
    #[cfg(test)]
    pub(crate) fn descartar_outras_geracoes(&self, instalacao: &Instalacao, geracao_atual: &str) {
        let origem = instalacao.url_base();
        self.executar((), |banco, _| {
            banco.execute(
                "DELETE FROM link_assinado WHERE origem = ?1 AND geracao_sessao <> ?2",
                [&origem, geracao_atual],
            )?;
            Ok(())
        });
    }

    /// Descarta os links e autocompletes da instalação e as ofertas de
    /// paginação da sessão que trocou de unidade. Os IDs e os critérios de
    /// busca continuam disponíveis. A contagem inclui links e autocompletes.
    pub(crate) fn invalidar_ofertas_da_troca(
        &self,
        instalacao: &Instalacao,
        geracao: &str,
    ) -> Option<usize> {
        let origem = instalacao.url_base();
        self.executar(None, |banco, agora| {
            let links = banco.execute("DELETE FROM link_assinado WHERE origem = ?1", [&origem])?;
            let autocompletes = banco.execute(
                "DELETE FROM oferta_autocomplete WHERE origem = ?1",
                [&origem],
            )?;
            banco.execute(
                "UPDATE pesquisa_continuacao SET consulta = json_set(consulta, '$.oferta', NULL)
                 WHERE expira_em > ?3 AND CASE WHEN json_valid(consulta) THEN
                     json_extract(consulta, '$.origem') = ?1
                     AND json_extract(consulta, '$.geracao') = ?2
                     AND json_type(consulta, '$.oferta') = 'object'
                 ELSE 0 END",
                rusqlite::params![origem, geracao, agora],
            )?;
            Ok(Some(links + autocompletes))
        })
    }
}
