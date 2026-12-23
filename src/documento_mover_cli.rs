//! CLI de movimentação de documento com prévia por padrão.
use crate::documento_mover::{Pedido, mover};
use crate::processo_concluir_cli::com_sessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};

pub(crate) fn tentar_mover(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Mover {
                numero,
                para,
                motivo,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let feito = mover(
            sessao,
            &Pedido {
                numero,
                processo: processo.as_ref(),
                para,
                motivo,
                unidade: cli.unidade.as_deref(),
                confirmar: *confirmar,
            },
            indice,
            &mut EnvioHttps,
        )?;
        if cli.json {
            let mut valor = serde_json::to_value(&feito)?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{}: documento {} de {} para {}. Motivo: {}. Requisições: {}.",
                if feito.estado.confirmado() {
                    "Confirmado pelas duas árvores"
                } else {
                    "Prévia (sem POST de movimentação)"
                },
                feito.numero,
                feito.processo_origem,
                feito.processo_destino,
                feito.motivo,
                feito.requisicoes
            );
            if feito.estado.resposta_post_reconhecida() == Some(false) {
                println!("Resposta do POST não reconhecida; efeito confirmado pela releitura.");
            }
        }
        Ok(())
    }))
}
