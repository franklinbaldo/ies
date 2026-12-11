use super::{Movimentacao, comprovar as comprovar_arvores, oferta_do_destino};
use crate::arvore_processo::ArvoreLida;
use crate::formulario_web::ErroSubmissaoFormulario;
use anyhow::Result;

fn resumo_da_arvore(arvore: &ArvoreLida, feito: &Movimentacao, origem: bool) -> String {
    if origem {
        let movido = oferta_do_destino(arvore, feito).is_some();
        format!(
            "árvore da origem lida ({}/{}): vínculo de saída observado={movido}",
            arvore.processo.id, arvore.processo.nup
        )
    } else {
        let documento = arvore.documentos.iter().any(|d| {
            d.id == feito.id_documento && d.numero_sei.as_deref() == Some(feito.numero.as_str())
        });
        format!(
            "árvore do destino lida ({}/{}): documento observado={documento}",
            arvore.processo.id, arvore.processo.nup
        )
    }
}

pub(super) fn comprovar(
    origem: Result<ArvoreLida>,
    destino: Result<ArvoreLida>,
    feito: &Movimentacao,
    falha_do_post: Option<&anyhow::Error>,
) -> Result<()> {
    let recusa = falha_do_post.filter(|erro| recusa_explicita(erro));
    match (origem, destino) {
        (Ok(origem), Ok(destino)) => {
            if let Some(recusa) = recusa {
                Err(anyhow::anyhow!(
                    "ValidacaoRecusadaPeloSei ({recusa:#}); {}; {}",
                    resumo_da_arvore(&origem, feito, true),
                    resumo_da_arvore(&destino, feito, false)
                ))
            } else {
                comprovar_arvores(&origem, &destino, feito)
            }
        }
        (Err(origem), Err(destino)) => Err(anyhow::anyhow!(
            "{}MovimentacaoIncerta: releituras falharam; origem: {origem:#}; destino: {destino:#}",
            prefixo_recusa(recusa)
        )),
        (Err(origem), Ok(destino)) => Err(anyhow::anyhow!(
            "{}MovimentacaoIncerta: releitura da origem falhou ({origem:#}); {}",
            prefixo_recusa(recusa),
            resumo_da_arvore(&destino, feito, false)
        )),
        (Ok(origem), Err(destino)) => Err(anyhow::anyhow!(
            "{}MovimentacaoIncerta: releitura do destino falhou ({destino:#}); {}",
            prefixo_recusa(recusa),
            resumo_da_arvore(&origem, feito, true)
        )),
    }
}

fn prefixo_recusa(recusa: Option<&anyhow::Error>) -> String {
    recusa.map_or_else(String::new, |erro| {
        format!("ValidacaoRecusadaPeloSei ({erro:#}); ")
    })
}

fn recusa_explicita(erro: &anyhow::Error) -> bool {
    erro.downcast_ref::<ErroSubmissaoFormulario>()
        .is_some_and(|erro| matches!(erro, ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_)))
}
