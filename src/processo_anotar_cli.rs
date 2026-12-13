//! BDD-ANOT-01/02/03/04: consulta, prévia, registro e retirada conferida.
use crate::processo_anotar::{self};
use crate::processo_concluir_cli::com_sessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use serde_json::json;

pub(crate) fn tentar_anotar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Anotar {
                numero,
                texto,
                remover,
                prioridade,
                sem_prioridade,
                alterar,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let nup = numero.clone();
    let texto = texto.as_deref();
    let prioridade_pedida = match (*prioridade, *sem_prioridade) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar
            && let Err(causa) = crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::ProcessoAnotar,
                sessao.origem,
            )
        {
            return Err(causa.into());
        }
        let intencao = if *remover {
            processo_anotar::Intencao::Retirada {
                confirmar: *confirmar,
            }
        } else if texto.is_some() || prioridade_pedida.is_some() {
            processo_anotar::Intencao::Registro {
                texto,
                prioridade: prioridade_pedida,
                alterar: *alterar,
                confirmar: *confirmar,
            }
        } else {
            processo_anotar::Intencao::Consulta
        };
        let preview = processo_anotar::executar(
            sessao,
            &nup,
            &intencao,
            cli.unidade.as_deref(),
            indice,
            &mut EnvioHttps,
        )?;
        if *remover {
            exibir_retirada(&preview, *confirmar, cli.json, indice);
        } else if matches!(intencao, processo_anotar::Intencao::Consulta) {
            exibir_consulta(&preview, cli.json, indice);
        } else {
            exibir_registro(&preview, *confirmar, cli.json, indice);
        }
        Ok(())
    }))
}

fn marcador_prioridade(prioridade: bool) -> &'static str {
    if prioridade { " [prioridade]" } else { "" }
}

/// A saída de registro é uma operação de apresentação, separada do despacho.
fn exibir_registro(
    preview: &processo_anotar::Previa,
    confirmar: bool,
    modo_json: bool,
    indice: &crate::indice_local::IndiceLocal,
) {
    if modo_json {
        let mut valor = json!({
            "nup": preview.nup,
            "id_procedimento": preview.id_procedimento,
            "unidade": preview.unidade,
            "texto": preview.texto,
            "prioridade": preview.prioridade,
            "anotacao_antes": preview.anotacao_antes,
            "prioridade_antes": preview.prioridade_antes,
            "confirmado": confirmar,
            "alterado": preview.alterado,
            "origem": "web",
            "requisicoes": preview.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if preview.alterado {
        println!(
            "Anotação registrada e conferida no processo {} ({}): {:?}{}. Requisições: {}.",
            preview.nup,
            preview.unidade,
            preview.texto,
            marcador_prioridade(preview.prioridade),
            preview.requisicoes
        );
    } else {
        println!(
            "Prévia: anotar no processo {} ({}): {:?}{}. Anotação atual: {:?}{}. Nenhuma escrita realizada. Requisições: {}.",
            preview.nup,
            preview.unidade,
            preview.texto,
            marcador_prioridade(preview.prioridade),
            preview.anotacao_antes,
            marcador_prioridade(preview.prioridade_antes),
            preview.requisicoes
        );
    }
}

/// A retirada distingue uma prévia da ausência confirmada por releitura.
fn exibir_retirada(
    preview: &processo_anotar::Previa,
    confirmar: bool,
    modo_json: bool,
    indice: &crate::indice_local::IndiceLocal,
) {
    if modo_json {
        let mut valor = json!({
            "nup": preview.nup,
            "id_procedimento": preview.id_procedimento,
            "unidade": preview.unidade,
            "texto": "",
            "prioridade": false,
            "anotacao_antes": preview.anotacao_antes,
            "prioridade_antes": preview.prioridade_antes,
            "remover": true,
            "confirmado": confirmar,
            "alterado": preview.alterado,
            "origem": "web",
            "requisicoes": preview.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if preview.alterado {
        println!(
            "Anotação retirada e ausência conferida no processo {} ({}). Requisições: {}.",
            preview.nup, preview.unidade, preview.requisicoes
        );
    } else if preview.anotacao_antes.is_empty() && !preview.prioridade_antes {
        println!(
            "Nenhuma anotação a retirar no processo {} ({}). Nenhuma escrita realizada. Requisições: {}.",
            preview.nup, preview.unidade, preview.requisicoes
        );
    } else {
        println!(
            "Prévia: retirar anotação {:?}{} do processo {} ({}). Nenhuma escrita realizada. Requisições: {}.",
            preview.anotacao_antes,
            marcador_prioridade(preview.prioridade_antes),
            preview.nup,
            preview.unidade,
            preview.requisicoes
        );
    }
}

/// A ausência só é publicada após o formulário do próprio processo confirmar
/// explicitamente uma textarea vazia. Formulário ausente falha antes daqui.
fn exibir_consulta(
    preview: &processo_anotar::Previa,
    modo_json: bool,
    indice: &crate::indice_local::IndiceLocal,
) {
    let anotacao = (!preview.anotacao_antes.is_empty()).then_some(preview.anotacao_antes.as_str());
    if modo_json {
        let mut valor = json!({
            "nup": preview.nup,
            "id_procedimento": preview.id_procedimento,
            "unidade": preview.unidade,
            "anotacao": anotacao,
            "prioridade": preview.prioridade_antes,
            "alterado": false,
            "origem": "web",
            "requisicoes": preview.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if let Some(texto) = anotacao {
        println!(
            "Anotação atual do processo {} ({}): {texto:?}{}. Nenhuma alteração realizada. Requisições: {}.",
            preview.nup,
            preview.unidade,
            marcador_prioridade(preview.prioridade_antes),
            preview.requisicoes
        );
    } else {
        println!(
            "Nenhuma anotação no processo {} ({}){}. Nenhuma alteração realizada. Requisições: {}.",
            preview.nup,
            preview.unidade,
            marcador_prioridade(preview.prioridade_antes),
            preview.requisicoes
        );
    }
}
