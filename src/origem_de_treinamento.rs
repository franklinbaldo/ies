//! Onde cada `--confirmar` pode gravar. Decisões do proprietário
//! (10/11/2026): a escrita aprovada em ensaio ao vivo fica liberada para
//! produção, para uso dos usuários; as demais gravam só nas instalações
//! públicas de treinamento. Conferido antes da primeira requisição.
//!
//! Registre o resultado do ensaio por operação e instalação. Uma origem
//! indisponível fica como `NOT_RUN`.

/// Instalações de `docs/interfaces/credenciais-de-treinamento.md` e a
/// bancada reservada `sei.test` do anti-IES. Comparação exata da URL base:
/// hosts parecidos, outro caminho ou `http` não passam.
const ORIGENS: [&str; 8] = [
    "https://sei.treinamento.unb.br/sei",
    "https://sei.orgao1.tramita.processoeletronico.gov.br/sei",
    "https://sei.orgao2.tramita.processoeletronico.gov.br/sei",
    "https://sei.orgao3.tramita.processoeletronico.gov.br/sei",
    "https://sei.orgao4.tramita.processoeletronico.gov.br/sei",
    "https://teste.sei.tic.ufrj.br/sei",
    "https://seitreinamento.go.gov.br/sei",
    "https://sei.test/sei",
];

/// A origem da sessão não é instalação de treinamento: a escrita é
/// recusada antes de qualquer requisição.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum CausaDaOrigem {
    OrigemForaDoTreinamento,
}

/// As escritas da CLI, cada uma com o seu estado de aprovação.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Escrita {
    BlocoCriar,
    BlocoIncluirDocumento,
    DocumentoIncluirExterno,
    DocumentoIncluirExternoLote,
    DocumentoSalvar,
    ProcessoPrazo,
    ProcessoRelacionar,
    ProcessoAndamento,
    ProcessoAtribuir,
    ProcessoMarcar,
    ProcessoAnexar,
    ProcessoAnotar,
    ProcessoComentar,
    ProcessoAcompanharAlterar,
    ProcessoAcompanharDeixar,
    ProcessoCancelarReabertura,
    ProcessoEnviarRemovendoAnotacoes,
    ProcessoEnviarMultiplos,
    GrupoEnvioCriar,
    GrupoEnvioAlterar,
    GrupoEnvioExcluir,
    ProcessoEnviarGrupo,
    GrupoAcompanhamentoCriar,
    GrupoAcompanhamentoAlterar,
    GrupoAcompanhamentoExcluir,
    GrupoEmailCriar,
    GrupoEmailAlterar,
    GrupoEmailExcluir,
    TextoPadraoCriar,
    TextoPadraoAlterar,
    TextoPadraoExcluir,
    ProcessoPontoDeControle,
    ProcessoDuplicar,
    ProcessoExcluir,
    ProcessoEnviarEmail,
    ProcessoLiberarAcessoExterno,
    ProcessoCancelarAcessoExterno,
    DocumentoAlterar,
    DocumentoComentar,
    DocumentoExcluir,
    DocumentoIncluir,
    DocumentoMover,
    DocumentoEnviarEmail,
    DocumentoLiberarAssinaturaExterna,
    DocumentoCancelarAssinaturaExterna,
    DocumentoAgendarPublicacao,
    DocumentoCancelarPublicacao,
    GrupoBlocoCriar,
    GrupoBlocoAlterar,
    GrupoBlocoExcluir,
    GrupoContatoCriar,
    GrupoContatoAlterar,
    GrupoContatoExcluir,
    BlocoAnotar,
    BlocoRetirar,
    BlocoAlterarDestino,
    DocumentoCriarRelacionada,
    MarcadorCriar,
    MarcadorAlterar,
    MarcadorDesativar,
    MarcadorReativar,
    MarcadorExcluir,
    BlocoDisponibilizar,
    BlocoCancelarDisponibilizacao,
    BlocoConcluir,
    BlocoReabrir,
    BlocoExcluir,
    BlocoDevolver,
    GrupoFavoritoCriar,
    GrupoFavoritoAlterar,
    GrupoFavoritoExcluir,
    ProcessoFavoritar,
    DocumentoFavoritar,
    FavoritoAlterar,
    FavoritoExcluir,
    BlocoAssinar,
    DocumentoCriarTextoPadrao,
    DocumentoCriarModelo,
    ProcessoAlterar,
}

