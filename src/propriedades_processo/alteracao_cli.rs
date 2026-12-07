//! Apresentação da prévia e despacho de um campo cadastral.
use super::*;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use serde_json::json;

fn imprimir_humano(nup: &str, rotulo: &str, campo: Campo<'_>, previa: &Previa) {
    let necessaria = previa.necessaria;
    let pedida = &previa.pedida;
    if matches!(campo, Campo::RetirarInteressado) {
        if previa.alterado {
            println!("Processo {nup}: interessado retirado e relido.");
        } else if necessaria {
            println!("Prévia: retirar interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} ausente. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::RetirarAssunto) {
        if previa.alterado {
            println!("Processo {nup}: assunto retirado e relido.");
        } else {
            println!("Prévia: retirar assunto {pedida:?}. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::IncluirInteressado(_)) {
        if previa.alterado {
            println!("Processo {nup}: interessado incluído e relido.");
        } else if necessaria {
            println!("Prévia: incluir interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} já presente. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::Tipo) {
        if previa.alterado {
            println!(
                "Processo {nup}: tipo alterado de {:?} para {pedida:?} e relido.",
                previa.anterior
            );
        } else if necessaria {
            println!(
                "Prévia de alteração do tipo no processo {nup}: {:?} → {pedida:?}. Nenhuma escrita.",
                previa.anterior
            );
        } else if previa.confirmado {
            println!("Processo {nup}: tipo {pedida:?} já igual, confirmado sem escrita.");
        } else {
            println!("Processo {nup}: tipo {pedida:?} já igual. Nenhuma escrita.");
        }
    } else if previa.alterado {
        println!("Processo {nup}: {rotulo} alterada e relida.");
    } else if previa.confirmado {
        println!("Processo {nup}: {rotulo} já igual, confirmada sem escrita.");
    } else if necessaria {
        println!(
            "Prévia de alteração no processo {}: {:?} → {:?}. Nenhuma escrita.",
            nup, previa.anterior, pedida
        );
    } else {
        println!("Processo {}: {rotulo} já igual. Nenhuma escrita.", nup);
    }
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Alterar {
                numero,
                especificacao,
                observacao,
                retirar_interessado,
                incluir_interessado,
                incluir_assunto,
                retirar_assunto,
                tipo,
                nivel,
                hipotese_legal,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let observacao_normalizada = observacao.as_deref().map(normalizar_quebras);
    let (campo, pedida, chave_anterior, chave_pedida, rotulo) = match (
        especificacao,
        observacao,
        retirar_interessado,
        incluir_interessado,
        incluir_assunto,
        retirar_assunto,
        nivel,
        tipo,
    ) {
        (Some(texto), Some(_), None, None, None, None, None, None) => (
            Campo::Textos(
                observacao_normalizada
                    .as_deref()
                    .expect("observação presente"),
            ),
            texto.clone(),
            "especificacao_anterior",
            "especificacao_pedida",
            "especificação e observação",
        ),
        (Some(texto), None, None, None, None, None, None, None) => (
            Campo::Especificacao,
            texto.clone(),
            "especificacao_anterior",
            "especificacao_pedida",
            "especificação",
        ),
        (None, Some(texto), None, None, None, None, None, None) => (
            Campo::Observacao,
            normalizar_quebras(texto),
            "observacao_anterior",
            "observacao_pedida",
            "observação",
        ),
        (None, None, Some(id), None, None, None, None, None) => (
            Campo::RetirarInteressado,
            id.clone(),
            "interessado_anterior",
            "interessado_id",
            "retirada de interessado",
        ),
        (None, None, None, Some(nome), None, None, None, None) => (
            Campo::IncluirInteressado(nome.as_str()),
            nome.clone(),
            "interessado_anterior",
            "interessado_id",
            "inclusão de interessado",
        ),
        (None, None, None, None, Some(codigo), None, None, None) => (
            Campo::IncluirAssunto(codigo),
            codigo.clone(),
            "assunto_anterior",
            "assunto_id",
            "inclusão de assunto",
        ),
        (None, None, None, None, None, Some(id), None, None) => (
            Campo::RetirarAssunto,
            id.clone(),
            "assunto_anterior",
            "assunto_id",
            "retirada de assunto",
        ),
        (None, None, None, None, None, None, Some(nivel), None) => {
            let pedida = match (*nivel, hipotese_legal.as_deref()) {
                (crate::dominio::NivelDeCriacao::Publico, None) => "publico".to_owned(),
                (crate::dominio::NivelDeCriacao::Restrito, Some(hipotese)) => {
                    format!("restrito#{hipotese}")
                }
                _ => {
                    return Some(Err(anyhow::anyhow!(
                        "Nível restrito exige --hipotese-legal; público não aceita hipótese"
                    )));
                }
            };
            (
                Campo::Nivel,
                pedida,
                "nivel_anterior",
                "nivel_pedido",
                "nível de acesso",
            )
        }
        (Some(texto), None, None, None, None, None, None, Some(nome)) => (
            Campo::TipoComEspecificacao(texto),
            nome.clone(),
            "tipo_anterior",
            "tipo_pedido",
            "tipo e especificação",
        ),
        (None, None, None, None, None, None, None, Some(nome)) => (
            Campo::Tipo,
            nome.clone(),
            "tipo_anterior",
            "tipo_pedido",
            "tipo de processo",
        ),
        _ => {
            return Some(Err(anyhow::anyhow!(
                "Exige um campo cadastral, os dois textos ou tipo e especificação"
            )));
        }
    };
    let nup = numero.as_str();
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let previa = prever(
                sessao,
                numero,
                (campo, &pedida),
                *confirmar,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            let necessaria = previa.necessaria;
            let pedida = &previa.pedida;
            if cli.json {
                let mut valor = json!({
                    "numero": numero.as_str(),
                    "id_procedimento": previa.id,
                    (chave_anterior): previa.anterior,
                    (chave_pedida): pedida,
                    "alteracao_necessaria": necessaria,
                    "alterado": previa.alterado,
                    "confirmado": previa.confirmado,
                    "reconciliado_por_leitura": previa.reconciliado_por_leitura,
                    "origem": "web",
                    "requisicoes": previa.requisicoes,
                });
                if let Campo::Textos(observacao) = campo {
                    valor["observacao_anterior"] = json!(previa.observacao_anterior);
                    valor["observacao_pedida"] = json!(observacao);
                }
                if let Campo::TipoComEspecificacao(texto) = campo {
                    valor["especificacao_anterior"] = json!(previa.especificacao_anterior);
                    valor["especificacao_pedida"] = json!(texto);
                }
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else if let Campo::Textos(observacao) = campo {
                if previa.alterado {
                    println!(
                        "Processo {nup}: alteração conjunta dos textos confirmada por releitura."
                    );
                } else if necessaria {
                    println!(
                        "Prévia do processo {nup}: especificação {:?} → {:?}; observação {:?} → {observacao:?}. Nenhuma escrita.",
                        previa.anterior,
                        previa.pedida,
                        previa.observacao_anterior.as_deref().unwrap_or_default()
                    );
                } else {
                    println!("Processo {nup}: ambos os textos já iguais. Nenhuma escrita.");
                }
            } else if let Campo::TipoComEspecificacao(texto) = campo {
                if previa.alterado {
                    println!("Processo {nup}: tipo e especificação confirmados por releitura.");
                } else if necessaria {
                    println!(
                        "Prévia do processo {nup}: tipo {:?} → {pedida:?}; especificação {:?} → {texto:?}. Nenhuma escrita.",
                        previa.anterior,
                        previa.especificacao_anterior.as_deref().unwrap_or_default()
                    );
                } else {
                    println!("Processo {nup}: tipo e especificação já iguais. Nenhuma escrita.");
                }
            } else {
                imprimir_humano(nup, rotulo, campo, &previa);
            }
            Ok(())
        },
    ))
}
