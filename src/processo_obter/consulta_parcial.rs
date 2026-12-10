//! Leitura informativa de metadados do processo com degradação segura para
//! leitura parcial quando pastas estão incompletas (Refs #342).
use super::{
    EnvioDoProcesso, ErroProcessoObter, PedidoDoProcesso, ProcessoAberto, SessaoDoProcesso,
    abrir_para_escrever,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::link_dos_pontos_de_controle;
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_acessos_externos::link_dos_acessos_externos;

/// Abre o processo para consulta informativa de metadados, habilitando
/// a leitura parcial segura se pastas estiverem incompletas.
pub(crate) fn obter_processo_informativo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<ProcessoAberto, ErroProcessoObter> {
    let mut pedido_informativo = *pedido;
    pedido_informativo.leitura_das_pastas = super::LeituraDasPastas::Informativa;
    let (aberto, acoes) = abrir_para_escrever(sessao, &pedido_informativo, indice, envio)?;
    if let (Some(instalacao), Ok(unidade)) = (
        Instalacao::interpretar(sessao.origem),
        unidade_dos_links(sessao.url_do_controle),
    ) {
        let geracao = crate::sessao_login::geracao_da_sessao(&acoes.cookie);
        let alvo = aberto.arvore.processo.id.as_str();
        let arvore = acoes.html_da_arvore.as_str();
        // São ofertas da árvore, sem ler os respectivos gerenciadores. O
        // comando de destino ainda confere o estado e o escopo da resposta.
        let ofertas = [
            (
                AcaoDoSei::AcessoExternoGerenciar,
                link_dos_acessos_externos(&instalacao, arvore, alvo).ok(),
            ),
            (
                AcaoDoSei::AndamentoSituacaoGerenciar,
                link_dos_pontos_de_controle(&instalacao, arvore, alvo).ok(),
            ),
        ];
        for (acao, url) in ofertas {
            if let Some(url) = url
                && unidade_dos_links(&url).is_ok_and(|id| id == unidade)
            {
                indice.guardar_link(
                    &instalacao,
                    ChaveDoLink {
                        geracao_sessao: &geracao,
                        unidade: &unidade,
                        acao,
                        alvo,
                    },
                    &url,
                );
            }
        }
    }
    Ok(aberto)
}