impl Escrita {
    /// Ensaio ao vivo aprovado nas instalações de treinamento:
    /// - prazo: `docs/validacao-live/2026-11-10-processo-prazo-7-instalacoes.md`;
    /// - incluir externo, relacionar, andamento e enviar removendo anotações:
    ///   `docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md` (mais os
    ///   relatórios da `UnB` lá citados);
    /// - anotar, marcar, atribuir, anexar, documento salvar e bloco incluir
    ///   documento: `docs/validacao-live/2026-11-20-promocao-7-instalacoes.md`;
    /// - bloco criar, incluir externo em lote, enviar múltiplos, grupo-envio
    ///   criar, enviar `--grupo`, comentar e acompanhar `--deixar`:
    ///   `docs/validacao-live/2026-12-05-promocao-escritas-6-instalacoes.md`
    ///   (`unb` registrada como `NOT_RUN` por timeout de conexão externo ao IES);
    /// - grupo-acompanhamento, grupo-email, texto-padrao, ponto-de-controle,
    ///   duplicar/excluir/enviar-email/acessos-externos de processo,
    ///   alterar/comentar/incluir/mover/excluir/enviar-email/assinatura-externa/
    ///   publicação de documento, grupo-bloco, grupo-contato e bloco
    ///   anotar/retirar/alterar --para:
    ///   `docs/validacao-live/2026-12-12-promocao-capacidades.md`
    ///   (`unb` registrada como `NOT_RUN` por timeout de conexão externo ao IES);
    /// - agendar/cancelar publicação, liberar/cancelar assinatura externa e
    ///   revalidação SEI 5.0/RI1225 de grupo-contato e documento enviar-email:
    ///   `docs/validacao-live/2026-12-12-avanco-capacidades.md` (`unb` registrada
    ///   como `NOT_RUN` por timeout de conexão externo ao IES);
    /// - processo alterar (`--especificacao`, `--observacao`, assuntos,
    ///   interessados, nível/hipótese e tipo):
    ///   `docs/validacao-live/2026-12-12-promocao-capacidades-treinamento.md`
    ///   (`unb` registrada como `NOT_RUN` por timeout de conexão externo ao IES);
    /// - bloco assinar (`ies bloco assinar`) e extensões `--tipo`/`--processo`:
    ///   `docs/validacao-live/2026-12-13-avanco-capacidades-prod.md`
    ///   (validado em `pen1`..`pen4`, `ufrj`, `go`; `unb` `NOT_RUN`);
    /// - expansão de `documento criar-relacionada` (`--descricao`, `--observacao`,
    ///   `--nivel restrito --hipotese-legal`, `--copia-editavel`, `--modelo`):
    ///   `docs/validacao-live/2026-12-13-avanco-cadastro-catalogos-e-relacionada-prod.md`
    ///   (validado na UFRJ `FCC`, `unb` `NOT_RUN`);
    /// - `bloco criar`/`alterar`/`listar` (`--grupo`, `--para`, filtros),
    ///   `unidade listar-atribuicoes`, `documento alterar` (`--interessado`,
    ///   `--destinatario`, `--assunto`, `--remetente`, `--com-propriedades`) e
    ///   `documento enviar-email` sem `--processo`:
    ///   `docs/validacao-live/2026-12-13-avanco-blocos-atribuicoes-doc-alterar-prod.md`
    ///   (validado em `pen1`..`pen4`, `ufrj`, `go`; `unb` `NOT_RUN`);
    /// - `bloco criar --grupo/--para`, `bloco alterar --grupo` e prioridade de
    ///   processo (`processo criar/alterar --prioridade` e leitura):
    ///   `docs/validacao-live/2026-12-14-avanco-blocos-prioridade-prod.md`
    ///   (validado em `pen1`..`pen4`, `ufrj`, `go`; `unb` `NOT_RUN`).
    fn aprovada_em_treinamento(self) -> bool {
        matches!(
            self,
            Self::BlocoCriar
                | Self::BlocoIncluirDocumento
                | Self::BlocoAnotar
                | Self::BlocoRetirar
                | Self::BlocoAssinar
                | Self::BlocoAlterarDestino
                | Self::DocumentoIncluirExterno
                | Self::DocumentoIncluirExternoLote
                | Self::DocumentoSalvar
                | Self::DocumentoAlterar
                | Self::DocumentoComentar
                | Self::DocumentoExcluir
                | Self::DocumentoIncluir
                | Self::DocumentoMover
                | Self::DocumentoEnviarEmail
                | Self::DocumentoAgendarPublicacao
                | Self::DocumentoCancelarPublicacao
                | Self::DocumentoLiberarAssinaturaExterna
                | Self::DocumentoCancelarAssinaturaExterna
                | Self::ProcessoPrazo
                | Self::ProcessoRelacionar
                | Self::ProcessoAndamento
                | Self::ProcessoAtribuir
                | Self::ProcessoMarcar
                | Self::ProcessoAnexar
                | Self::ProcessoAnotar
                | Self::ProcessoComentar
                | Self::ProcessoAcompanharAlterar
                | Self::ProcessoAcompanharDeixar
                | Self::ProcessoCancelarReabertura
                | Self::ProcessoEnviarRemovendoAnotacoes
                | Self::ProcessoEnviarMultiplos
                | Self::ProcessoPontoDeControle
                | Self::ProcessoDuplicar
                | Self::ProcessoExcluir
                | Self::ProcessoEnviarEmail
                | Self::ProcessoLiberarAcessoExterno
                | Self::ProcessoCancelarAcessoExterno
                | Self::GrupoEnvioCriar
                | Self::GrupoEnvioAlterar
                | Self::GrupoEnvioExcluir
                | Self::ProcessoEnviarGrupo
                | Self::GrupoAcompanhamentoCriar
                | Self::GrupoAcompanhamentoAlterar
                | Self::GrupoAcompanhamentoExcluir
                | Self::GrupoEmailCriar
                | Self::GrupoEmailAlterar
                | Self::GrupoEmailExcluir
                | Self::TextoPadraoCriar
                | Self::TextoPadraoAlterar
                | Self::TextoPadraoExcluir
                | Self::GrupoBlocoCriar
                | Self::GrupoBlocoAlterar
                | Self::GrupoBlocoExcluir
                | Self::GrupoContatoCriar
                | Self::GrupoContatoAlterar
                | Self::GrupoContatoExcluir
                | Self::MarcadorCriar
                | Self::MarcadorAlterar
                | Self::MarcadorDesativar
                | Self::MarcadorReativar
                | Self::MarcadorExcluir
                | Self::BlocoDisponibilizar
                | Self::BlocoCancelarDisponibilizacao
                | Self::BlocoConcluir
                | Self::BlocoReabrir
                | Self::BlocoExcluir
                | Self::BlocoDevolver
                | Self::DocumentoCriarTextoPadrao
                | Self::DocumentoCriarModelo
                | Self::DocumentoCriarRelacionada
                | Self::ProcessoAlterar
                | Self::GrupoFavoritoCriar
                | Self::GrupoFavoritoAlterar
                | Self::GrupoFavoritoExcluir
                | Self::ProcessoFavoritar
                | Self::DocumentoFavoritar
                | Self::FavoritoAlterar
                | Self::FavoritoExcluir
        )
    }
}

