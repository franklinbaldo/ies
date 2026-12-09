//! Oferta de página derivada de uma resposta já exibida. O índice guarda
//! apenas o POST derivado, a faixa e o vínculo da sessão; não guarda HTML
//! das linhas.
use super::selecoes::SelecaoGuardada;
use crate::formulario_web::SubmissaoGuardada;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct OfertaDePaginacao {
    pub(crate) pagina_emitida: u32,
    pub(crate) pagina_seguinte: u32,
    pub(crate) inicio: u64,
    pub(crate) faixa: super::resposta::FaixaDaPesquisa,
    pub(crate) total: u64,
    pub(crate) unidade: String,
    pub(crate) submissao: SubmissaoGuardada,
    pub(crate) selecoes: Vec<SelecaoGuardada>,
    pub(crate) orgaos_resolvidos: Option<Vec<String>>,
    #[serde(default)]
    pub(crate) contato_resolvido: Option<(String, String)>,
}

impl std::fmt::Debug for OfertaDePaginacao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OfertaDePaginacao")
            .field("pagina_emitida", &self.pagina_emitida)
            .field("pagina_seguinte", &self.pagina_seguinte)
            .field("unidade", &"[redigida]")
            .finish_non_exhaustive()
    }
}

impl OfertaDePaginacao {
    pub(crate) fn cursor_coerente(&self) -> bool {
        self.pagina_emitida.checked_add(1) == Some(self.pagina_seguinte)
            && self.pagina_seguinte >= 2
            && self.faixa.inicio == self.inicio.saturating_add(1)
            && self.faixa.fim >= self.faixa.inicio
            && self.faixa.fim <= self.total
            && !self.unidade.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::OfertaDePaginacao;

    fn oferta() -> OfertaDePaginacao {
        serde_json::from_value(serde_json::json!({
            "pagina_emitida": 2,
            "pagina_seguinte": 3,
            "inicio": 20,
            "faixa": {"inicio": 21, "fim": 30},
            "total": 33,
            "unidade": "UNIDADE TESTE",
            "submissao": {"url": "", "referer": "", "corpo": []},
            "selecoes": [],
            "orgaos_resolvidos": null
        }))
        .unwrap()
    }

    #[test]
    fn oferta_exige_cursor_contiguo_e_faixa_coerente() {
        let original = oferta();
        assert!(original.cursor_coerente());

        let mut faixa_errada = oferta();
        faixa_errada.faixa.inicio = 22;
        assert!(!faixa_errada.cursor_coerente());

        let mut cursor_errado = oferta();
        cursor_errado.pagina_seguinte = 4;
        assert!(!cursor_errado.cursor_coerente());
    }
}
