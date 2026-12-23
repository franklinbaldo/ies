//! Argumentos, prévia e despacho da alteração cadastral (`ies processo alterar`).
use super::*;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use clap::Args;
use serde_json::json;

#[derive(Debug, Args)]
#[command(group(clap::ArgGroup::new("campo_cadastral").required(true).multiple(true).args(["especificacao", "observacao", "retirar_interessado", "incluir_interessado", "incluir_assunto", "retirar_assunto", "nivel", "tipo", "prioridade", "sem_prioridade"])))]
pub(crate) struct AlterarArgs {
    #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
    pub(crate) numero: crate::processo::NumeroProcesso,
    #[arg(long)]
    pub(crate) especificacao: Option<String>,
    /// Observação do cadastro; texto vazio limpa o campo.
    #[arg(long)]
    pub(crate) observacao: Option<String>,
    /// Retira todas as ocorrências do ID exato servido no cadastro (repetível).
    #[arg(long, value_name = "ID", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(crate) retirar_interessado: Vec<String>,
    /// Inclui um interessado oferecido pelo autocomplete por nome exato (repetível).
    #[arg(long, value_name = "NOME", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(crate) incluir_interessado: Vec<String>,
    /// Inclui o assunto oferecido pelo código exato (repetível).
    #[arg(long, value_name = "CODIGO")]
    pub(crate) incluir_assunto: Vec<String>,
    /// Retira o ID lexical exato do assunto, preservando ao menos um (repetível).
    #[arg(long, value_name = "ID", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(crate) retirar_assunto: Vec<String>,
    /// Nome exato do tipo oferecido na tela (confirmação com --confirmar).
    #[arg(long, value_name = "TIPO", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(crate) tipo: Option<String>,
    /// Nível de acesso (público ou restrito; confirmação com --confirmar).
    #[arg(long, value_enum)]
    pub(crate) nivel: Option<crate::dominio::NivelDeCriacao>,
    /// Hipótese exata ID#NOME, obrigatória para nível restrito.
    #[arg(long, requires = "nivel", value_parser = crate::processo_criar_cli::hipotese_legal)]
    pub(crate) hipotese_legal: Option<String>,
    /// Prioridade legal oferecida em `selTipoPrioridade` (ID ou nome exato).
    #[arg(long, value_name = "PRIORIDADE", conflicts_with = "sem_prioridade", value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(crate) prioridade: Option<String>,
    /// Remove a prioridade legal atribuída ao processo.
    #[arg(long, conflicts_with = "prioridade")]
    pub(crate) sem_prioridade: bool,
    /// Confirma a alteração cadastral por POST único e releitura.
    #[arg(long)]
    pub(crate) confirmar: bool,
}

