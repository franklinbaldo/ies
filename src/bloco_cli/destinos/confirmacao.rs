//! Consumidor GREEN candidato #876. Somente após RED causal e autorização.
use super::cadastro::{self, CadastroConfirmacao};
use super::{EnvioDoControle, ErroDestino, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ErroBloco, ListaComLinks, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    Redirecionamento302, RespostaDoEnvio, SubmissaoDerivada, consulta_do_controlador,
    enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::{controle_reconhecido, transporte};

pub(in crate::bloco_cli) fn ler_detalhe<V: EnvioDoControle>(
    instalacao: &Instalacao,
    url_lista: &str,
    lista: &ListaComLinks,
    numero: &str,
    cookie: &str,
    envio: &mut V,
) -> Result<BlocoDetalhado, FalhaLeitura> {
    let url = bloco::resolver_link(
        instalacao,
        url_lista,
        lista.href_do_bloco(numero)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )?;
    let estado = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == numero)
        .ok_or(ErroBloco::BlocoNaoEncontradoNaPagina)?
        .estado;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
    let detalhe = ler_detalhe_anotacoes_literais(&html, numero, TipoBloco::Assinatura, estado)
        .map_err(FalhaLeitura::Detalhe)?;
    if detalhe.itens.len() != detalhe.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    Ok(detalhe)
}

// O Location sintético não é navegado. A lista é encontrada novamente no Controle.
fn aceite(r: &Redirecionamento302) -> bool {
    r.localizacao()
        .and_then(|l| consulta_do_controlador(l, r.url_do_envio()))
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| {
            q.acao() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
                && q.acao_de_origem() == Ok(AcaoDoSei::BlocoAssinaturaAlterar.como_na_url())
        })
}

fn reler_cadastro<V: EnvioDoControle>(
    instalacao: &Instalacao,
    url_lista: &str,
    lista: &ListaComLinks,
    numero: &str,
    cookie: &str,
    envio: &mut V,
) -> Result<CadastroConfirmacao, ErroDestino> {
    let url = lista
        .url_de_alteracao(instalacao, url_lista, numero)
        .map_err(FalhaLeitura::from)?;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
    Ok(cadastro::ler_confirmacao(&html, numero)?)
}

fn reler<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    numero: &str,
    envio: &mut V,
) -> Result<(CadastroConfirmacao, BlocoDetalhado), ErroDestino> {
    let controle = super::super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    if controle_reconhecido::unidade_do_controle(&controle.html).map_err(FalhaLeitura::from)?
        != unidade
    {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let url_lista = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )
    .map_err(FalhaLeitura::from)?;
    let cookie = sessao.cookie().valor()?;
    let html = transporte::decodificar_resposta(envio.get(&url_lista, cookie)?)?;
    let lista = bloco::ler_lista(&html, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    // Obter ambos os resultados antes de propagar erro cadastral:
    // o negativo SemEfeito também precisa de releitura independente do detalhe.
    let cadastro = reler_cadastro(
        &controle.instalacao,
        &url_lista,
        &lista,
        numero,
        cookie,
        envio,
    );
    let detalhe = ler_detalhe(
        &controle.instalacao,
        &url_lista,
        &lista,
        numero,
        cookie,
        envio,
    );
    Ok((cadastro?, detalhe?))
}

pub(super) fn enviar_e_conferir<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    numero: &str,
    submissao: SubmissaoDerivada,
    esperado: &CadastroConfirmacao,
    antes: &BlocoDetalhado,
    envio: &mut V,
) -> Result<(), ErroDestino> {
    // A submissão não é Clone e o envio a consome. Não seguir 302 nem repetir POST.
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
    let Ok(RespostaDoEnvio::Redirecionamento(r)) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    let (cadastro, detalhe) =
        reler(sessao, unidade, numero, envio).map_err(|_| FalhaLeitura::NaoConfirmado)?;
    if !aceite(&r) || &cadastro != esperado || &detalhe != antes {
        return Err(FalhaLeitura::NaoConfirmado.into());
    }
    Ok(())
}
