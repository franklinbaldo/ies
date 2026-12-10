//! Releitura fresca da árvore e do formulário após excluir um prazo.
use super::*;

pub(super) fn link_fresco<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &crate::processo_obter::PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    dados: &ExclusaoPreparada,
    rede: &mut Contador<'_, V>,
    instalacao: &Instalacao,
) -> Result<String, FalhaDoPrazo> {
    let html = if let Some(endereco) = &dados.endereco_da_arvore {
        crate::processo_obter::reler_html_da_arvore_publicada(
            sessao,
            pedido,
            indice,
            rede,
            endereco,
            &dados.id_procedimento,
        )
        .map_err(FalhaDoPrazo::ProcessoRelidoNaoAbriu)?
    } else {
        None
    };
    let link = html
        .map(|html| {
            crate::arvore_processo::ler_link_do_prazo(
                instalacao,
                html.as_str(),
                &dados.id_procedimento,
            )
            .map_err(FalhaDoPrazo::LinkDePrazoRelidoIlegivel)
        })
        .transpose()?
        .flatten();
    match link {
        Some(link) => Ok(link),
        // Se a oferta estiver ausente ou expirada, retoma a navegação normal.
        None => abrir_para_escrever(sessao, pedido, indice, rede)
            .map_err(FalhaDoPrazo::ProcessoRelidoNaoAbriu)?
            .1
            .prazo
            .map_err(FalhaDoPrazo::LinkDePrazoRelidoIlegivel)?
            .ok_or(FalhaDoPrazo::NaoConfirmado(None)),
    }
}
