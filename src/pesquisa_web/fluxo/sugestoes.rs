use super::{SessaoDaBusca, abrir_pesquisa, servida};
use crate::colheita_do_controle::Colheita;
use crate::instalacao::Instalacao;
use crate::pesquisa_web::contato::Sugestao;
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::selecoes::{CatalogoDaPesquisa, oferta_de_catalogo, sugerir};
use crate::transporte::FalhaTransporte;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::visao_do_controle::EnvioDoControle;

#[derive(serde::Serialize)]
pub(crate) struct SugestoesDaPesquisa {
    pub(crate) unidade: String,
    pub(crate) requisicoes: u8,
    pub(crate) sugestoes: Vec<Sugestao>,
}

/// Abre a tela de pesquisa e consulta apenas o autocomplete publicado.
pub(crate) fn buscar_sugestoes<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    catalogo: CatalogoDaPesquisa,
    termo: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<SugestoesDaPesquisa, ErroBuscaDeProcesso> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let acao = catalogo.acao();
    if let Some(oferta) = colheita.oferta_autocomplete(acao, unidade_pedida) {
        let instalacao =
            Instalacao::interpretar(sessao.origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
        match sugerir(
            envio,
            &instalacao,
            &oferta,
            sessao.cookie,
            catalogo,
            termo,
            &mut requisicoes,
        ) {
            Ok(sugestoes) => {
                return Ok(SugestoesDaPesquisa {
                    unidade: oferta.sigla,
                    requisicoes: requisicoes.total_u8(),
                    sugestoes,
                });
            }
            Err(ErroBuscaDeProcesso::ContatoConsultaRecusada) => {}
            Err(ErroBuscaDeProcesso::Transporte(erro))
                if erro
                    .status_http()
                    .is_some_and(|recusa| matches!(recusa.status, 404 | 410)) => {}
            Err(erro) => return Err(erro),
        }
        colheita.esquecer_autocomplete_lido(acao, &oferta);
    }
    let aberta = abrir_pesquisa(sessao, unidade_pedida, colheita, &mut requisicoes, envio)?;
    let tela = servida(&aberta.tela)?;
    let oferta = oferta_de_catalogo(&tela, &aberta.unidade, catalogo)?;
    let sugestoes = sugerir(
        envio,
        &aberta.instalacao,
        &oferta,
        sessao.cookie,
        catalogo,
        termo,
        &mut requisicoes,
    )?;
    colheita.guardar_autocomplete(acao, &oferta);
    for outro in CatalogoDaPesquisa::TODOS {
        if outro.acao() != acao
            && let Ok(oferta) = oferta_de_catalogo(&tela, &aberta.unidade, outro)
        {
            colheita.guardar_autocomplete(outro.acao(), &oferta);
        }
    }
    Ok(SugestoesDaPesquisa {
        unidade: aberta.unidade,
        requisicoes: requisicoes.total_u8(),
        sugestoes,
    })
}
