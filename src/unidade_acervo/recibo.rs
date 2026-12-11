//! Recibo tipado da exportação de acervo histórico verificado.
use crate::unidade_lista_cli::EstadoGravacaoArquivo;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EscopoAcervoVerificado {
    AcervoHistoricoVerificado,
}

#[derive(Serialize)]
struct ReciboExportacaoAcervo {
    arquivo: EstadoGravacaoArquivo,
    bytes: usize,
    escopo: EscopoAcervoVerificado,
}

pub(super) fn json_exportacao(bytes: usize) -> serde_json::Value {
    serde_json::to_value(ReciboExportacaoAcervo {
        arquivo: EstadoGravacaoArquivo::Gravado,
        bytes,
        escopo: EscopoAcervoVerificado::AcervoHistoricoVerificado,
    })
    .expect("recibo de exportação do acervo sempre serializa")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_acervo_preserva_json_legado() {
        assert_eq!(
            json_exportacao(42),
            serde_json::json!({
                "arquivo": "gravado",
                "bytes": 42,
                "escopo": "acervo_historico_verificado"
            })
        );
    }
}
