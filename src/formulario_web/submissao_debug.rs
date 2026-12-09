use super::SubmissaoDerivada;
use std::fmt;

/// Só nomes e destino sem consulta: `infra_hash`, `Referer` e valores
/// nunca aparecem em logs ou mensagens de teste.
impl fmt::Debug for SubmissaoDerivada {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SubmissaoDerivada")
            .field("metodo", &Self::METODO)
            .field(
                "destino",
                &format_args!("https://{}/{}", self.host, self.caminho),
            )
            .field("acao", &self.acao)
            .field("campos", &self.nomes)
            .field("valores", &"<redigido>")
            .field("referer", &"<redigido>")
            .field("efeito", &self.efeito)
            .finish_non_exhaustive()
    }
}
