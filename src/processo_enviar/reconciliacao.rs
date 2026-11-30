//! Reconciliação da leitura independente após o POST de envio.
use super::{ErroEnviar, ProcessoEnviado};
use crate::processo_concluir::{FalhaDoEnvio, VerificacaoPorLeitura};

/// Tabela de reconciliação do contrato.
pub(super) fn conciliar(
    feito: ProcessoEnviado,
    falha: Option<FalhaDoEnvio>,
    verificacao: VerificacaoPorLeitura,
    preservar_preexistentes: bool,
) -> Result<ProcessoEnviado, ErroEnviar> {
    let anotacao_depois = feito.anotacao_depois();
    let VerificacaoPorLeitura::Lida(depois) = verificacao else {
        return Err(ErroEnviar::NaoConfirmadoNoEnvio {
            aberto_em: feito.aberto_em,
            anotacao_depois,
            falha_do_envio: falha,
            verificacao: Box::new(verificacao),
        });
    };
    if !feito
        .destinos
        .iter()
        .all(|destino| depois.contains(&destino.sigla))
    {
        return Err(ErroEnviar::EnvioNaoAplicado {
            aberto_em: feito.aberto_em,
            depois,
            anotacao_depois,
            falha_do_envio: falha,
        });
    }
    if depois.contains(&feito.unidade) != feito.manter_aberto {
        return Err(ErroEnviar::SituacaoDaOrigemDiferenteDaPedidaAposEnvio {
            aberto_em: feito.aberto_em,
            depois,
            anotacao_depois,
            falha_do_envio: falha,
        });
    }
    // O grupo exige preservar as unidades antes abertas, exceto a origem
    // (já conferida acima). Unidades adicionais concorrentes são permitidas.
    if preservar_preexistentes
        && feito
            .aberto_em
            .iter()
            .any(|sigla| sigla != &feito.unidade && !depois.contains(sigla))
    {
        return Err(ErroEnviar::UnidadesPreexistentesAusentesAposEnvio {
            aberto_em: feito.aberto_em,
            depois,
            anotacao_depois,
            falha_do_envio: falha,
        });
    }
    Ok(feito.enviado(depois, falha))
}
