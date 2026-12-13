//! Leitura de telas e envio de formulários de navegação em `processo_criar`.
use super::ErroCriar;
use crate::formulario_web::{
    ErroSubmissaoFormulario, FalhaNaTentativa, OperacaoDeFormulario, RespostaDoEnvio, TelaServida,
    derivar_submissao, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte::decodificar_resposta;
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::EnvioDoControle;

pub(super) struct Tela {
    pub(super) url: String,
    pub(super) html: crate::tela_html::HtmlServido,
    pub(super) mime: String,
}

pub(super) fn get<V: EnvioDoControle>(
    envio: &mut V,
    url: &str,
    cookie: &str,
    requisicoes: &mut u32,
) -> Result<Tela, ErroCriar> {
    *requisicoes += 1;
    let resposta = envio.get(url, cookie).map_err(ErroCriar::Transporte)?;
    let mime = resposta.mime.clone();
    let html = decodificar_resposta(resposta).map_err(ErroCriar::Transporte)?;
    Ok(Tela {
        url: url.to_owned(),
        html,
        mime,
    })
}

#[allow(clippy::too_many_arguments)] // contexto da sessão e a operação são explícitos.
pub(super) fn enviada<V: EnvioDoControle>(
    envio: &mut V,
    cookie: &CookieDaSessao,
    operacao: &OperacaoDeFormulario,
    instalacao: &Instalacao,
    tela: &Tela,
    unidade: &str,
    campos: &[(&str, &str)],
    requisicoes: &mut u32,
    eh_escrita: bool,
) -> Result<RespostaDoEnvio, ErroCriar> {
    let codificacao = codificacao_da_tela(&tela.mime).ok_or(ErroCriar::Formulario)?;
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let submissao = derivar_submissao(operacao, instalacao, &servida, Some(unidade), campos)
        .map_err(ErroCriar::Submissao)?;
    let resultado = tentar_submissao_via(submissao, cookie, |s, c| {
        *requisicoes += 1;
        envio.post(s, c)
    });
    // Após iniciar a escrita, até uma falha de transporte tem efeito incerto.
    resultado.map_err(|falha| match falha {
        FalhaNaTentativa::RecusaExplicitaDoSei(mensagem) => {
            ErroCriar::Submissao(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem))
        }
        FalhaNaTentativa::AposChamarTransporte(_) if eh_escrita => ErroCriar::NaoConfirmado,
        FalhaNaTentativa::AntesDoTransporte(erro)
        | FalhaNaTentativa::AposChamarTransporte(erro) => ErroCriar::Submissao(erro),
    })
}