fn imprimir_humano(nup: &str, rotulo: &str, campo: Campo<'_>, previa: &Previa) {
    let necessaria = previa.desfecho.necessaria();
    let pedida = &previa.pedida;
    if matches!(campo, Campo::RetirarInteressado) {
        if previa.desfecho.alterado() {
            println!("Processo {nup}: interessado retirado e relido.");
        } else if necessaria {
            println!("Prévia: retirar interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} ausente. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::RetirarAssunto) {
        if previa.desfecho.alterado() {
            println!("Processo {nup}: assunto retirado e relido.");
        } else {
            println!("Prévia: retirar assunto {pedida:?}. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::IncluirInteressado(_)) {
        if previa.desfecho.alterado() {
            println!("Processo {nup}: interessado incluído e relido.");
        } else if necessaria {
            println!("Prévia: incluir interessado {pedida:?}. Nenhuma escrita.");
        } else {
            println!("Interessado {pedida:?} já presente. Nenhuma escrita.");
        }
    } else if matches!(campo, Campo::Tipo) {
        if previa.desfecho.alterado() {
            println!(
                "Processo {nup}: tipo alterado de {:?} para {pedida:?} e relido.",
                previa.anterior
            );
        } else if necessaria {
            println!(
                "Prévia de alteração do tipo no processo {nup}: {:?} → {pedida:?}. Nenhuma escrita.",
                previa.anterior
            );
        } else if previa.desfecho.confirmado() {
            println!("Processo {nup}: tipo {pedida:?} já igual, confirmado sem escrita.");
        } else {
            println!("Processo {nup}: tipo {pedida:?} já igual. Nenhuma escrita.");
        }
    } else if previa.desfecho.alterado() {
        println!("Processo {nup}: {rotulo} alterada e relida.");
    } else if previa.desfecho.confirmado() {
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

fn validar_nivel(
    nivel: Option<crate::dominio::NivelDeCriacao>,
    hipotese_legal: Option<&str>,
) -> anyhow::Result<Option<String>> {
    let Some(nivel) = nivel else {
        return Ok(None);
    };
    match (nivel, hipotese_legal) {
        (crate::dominio::NivelDeCriacao::Publico, None) => Ok(Some("publico".to_owned())),
        (crate::dominio::NivelDeCriacao::Restrito, Some(hipotese)) => {
            Ok(Some(format!("restrito#{hipotese}")))
        }
        _ => anyhow::bail!("Nível restrito exige --hipotese-legal; público não aceita hipótese"),
    }
}

fn executar_composto(
    cli: &Cli,
    args: &AlterarArgs,
    nivel_texto: Option<String>,
) -> anyhow::Result<()> {
    let observacao_normalizada = args.observacao.as_deref().map(normalizar_quebras);
    let prioridade = if args.sem_prioridade {
        Some(None)
    } else {
        args.prioridade.as_deref().map(Some)
    };
    let nup = args.numero.as_str();
    crate::processo_concluir_cli::com_sessao(cli, |sessao, indice| {
        let pedido = composta::PedidoComposto {
            especificacao: args.especificacao.as_deref(),
            observacao: observacao_normalizada.as_deref(),
            retirar_interessados: &args.retirar_interessado,
            incluir_interessados: &args.incluir_interessado,
            incluir_assuntos: &args.incluir_assunto,
            retirar_assuntos: &args.retirar_assunto,
            tipo: args.tipo.as_deref(),
            nivel_texto: nivel_texto.as_deref(),
            prioridade,
        };
        let resultado = composta::executar(
            sessao,
            &args.numero,
            &pedido,
            args.confirmar,
            cli.unidade.as_deref(),
            indice,
            &mut EnvioHttps,
        )?;
        if cli.json {
            let mut valor = json!({
                "numero": nup,
                "id_procedimento": resultado.id,
                "anterior": resultado.anterior,
                "pedido": resultado.pedido,
                "alteracao_necessaria": resultado.desfecho.necessaria(),
                "alterado": resultado.desfecho.alterado(),
                "confirmado": resultado.desfecho.confirmado(),
                "reconciliado_por_leitura": resultado.desfecho.reconciliado_por_leitura(),
                "origem": "web",
                "requisicoes": resultado.requisicoes,
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if resultado.desfecho.alterado() {
            println!("Processo {nup}: alteração cadastral composta confirmada por releitura.");
        } else if resultado.desfecho.confirmado() {
            println!("Processo {nup}: cadastro já igual ao pedido, confirmado sem escrita.");
        } else if resultado.desfecho.necessaria() {
            println!(
                "Prévia de alteração composta do processo {nup}: tipo {:?} → {:?}; especificação {:?} → {:?}. Nenhuma escrita.",
                resultado.anterior.tipo,
                resultado.pedido.tipo,
                resultado.anterior.especificacao,
                resultado.pedido.especificacao,
            );
        } else {
            println!("Processo {nup}: cadastro já igual ao pedido. Nenhuma escrita.");
        }
        Ok(())
    })
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::Alterar(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let nivel_texto = match validar_nivel(args.nivel, args.hipotese_legal.as_deref()) {
        Ok(nivel) => nivel,
        Err(erro) => return Some(Err(erro)),
    };
    let observacao_normalizada = args.observacao.as_deref().map(normalizar_quebras);
    let legado = if args.prioridade.is_some() || args.sem_prioridade {
        None
    } else {
        match (
            &args.especificacao,
            &args.observacao,
            args.retirar_interessado.as_slice(),
            args.incluir_interessado.as_slice(),
            args.incluir_assunto.as_slice(),
            args.retirar_assunto.as_slice(),
            &args.nivel,
            &args.tipo,
        ) {
            (Some(texto), Some(_), [], [], [], [], None, None) => Some((
                Campo::Textos(
                    observacao_normalizada
                        .as_deref()
                        .expect("observação presente"),
                ),
                texto.clone(),
                "especificacao_anterior",
                "especificacao_pedida",
                "especificação e observação",
            )),
            (Some(texto), None, [], [], [], [], None, None) => Some((
                Campo::Especificacao,
                texto.clone(),
                "especificacao_anterior",
                "especificacao_pedida",
                "especificação",
            )),
            (None, Some(texto), [], [], [], [], None, None) => Some((
                Campo::Observacao,
                normalizar_quebras(texto),
                "observacao_anterior",
                "observacao_pedida",
                "observação",
            )),
            (None, None, [id], [], [], [], None, None) => Some((
                Campo::RetirarInteressado,
                id.clone(),
                "interessado_anterior",
                "interessado_id",
                "retirada de interessado",
            )),
            (None, None, [], [nome], [], [], None, None) => Some((
                Campo::IncluirInteressado(nome.as_str()),
                nome.clone(),
                "interessado_anterior",
                "interessado_id",
                "inclusão de interessado",
            )),
            (None, None, [], [], [codigo], [], None, None) => Some((
                Campo::IncluirAssunto(codigo),
                codigo.clone(),
                "assunto_anterior",
                "assunto_id",
                "inclusão de assunto",
            )),
            (None, None, [], [], [], [id], None, None) => Some((
                Campo::RetirarAssunto,
                id.clone(),
                "assunto_anterior",
                "assunto_id",
                "retirada de assunto",
            )),
            (None, None, [], [], [], [], Some(_), None) => Some((
                Campo::Nivel,
                nivel_texto.clone().expect("nível validado"),
                "nivel_anterior",
                "nivel_pedido",
                "nível de acesso",
            )),
            (Some(texto), None, [], [], [], [], None, Some(nome)) => Some((
                Campo::TipoComEspecificacao(texto),
                nome.clone(),
                "tipo_anterior",
                "tipo_pedido",
                "tipo e especificação",
            )),
            (None, None, [], [], [], [], None, Some(nome)) => Some((
                Campo::Tipo,
                nome.clone(),
                "tipo_anterior",
                "tipo_pedido",
                "tipo de processo",
            )),
            _ => None,
        }
    };
    let Some((campo, pedida, chave_anterior, chave_pedida, rotulo)) = legado else {
        return Some(executar_composto(cli, args, nivel_texto));
    };
    let nup = args.numero.as_str();
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let previa = prever(
                sessao,
                &args.numero,
                (campo, &pedida),
                args.confirmar,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            let necessaria = previa.desfecho.necessaria();
            let pedida = &previa.pedida;
            if cli.json {
                let mut valor = json!({
                    "numero": args.numero.as_str(),
                    "id_procedimento": previa.id,
                    (chave_anterior): previa.anterior,
                    (chave_pedida): pedida,
                    "alteracao_necessaria": necessaria,
                    "alterado": previa.desfecho.alterado(),
                    "confirmado": previa.desfecho.confirmado(),
                    "reconciliado_por_leitura": previa.desfecho.reconciliado_por_leitura(),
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
                if previa.desfecho.alterado() {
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
                if previa.desfecho.alterado() {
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
