//! CLI de relacionamento: prévia, remoção confirmada e efeito incerto.
use crate::processo_concluir_cli::com_sessao;
use crate::processo_relacionar::{
    FalhaRelacionar, ListaRelacionados, Pedido, Previa, ResultadoRelacionar, listar,
    mesmo_protocolo, prever,
};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use serde_json::json;

pub(crate) fn tentar_relacionar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Relacionar {
                numero,
                com,
                remover,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let nup = numero.clone();
    let Some(outro) = com.clone() else {
        return Some(com_sessao(cli, |sessao, indice| {
            let lista = listar(
                sessao,
                &nup,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            publicar_lista(cli.json, &lista, indice);
            Ok(())
        }));
    };
    // A identidade é conhecida pela própria entrada da CLI: não abrir
    // sessão, índice ou rede para tentar relacionar o processo consigo mesmo.
    if mesmo_protocolo(nup.as_str(), outro.as_str()) {
        return Some(Err(FalhaRelacionar::RelacionamentoConsigoMesmo.into()));
    }
    Some(com_sessao(cli, |sessao, indice| {
        // Aprovada em treinamento (10/11/2026): grava também em produção.
        if *confirmar
            && let Err(causa) = crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::ProcessoRelacionar,
                sessao.origem,
            )
        {
            return Err(causa.into());
        }
        let pedido = Pedido {
            nup: &nup,
            com: &outro,
            unidade: cli.unidade.as_deref(),
            remover: *remover,
            confirmar: *confirmar,
        };
        let preview = prever(sessao, &pedido, indice, &mut EnvioHttps)?;
        publicar(cli.json, &preview, indice);
        Ok(())
    }))
}

fn publicar_lista(
    json_mode: bool,
    lista: &ListaRelacionados,
    indice: &crate::indice_local::IndiceLocal,
) {
    if json_mode {
        let itens: Vec<_> = lista
            .relacionados
            .iter()
            .map(|item| {
                json!({
                    "id_procedimento": item.id_procedimento,
                    "nup": item.nup,
                    "pode_remover": item.pode_remover,
                })
            })
            .collect();
        let mut valor = json!({
            "nup": lista.nup,
            "id_procedimento": lista.id_procedimento,
            "relacionados": itens,
            "total": lista.relacionados.len(),
            "origem": "web",
            "requisicoes": lista.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if lista.relacionados.is_empty() {
        println!(
            "Nenhum processo relacionado a {}. Requisições: {}",
            lista.nup, lista.requisicoes
        );
    } else {
        println!(
            "Processos relacionados a {} ({}). Requisições: {}",
            lista.nup,
            lista.relacionados.len(),
            lista.requisicoes
        );
        for item in &lista.relacionados {
            println!("- {} (id: {})", item.nup, item.id_procedimento);
        }
    }
}

fn publicar(json_mode: bool, previa: &Previa, indice: &crate::indice_local::IndiceLocal) {
    if json_mode {
        let mut valor = json!({
            "nup": previa.nup,
            "id_procedimento": previa.id_procedimento,
            "destino": previa.destino,
            "id_destino": previa.id_destino,
            "tipo_destino": previa.tipo_destino,
            "remover": previa.remover,
            "confirmado": previa.resultado == ResultadoRelacionar::Confirmado,
            "alterado": previa.resultado == ResultadoRelacionar::Confirmado,
            "sem_efeito": previa.sem_efeito(),
            "origem": "web",
            "requisicoes": previa.requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if previa.resultado == ResultadoRelacionar::Confirmado {
        println!(
            "Relacionamento {} e conferido: {} com {}. Requisições: {}",
            if previa.remover { "removido" } else { "criado" },
            previa.nup,
            previa.destino,
            previa.requisicoes
        );
    } else if previa.sem_efeito() {
        println!(
            "Nada a fazer: relação no estado pedido. Requisições: {}",
            previa.requisicoes
        );
    } else {
        let tipo = previa
            .tipo_destino
            .as_deref()
            .map(|nome| format!(" (tipo: {nome})"))
            .unwrap_or_default();
        println!(
            "Prévia: {} processo {} com {}{} (id: {}). Requisições: {}.\nPara aplicar, repita o comando com --confirmar.",
            if previa.remover {
                "desvincular"
            } else {
                "relacionar"
            },
            previa.nup,
            previa.destino,
            tipo,
            previa.id_destino.as_deref().unwrap_or("não observado"),
            previa.requisicoes,
        );
    }
}
