//! Processos anexados da árvore (Refs #59; contracts/cli/processo-obter-arvore.md).
//! Forma observada na `UnB` 4.0.9 (03/11/2026): `PROCESSO_ANEXADO` com 16
//! argumentos, filho do processo, a3 `arvore_visualizar` com o id do pai e
//! o do anexado, a12 `null` (ou `"noVisitado"` quando a árvore do pai é
//! aberta a partir do anexado), a13 e a14 `null` e a15 igual a a5. Os documentos do
//! anexado não vêm nesta árvore; filho de anexado nunca foi observado e é
//! recusa.
use super::pastas::{NoDePasta, Pai};
use super::{ARGUMENTOS, DocumentoLido, ErroArvore, Literal, ProcessoNaArvore};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use std::collections::HashSet;

/// Um anexado lido, com o pai (a2) ainda não conferido.
pub(super) struct AnexadoLido {
    pub(super) indice: usize,
    pub(super) pai: Pai,
    pub(super) anexado: ProcessoNaArvore,
    id_procedimento: String,
}

pub(super) fn ler_anexado(
    indice: usize,
    a: &[Literal; ARGUMENTOS],
) -> Result<AnexadoLido, ErroArvore> {
    let fora = || ErroArvore::ProcessoAnexadoForaDaFormaObservada;
    let id = super::id(&a[1])?;
    let pai = super::pastas::pai_do_documento(super::texto(&a[2])?)?;
    let id_procedimento = processo_do_endereco(super::texto(&a[3])?, &id).ok_or_else(fora)?;
    if matches!(&pai, Pai::Processo(pai) if pai != id_procedimento) {
        return Err(fora());
    }
    // a12 é estado visual: `"noVisitado"` quando a árvore foi aberta a
    // partir do próprio anexado (`id_procedimento_anexado` no `ifrArvore`).
    let a12_observado = a[12] == Literal::Nulo || a[12] == Literal::Texto("noVisitado".to_owned());
    if !a12_observado || a[13..15].iter().any(|l| *l != Literal::Nulo) {
        return Err(fora());
    }
    let nup = super::texto(&a[5])?;
    if nup.is_empty() || super::texto(&a[15])? != nup {
        return Err(ErroArvore::NupDoNoDoProcessoAnexadoInconsistente);
    }
    Ok(AnexadoLido {
        indice,
        pai,
        id_procedimento: id_procedimento.to_owned(),
        anexado: ProcessoNaArvore {
            id,
            nup: nup.to_owned(),
            tipo: super::texto(&a[6])?.to_owned(),
        },
    })
}

/// Lê o processo a partir do endereço relativo da árvore do anexado.
fn processo_do_endereco<'a>(url: &'a str, id: &str) -> Option<&'a str> {
    let consulta = ConsultaDoControlador::ler(url.strip_prefix("controlador.php?")?).ok()?;
    let processo = consulta.unico("id_procedimento").ok()?;
    (consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.unico("id_procedimento_anexado") == Ok(id)
        && super::decimal(processo))
    .then_some(processo)
}

/// Confere os anexados contra o processo e os outros nós.
pub(super) fn conferir_anexados(
    processo: &ProcessoNaArvore,
    lidos: &[AnexadoLido],
    documentos: &[DocumentoLido],
    nos_de_pasta: &[NoDePasta],
) -> Result<(), ErroArvore> {
    let mut ids: HashSet<&str> = HashSet::new();
    let mut nups: HashSet<&str> = HashSet::new();
    for lido in lidos {
        let a = &lido.anexado;
        if a.id == processo.id || a.nup == processo.nup {
            return Err(ErroArvore::ProcessoAnexadoIgualAoProcesso);
        }
        if !ids.insert(&a.id) || !nups.insert(&a.nup) {
            return Err(ErroArvore::ProcessoAnexadoRepetidoNaArvore);
        }
    }
    let filho_de_anexado = lidos
        .iter()
        .any(|l| matches!(&l.pai, Pai::Processo(pai) if ids.contains(pai.as_str())))
        || documentos
            .iter()
            .any(|d| matches!(&d.pai, Pai::Processo(pai) if ids.contains(pai.as_str())))
        || nos_de_pasta
            .iter()
            .any(|n| matches!(n, NoDePasta::Pasta { pai, .. } if ids.contains(pai.as_str())));
    if filho_de_anexado {
        return Err(ErroArvore::NoComPaiNoProcessoAnexado);
    }
    if lidos.iter().any(|l| {
        let pai_no_processo = match &l.pai {
            Pai::Processo(pai) => pai == &processo.id,
            Pai::Pasta(k) => nos_de_pasta.iter().any(|no| {
                matches!(no, NoDePasta::Pasta { k: numero, pai, .. }
                    if numero == k && pai == &processo.id)
            }),
        };
        !pai_no_processo || l.id_procedimento != processo.id
    }) {
        return Err(ErroArvore::ProcessoAnexadoComPaiDiferenteDoProcesso);
    }
    Ok(())
}
