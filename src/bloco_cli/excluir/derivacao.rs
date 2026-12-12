//! Derivação da exclusão singular na lista de blocos.
use super::super::oferta_lista::{self, OfertaLista};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{EstadoDoProcesso, SubmissaoDerivada, TelaServida};
use crate::instalacao::Instalacao;

pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    oferta: &OfertaLista,
) -> anyhow::Result<SubmissaoDerivada> {
    let acao = if oferta.eh_sintetica() {
        AcaoDoSei::BlocoAssinaturaExcluirSintetico
    } else {
        AcaoDoSei::BlocoExcluir
    };
    oferta_lista::derivar_submissao_na_lista(
        instalacao,
        tela,
        unidade,
        numero,
        oferta.action(),
        acao,
        EstadoDoProcesso::BlocoExcluido,
    )
}
