//! Derivação da escrita individual de conclusão na lista de assinatura.
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{EstadoDoProcesso, SubmissaoDerivada, TelaServida};
use crate::instalacao::Instalacao;

pub(super) fn derivar(
    acao: AcaoDoSei,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    action_observada: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    super::super::acao_lista::derivar_post_acao_lista(
        acao,
        EstadoDoProcesso::BlocoConcluido,
        instalacao,
        tela,
        unidade,
        numero,
        action_observada,
    )
}
