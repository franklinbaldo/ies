//! Confirmação focal: identidade e estado lidos, sem comparar blocos alheios.
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, ListaComLinks};
use crate::bloco_estado::EstadoDoBloco;
use crate::instalacao::Instalacao;

pub(super) fn conferir(
    antes: &BlocoLido,
    esperada: &str,
    atual: &str,
    lista: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
) -> anyhow::Result<()> {
    anyhow::ensure!(esperada == atual, FalhaLeitura::UnidadeInesperada);
    let depois = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == antes.numero)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        depois.tipo == antes.tipo
            && depois.estado == EstadoDoBloco::Concluido
            && depois.descricao == antes.descricao,
        FalhaLeitura::NaoConfirmado
    );
    let href = lista
        .href_do_bloco(&antes.numero)
        .map_err(FalhaLeitura::from)?;
    bloco::resolver_link(
        instalacao,
        url,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(&antes.numero),
    )
    .map_err(FalhaLeitura::from)?;
    Ok(())
}