/// Escrita aprovada em treinamento grava em qualquer instalação; as demais,
/// só nas instalações públicas de treinamento.
pub(crate) fn exigir(escrita: Escrita, origem: &str) -> Result<(), CausaDaOrigem> {
    if escrita.aprovada_em_treinamento() {
        return Ok(());
    }
    exigir_origem(origem)
}

/// Origem da bancada ou instalação pública de treinamento, sem promoção.
pub(crate) fn exigir_origem(origem: &str) -> Result<(), CausaDaOrigem> {
    let aceita = crate::instalacao::Instalacao::interpretar(origem)
        .is_some_and(|instalacao| ORIGENS.contains(&instalacao.url_base().as_str()));
    if aceita {
        Ok(())
    } else {
        Err(CausaDaOrigem::OrigemForaDoTreinamento)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origem_restrita_recusa_producao_e_origens_imitadoras() {
        assert!(exigir_origem("https://sei.test/sei").is_ok());
        for origem in ORIGENS {
            assert!(exigir_origem(origem).is_ok(), "{origem}");
        }
        for origem in [
            "https://sei.unb.br/sei",
            "https://sei.treinamento.unb.br:443/sei",
            "https://sei.treinamento.unb.br.exemplo/sei",
            "https://sei.treinamento.unb.br/outro",
            "https://sei.treinamento.unb.br/sei/extra",
            "http://sei.treinamento.unb.br/sei",
            "https://sei.go.gov.br/sei",
            "https://sei.exemplo.gov.br/sei",
        ] {
            assert_eq!(
                exigir_origem(origem),
                Err(CausaDaOrigem::OrigemForaDoTreinamento),
                "{origem}"
            );
        }
    }

    #[test]
    fn escritas_promovidas_permitem_producao_apos_validacao_em_treinamento() {
        for producao in [
            "https://sei.unb.br/sei",
            "https://sei.go.gov.br/sei",
            "https://sei.exemplo.gov.br/sei",
        ] {
            for promovida in [
                Escrita::BlocoCriar,
                Escrita::BlocoIncluirDocumento,
                Escrita::BlocoAnotar,
                Escrita::BlocoRetirar,
                Escrita::BlocoAssinar,
                Escrita::BlocoAlterarDestino,
                Escrita::DocumentoIncluirExterno,
                Escrita::DocumentoIncluirExternoLote,
                Escrita::DocumentoSalvar,
                Escrita::DocumentoAlterar,
                Escrita::DocumentoComentar,
                Escrita::DocumentoExcluir,
                Escrita::DocumentoIncluir,
                Escrita::DocumentoMover,
                Escrita::DocumentoEnviarEmail,
                Escrita::DocumentoAgendarPublicacao,
                Escrita::DocumentoCancelarPublicacao,
                Escrita::DocumentoLiberarAssinaturaExterna,
                Escrita::DocumentoCancelarAssinaturaExterna,
                Escrita::ProcessoPrazo,
                Escrita::ProcessoRelacionar,
                Escrita::ProcessoAndamento,
                Escrita::ProcessoAtribuir,
                Escrita::ProcessoMarcar,
                Escrita::ProcessoAnexar,
                Escrita::ProcessoAnotar,
                Escrita::ProcessoComentar,
                Escrita::ProcessoAcompanharAlterar,
                Escrita::ProcessoAcompanharDeixar,
                Escrita::ProcessoCancelarReabertura,
                Escrita::ProcessoEnviarRemovendoAnotacoes,
                Escrita::ProcessoEnviarMultiplos,
                Escrita::ProcessoPontoDeControle,
                Escrita::ProcessoDuplicar,
                Escrita::ProcessoExcluir,
                Escrita::ProcessoEnviarEmail,
                Escrita::ProcessoLiberarAcessoExterno,
                Escrita::ProcessoCancelarAcessoExterno,
                Escrita::GrupoEnvioCriar,
                Escrita::GrupoEnvioAlterar,
                Escrita::GrupoEnvioExcluir,
                Escrita::ProcessoEnviarGrupo,
                Escrita::GrupoAcompanhamentoCriar,
                Escrita::GrupoAcompanhamentoAlterar,
                Escrita::GrupoAcompanhamentoExcluir,
                Escrita::GrupoEmailCriar,
                Escrita::GrupoEmailAlterar,
                Escrita::GrupoEmailExcluir,
                Escrita::TextoPadraoCriar,
                Escrita::TextoPadraoAlterar,
                Escrita::TextoPadraoExcluir,
                Escrita::GrupoBlocoCriar,
                Escrita::GrupoBlocoAlterar,
                Escrita::GrupoBlocoExcluir,
                Escrita::GrupoContatoCriar,
                Escrita::GrupoContatoAlterar,
                Escrita::GrupoContatoExcluir,
                Escrita::MarcadorCriar,
                Escrita::MarcadorAlterar,
                Escrita::MarcadorDesativar,
                Escrita::MarcadorReativar,
                Escrita::MarcadorExcluir,
                Escrita::DocumentoCriarRelacionada,
                Escrita::ProcessoAlterar,
            ] {
                assert!(promovida.aprovada_em_treinamento(), "{promovida:?}");
                assert!(
                    exigir(promovida, producao).is_ok(),
                    "{promovida:?} em {producao}"
                );
            }
        }
    }
}
