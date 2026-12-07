//! GET mutador único seguido de uma pesquisa derivada de um Controle novo.
use crate::arvore_processo::{EnderecoDeEscrita, ler_funcao_de_excluir};
use crate::formulario_web::{
    ErroSubmissaoFormulario, RespostaDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pesquisa_web::resposta::{
    ErroRespostaDaPesquisa, RespostaDaPesquisa, ler_resposta_html,
};
use crate::processo_concluir::FalhaDoEnvio;
use crate::processo_concluir::escrita::{Contador, obter_tela, pela_funcao};
use crate::processo_obter::{
    CAMPO_DA_PESQUISA_RAPIDA, EnvioDoProcesso, PESQUISA_RAPIDA, SessaoDoProcesso,
};
use crate::tela_html::HtmlServido;
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle;

pub(super) struct Alvo<'a> {
    pub(super) tela: &'a EnderecoDeEscrita,
    pub(super) id: &'a str,
    pub(super) nup: &'a str,
    pub(super) unidade: &'a str,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroProva {
    Controle(#[from] FalhaTransporte),
    CharsetDoControleNaoSuportado,
    Formulario(#[from] ErroSubmissaoFormulario),
    PesquisaRedirecionou,
    Resposta(#[from] ErroRespostaDaPesquisa),
    PesquisaAindaTemResultado,
}

#[derive(Debug, thiserror::Error)]
#[error("ExclusaoDeProcessoNaoConfirmada: confira antes de repetir")]
struct ExclusaoNaoConfirmada {
    #[source]
    prova: ErroProva,
}

#[derive(Debug, thiserror::Error)]
#[error(
    "ExclusaoIncerta: a pesquisa não encontrou o processo, mas o envio não foi confirmado; confira antes de repetir"
)]
struct ExclusaoIncerta {
    #[source]
    envio: FalhaDoEnvio,
}

pub(super) fn confirmar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    alvo: Alvo<'_>,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<bool> {
    let cookie = sessao.cookie.valor()?;
    let (html, _) = obter_tela(rede, cookie, alvo.tela.as_str())?;
    let endereco = ler_funcao_de_excluir(instalacao, alvo.tela, html.as_str(), alvo.id)?;
    let falha = pela_funcao(
        rede,
        cookie,
        endereco.as_str(),
        FalhaDoEnvio::RedirecionamentoNaFuncao,
    );
    // Depois da tentativa, os links e o ID locais podem estar vencidos.
    indice.esquecer_processo_excluido(instalacao, alvo.nup, alvo.id);
    verificar(sessao, &alvo, rede).map_err(|prova| ExclusaoNaoConfirmada { prova })?;
    if let Some(envio) = falha {
        return Err(ExclusaoIncerta { envio }.into());
    }
    Ok(true)
}

fn verificar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    alvo: &Alvo<'_>,
    rede: &mut Contador<'_, V>,
) -> Result<(), ErroProva> {
    let controle = crate::transporte::envio_post::ler_tela_via(
        sessao.url_do_controle,
        sessao.cookie,
        sessao.origem,
        |url, cookie| rede.get(url, cookie),
    )?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&controle.mime)
        .ok_or(ErroProva::CharsetDoControleNaoSuportado)?;
    let tela = TelaServida {
        url: &controle.url,
        html: &controle.html,
        codificacao,
    };
    let submissao = derivar_submissao(
        &PESQUISA_RAPIDA,
        &controle.instalacao,
        &tela,
        Some(alvo.unidade),
        &[(CAMPO_DA_PESQUISA_RAPIDA, alvo.nup)],
    )?;
    let RespostaDoEnvio::Html(html) =
        enviar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c))?
    else {
        return Err(ErroProva::PesquisaRedirecionou);
    };
    conferir_ausencia(&html)
}

pub(super) fn conferir_ausencia(html: &HtmlServido) -> Result<(), ErroProva> {
    match ler_resposta_html(html)? {
        RespostaDaPesquisa::SemResultado => Ok(()),
        _ => Err(ErroProva::PesquisaAindaTemResultado),
    }
}
