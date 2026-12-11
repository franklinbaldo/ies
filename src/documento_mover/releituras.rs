use super::{Movimentacao, comprovar as comprovar_arvores, oferta_do_destino};
use crate::arvore_processo::ArvoreLida;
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
) -> Result<()> {
    match (origem, destino) {
        (Ok(origem), Ok(destino)) => comprovar_arvores(&origem, &destino, feito),
        (Err(origem), Err(destino)) => Err(anyhow::anyhow!(
            "MovimentacaoIncerta: releituras falharam; origem: {origem:#}; destino: {destino:#}"
        )),
        (Err(origem), Ok(destino)) => Err(anyhow::anyhow!(
            "MovimentacaoIncerta: releitura da origem falhou ({origem:#}); {}",
            resumo_da_arvore(&destino, feito, false)
        )),
        (Ok(origem), Err(destino)) => Err(anyhow::anyhow!(
            "MovimentacaoIncerta: releitura do destino falhou ({destino:#}); {}",
            resumo_da_arvore(&origem, feito, true)
        )),
    }
}
