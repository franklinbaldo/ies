//! Apresentação humana do resultado do envio.
use super::{ProcessoEnviado, lista_humana};
use crate::processo_enviar::{DesfechoDoEnvio, MetodoRemocao};

/// Saída humana do sucesso.
pub(crate) fn humano(feito: &ProcessoEnviado) -> String {
    humano_com_grupos(feito, &[])
}

pub(super) fn humano_com_grupos(feito: &ProcessoEnviado, grupos: &[String]) -> String {
    let refs = |v: &[String]| lista_humana(&v.iter().map(String::as_str).collect::<Vec<_>>());
    let mut linhas = vec![
        format!("Processo {} na unidade {}", feito.nup, feito.unidade),
        format!("Aberto em: {}", refs(&feito.aberto_em)),
        format!(
            "{}: {}",
            if feito.destinos.len() == 1 {
                "Destino"
            } else {
                "Destinos"
            },
            lista_humana(
                &feito
                    .destinos
                    .iter()
                    .map(|d| d.descricao.as_str())
                    .collect::<Vec<_>>()
            )
        ),
        format!(
            "Manter aberto na unidade atual: {}",
            if feito.manter_aberto { "sim" } else { "não" }
        ),
    ];
    if feito.notificar_email {
        linhas.push("Notificar unidades destinatárias por e-mail: sim".to_owned());
    }
    if let Some(retorno) = feito.retorno_programado {
        let texto = match retorno {
            crate::processo_enviar::PrazoRetorno::Ate(data) => format!("até {data}"),
            crate::processo_enviar::PrazoRetorno::Dias { dias, uteis: true } => {
                format!("{dias} dias úteis")
            }
            crate::processo_enviar::PrazoRetorno::Dias { dias, uteis: false } => {
                format!("{dias} dias")
            }
        };
        linhas.push(format!("Retorno programado: {texto}"));
    }
    if let Some(reabertura) = feito.reabertura_programada {
        let texto = match reabertura {
            crate::processo_prazo::PrazoProgramado::Ate(data) => format!("até {data}"),
            crate::processo_prazo::PrazoProgramado::Dias { dias, uteis: true } => {
                format!("{dias} dias úteis")
            }
            crate::processo_prazo::PrazoProgramado::Dias { dias, uteis: false } => {
                format!("{dias} dias")
            }
        };
        linhas.push(format!("Reabertura programada: {texto}"));
    }
    match grupos {
        [] => {}
        [id] => linhas.push(format!("Grupo de envio: {id}")),
        varios => linhas.push(format!("Grupos de envio: {}", refs(varios))),
    }
    if let Some(remocao) = &feito.remocao {
        linhas.push(match remocao.metodo {
            MetodoRemocao::CheckboxNoEnvio => "Remover anotações no envio: sim".to_owned(),
            MetodoRemocao::LimparAnotacao => {
                "Remover anotações: limpar formulário de anotação antes do envio".to_owned()
            }
        });
        let observada = if remocao.antes { "sim" } else { "não" };
        linhas.push(format!("Anotação na origem, antes do envio: {observada}"));
        if feito.anotacao_depois() == Some(false) {
            linhas.push("Anotação na origem, após o envio: removida (releitura)".to_owned());
        }
    }
    match &feito.desfecho {
        DesfechoDoEnvio::Previa => {
            linhas.push("Prévia. Nenhuma tramitação executada.".to_owned());
            linhas.push(format!(
                "Depois de enviar: {}",
                refs(&feito.depois_esperado())
            ));
            linhas.push("Para enviar, repita com --confirmar".to_owned());
        }
        DesfechoDoEnvio::Enviado {
            depois,
            reconciliado_por,
        } => {
            linhas.push(format!(
                "Envio confirmado. Aberto em, relido pela origem: {}",
                refs(depois)
            ));
            if let Some(falha) = reconciliado_por {
                linhas.push(format!(
                    "A resposta não foi a esperada ({falha:?}); a leitura confirmou."
                ));
            }
            linhas.push(
                "Pendente: conferir o processo em uma sessão da unidade de destino.".to_owned(),
            );
            if crate::saida::identificador_em_comando(&feito.nup) {
                for destino in &feito.destinos {
                    if crate::saida::identificador_em_comando(&destino.sigla) {
                        linhas.push(format!(
                            "Na unidade {}: ies --unidade {} processo {}",
                            destino.sigla, destino.sigla, feito.nup
                        ));
                    }
                }
            }
        }
    }
    linhas.push(format!("Requisições: {}", feito.requisicoes));
    linhas.join("\n")
}
