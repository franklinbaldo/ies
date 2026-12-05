//! Onde cada `--confirmar` pode gravar. Decisões do proprietário
//! (10/11/2026): a escrita aprovada em ensaio ao vivo fica liberada para
//! produção, para uso dos usuários; as demais gravam só nas instalações
//! públicas de treinamento. Conferido antes da primeira requisição.
//!
//! **Aprovação exige ensaio em todas as instalações de treinamento**
//! ([`ORIGENS`]); uma instalação que bloqueie por motivo alheio ao IES
//! (WAF, Cloudflare, conta recusada) fica `NOT_RUN` no relatório e não
//! impede a aprovação.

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
    ProcessoAcompanharDeixar,
    ProcessoEnviarRemovendoAnotacoes,
    ProcessoEnviarMultiplos,
}

impl Escrita {
    /// Ensaio ao vivo aprovado nas instalações de treinamento:
    /// - prazo: `docs/validacao-live/2026-11-10-processo-prazo-7-instalacoes.md`;
    /// - incluir externo, relacionar, andamento e enviar removendo anotações:
    ///   `docs/validacao-live/2026-11-10-cobertura-7-instalacoes.md` (mais os
    ///   relatórios da `UnB` lá citados);
    /// - anotar, marcar, atribuir, anexar, documento salvar e bloco incluir
    ///   documento: `docs/validacao-live/2026-11-20-promocao-7-instalacoes.md`;
    /// - bloco criar, comentar, deixar de acompanhar, incluir externo em lote e
    ///   enviar para múltiplos destinos:
    ///   `docs/validacao-live/2026-12-05-promocao-escritas-treinamento.md` (`pen1`..`pen4`,
    ///   `ufrj` e `go` PASS; `unb` `NOT_RUN` por timeout TCP).
    fn aprovada_em_treinamento(self) -> bool {
        matches!(
            self,
            Self::DocumentoIncluirExterno
                | Self::DocumentoIncluirExternoLote
                | Self::ProcessoPrazo
                | Self::ProcessoRelacionar
                | Self::ProcessoAndamento
                | Self::ProcessoEnviarRemovendoAnotacoes
                | Self::ProcessoEnviarMultiplos
                | Self::ProcessoAnotar
                | Self::ProcessoMarcar
                | Self::ProcessoAtribuir
                | Self::ProcessoAnexar
                | Self::ProcessoComentar
                | Self::ProcessoAcompanharDeixar
                | Self::DocumentoSalvar
                | Self::BlocoCriar
                | Self::BlocoIncluirDocumento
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
    fn exigir_origem_aceita_treinamento_e_recusa_producao_e_imitadoras() {
        for origem in ORIGENS {
            assert!(exigir_origem(origem).is_ok(), "{origem}");
        }
        assert!(exigir_origem("https://sei.test/sei").is_ok());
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
    fn escritas_promovidas_aceitam_treinamento_e_producao() {
        let escritas = [
            Escrita::DocumentoIncluirExterno,
            Escrita::DocumentoIncluirExternoLote,
            Escrita::ProcessoPrazo,
            Escrita::ProcessoRelacionar,
            Escrita::ProcessoAndamento,
            Escrita::ProcessoEnviarRemovendoAnotacoes,
            Escrita::ProcessoEnviarMultiplos,
            Escrita::ProcessoAnotar,
            Escrita::ProcessoMarcar,
            Escrita::ProcessoAtribuir,
            Escrita::ProcessoAnexar,
            Escrita::ProcessoComentar,
            Escrita::ProcessoAcompanharDeixar,
            Escrita::DocumentoSalvar,
            Escrita::BlocoCriar,
            Escrita::BlocoIncluirDocumento,
        ];
        for escrita in escritas {
            assert!(escrita.aprovada_em_treinamento());
            for origem in ORIGENS {
                assert!(exigir(escrita, origem).is_ok(), "{origem}");
            }
            for destino in [
                "https://sei.test/sei",
                "https://sei.unb.br/sei",
                "https://sei.go.gov.br/sei",
                "https://sei.exemplo.gov.br/sei",
            ] {
                assert!(exigir(escrita, destino).is_ok(), "{destino}");
            }
        }
    }
}
