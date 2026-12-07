//! Endereço do GET de exclusão oferecido no corpo de excluirProcesso() no PEN1.
use super::EnderecoDeEscrita;
use super::concluir::{FuncaoForaDaForma, urls_das_funcoes};
use super::endereco::{EnderecoRecusado, conferir_endereco_relativo};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::instalacao::Instalacao;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroFuncaoDeExcluir {
    FuncaoDeExclusaoForaDaForma(#[source] FuncaoForaDaForma),
    FuncaoDeExclusaoAusente,
    FuncoesDeExclusaoRepetidas,
    ContextoDeExclusaoDivergente,
    EnderecoDeExclusaoRecusado(#[source] EnderecoRecusado),
}

pub(crate) fn ler_funcao_de_excluir(
    instalacao: &Instalacao,
    tela: &EnderecoDeEscrita,
    html: &str,
    id: &str,
) -> Result<EnderecoDeEscrita, ErroFuncaoDeExcluir> {
    use ErroFuncaoDeExcluir::*;
    let achados = urls_das_funcoes(html, "excluirProcesso").map_err(FuncaoDeExclusaoForaDaForma)?;
    let url = match achados.as_slice() {
        [unica] => unica,
        [] => return Err(FuncaoDeExclusaoAusente),
        _ => return Err(FuncoesDeExclusaoRepetidas),
    };
    let endereco = conferir_endereco_relativo(instalacao, url, AcaoDoSei::ProcedimentoExcluir, id)
        .map_err(EnderecoDeExclusaoRecusado)?;
    let origem = tela.as_str().split_once('?').map(|(_, consulta)| consulta);
    let destino = url.split_once('?').map(|(_, consulta)| consulta);
    let origem = ConsultaDoControlador::da_url(origem).map_err(|_| ContextoDeExclusaoDivergente)?;
    let destino =
        ConsultaDoControlador::da_url(destino).map_err(|_| ContextoDeExclusaoDivergente)?;
    let mesmo_contexto = ["infra_sistema", "infra_unidade_atual"]
        .iter()
        .all(|chave| {
            origem.unico(chave).is_ok_and(|valor| {
                !valor.is_empty()
                    && valor.bytes().all(|b| b.is_ascii_digit())
                    && destino.unico(chave) == Ok(valor)
            })
        });
    if !destino.sem_chaves_repetidas()
        || destino.acao_de_origem() != Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        || !mesmo_contexto
    {
        return Err(ContextoDeExclusaoDivergente);
    }
    Ok(EnderecoDeEscrita::novo(endereco))
}
