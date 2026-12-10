//! Leitura informativa de metadados do processo com degradação segura para
//! leitura parcial quando pastas estão incompletas (Refs #342).
use super::{
    EnvioDoProcesso, ErroProcessoObter, PedidoDoProcesso, ProcessoAberto, SessaoDoProcesso,
    fluxo::abrir_para_escrever_interno,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ler_barra_do_documento;
use crate::arvore_processo::link_dos_pontos_de_controle;
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_acessos_externos::link_dos_acessos_externos;

/// Guarda uma oferta de leitura sem abrir o gerenciador. O comando que
/// consome o link ainda confere a tela fresca antes de usar seu conteúdo.
pub(crate) fn guardar_oferta_do_gerenciador(
    instalacao: &Instalacao,
    indice: &IndiceLocal,
    arvore: &str,
    chave: ChaveDoLink<'_>,
) {
    if !indice.ligado() {
        return;
    }
    let url = match chave.acao {
        AcaoDoSei::AcessoExternoGerenciar => {
            link_dos_acessos_externos(instalacao, arvore, chave.alvo).ok()
        }
        AcaoDoSei::AndamentoSituacaoGerenciar => {
            link_dos_pontos_de_controle(instalacao, arvore, chave.alvo).ok()
        }
        _ => return,
    };
    if let Some(url) = url
        && unidade_dos_links(&url).is_ok_and(|id| id == chave.unidade)
    {
        indice.guardar_link(instalacao, chave, &url);
    }
}

/// Abre o processo para consulta informativa de metadados, habilitando
/// a leitura parcial segura se pastas estiverem incompletas.
pub(crate) fn obter_processo_informativo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoProcesso<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    controle_do_relogin: Option<crate::transporte::envio_post::TelaDoControle>,
) -> Result<ProcessoAberto, ErroProcessoObter> {
    let mut pedido_informativo = *pedido;
    pedido_informativo.leitura_das_pastas = super::LeituraDasPastas::Informativa;
    let (aberto, acoes, _) = abrir_para_escrever_interno(
        sessao,
        &pedido_informativo,
        indice,
        envio,
        false,
        controle_do_relogin,
    )?;
    if let (Some(instalacao), Ok(unidade)) = (
        Instalacao::interpretar(sessao.origem),
        unidade_dos_links(sessao.url_do_controle),
    ) {
        let geracao = crate::sessao_login::geracao_da_sessao(&acoes.cookie);
        let alvo = aberto.arvore.processo.id.as_str();
        let arvore = acoes.html_da_arvore.as_str();
        for acao in [
            AcaoDoSei::AcessoExternoGerenciar,
            AcaoDoSei::AndamentoSituacaoGerenciar,
        ] {
            guardar_oferta_do_gerenciador(
                &instalacao,
                indice,
                arvore,
                ChaveDoLink {
                    geracao_sessao: &geracao,
                    unidade: &unidade,
                    acao,
                    alvo,
                },
            );
        }

        // A barra publicada na árvore pode oferecer o histórico do documento,
        // desde que todos os identificadores pertençam ao contexto confirmado.
        if let Ok(sistema) =
            crate::consulta_do_controlador::id_decimal(sessao.url_do_controle, "infra_sistema")
        {
            for documento in &aberto.arvore.documentos {
                let identidade = (documento.id.as_str(), alvo);
                let oferta =
                    crate::documento_assinaturas_externas::link(&instalacao, arvore, identidade);
                if let Ok(url) = oferta
                    && unidade_dos_links(&url).is_ok_and(|id| id == unidade)
                    && crate::consulta_do_controlador::id_decimal(&url, "infra_sistema")
                        .is_ok_and(|id| id == sistema)
                {
                    indice.guardar_link(
                        &instalacao,
                        ChaveDoLink {
                            geracao_sessao: &geracao,
                            unidade: &unidade,
                            acao: AcaoDoSei::AssinaturaExternaGerenciar,
                            alvo: &documento.id,
                        },
                        &url,
                    );
                }
                if documento.numero_sei.is_none() {
                    continue;
                }
                let Ok(barra) = ler_barra_do_documento(&instalacao, arvore, &documento.id, alvo)
                else {
                    continue;
                };
                let Some(url) = barra.versoes.map(|endereco| endereco.as_str().to_owned()) else {
                    continue;
                };
                let mesmo_escopo = unidade_dos_links(&url).is_ok_and(|id| id == unidade)
                    && crate::consulta_do_controlador::id_decimal(&url, "infra_sistema")
                        .is_ok_and(|id| id == sistema)
                    && crate::consulta_do_controlador::id_decimal(&url, "id_procedimento")
                        .is_ok_and(|id| id == alvo)
                    && crate::consulta_do_controlador::id_decimal(&url, "id_documento")
                        .is_ok_and(|id| id == documento.id);
                if mesmo_escopo {
                    let objeto = format!("versoes:{alvo}:{}", documento.id);
                    indice.guardar_link(
                        &instalacao,
                        ChaveDoLink {
                            geracao_sessao: &geracao,
                            unidade: &unidade,
                            acao: AcaoDoSei::DocumentoVersaoListar,
                            alvo: &objeto,
                        },
                        &url,
                    );
                }
            }
        }
    }
    Ok(aberto)
}
