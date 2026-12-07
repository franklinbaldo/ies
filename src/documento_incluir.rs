//! Inclusão em lote pela caixa do SEI.
#[cfg(test)]
mod acervo;
mod caixa;
mod formulario;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ArvoreLida;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::consulta_do_controlador;
use crate::processo::NumeroProcesso;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

pub(super) fn conferir_pedido(nups: &[NumeroProcesso]) -> Result<()> {
    let distintos: BTreeSet<_> = nups.iter().map(NumeroProcesso::as_str).collect();
    ensure!(
        nups.len() >= 2 && distintos.len() == nups.len(),
        "Informe ao menos dois processos distintos"
    );
    Ok(())
}

fn aceito(location: Option<&str>, post: &str) -> bool {
    location
        .and_then(|url| consulta_do_controlador(url, post))
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| {
            q.sem_chaves_repetidas()
                && q.acao() == Ok(AcaoDoSei::ProcedimentoControlar.como_na_url())
        })
}

#[derive(Debug, serde::Serialize)]
struct Incluido {
    processo: String,
    id_procedimento: String,
    documento: String,
    id_documento: String,
}

fn conferir_arvore(alvo: &caixa::Alvo, arvore: &ArvoreLida) -> Result<()> {
    ensure!(
        arvore.processo.id == alvo.id
            && arvore.processo.nup == alvo.nup.as_str()
            && arvore.documentos_incluidos
            && !arvore.pastas_nao_carregadas,
        "Árvore incompleta ou de outro processo"
    );
    Ok(())
}

fn ocorrido(
    alvo: &caixa::Alvo,
    antes: &ArvoreLida,
    apos: &ArvoreLida,
    tipo: &str,
) -> Result<Incluido> {
    conferir_arvore(alvo, antes)?;
    conferir_arvore(alvo, apos)?;
    ensure!(
        antes.documentos.iter().all(|d| apos.documentos.contains(d)),
        "A releitura mudou um documento que já existia"
    );
    let mut novos = apos
        .documentos
        .iter()
        .filter(|d| !antes.documentos.iter().any(|a| a.id == d.id));
    let novo = novos
        .next()
        .context("Documento novo ausente na releitura")?;
    ensure!(
        novos.next().is_none(),
        "A releitura contém mais de um documento novo"
    );
    let numero = novo
        .numero_sei
        .as_deref()
        .context("Documento novo sem número SEI")?;
    let sufixo = format!("({numero})");
    let rotulo = novo
        .rotulo
        .strip_suffix(&sufixo)
        .or_else(|| novo.rotulo.strip_suffix(numero))
        .unwrap_or(&novo.rotulo)
        .trim();
    ensure!(
        rotulo == tipo && !novo.natureza.cancelamento.cancelado(),
        "Documento novo diverge do tipo solicitado"
    );
    Ok(Incluido {
        processo: alvo.nup.as_str().to_owned(),
        id_procedimento: alvo.id.clone(),
        documento: novo
            .numero_sei
            .clone()
            .context("Documento novo sem número SEI")?,
        id_documento: novo.id.clone(),
    })
}
