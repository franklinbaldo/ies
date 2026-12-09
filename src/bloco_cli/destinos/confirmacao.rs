//! Consumidor GREEN candidato #876. Somente após RED causal e autorização.
use super::cadastro::{self, CadastroConfirmacao};
use super::{Abertura, EnvioDoControle, ErroDestino, FalhaLeitura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ErroBloco, ListaComLinks, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    Redirecionamento302, RespostaDoEnvio, SubmissaoDerivada, consulta_do_controlador,
    enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::transporte;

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

// O Location sintético é conferido como dado antes de emitir o recibo.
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
    abertura: &mut Abertura<'_, '_, V>,
    unidade: &str,
    numero: &str,
) -> Result<(CadastroConfirmacao, BlocoDetalhado), ErroDestino> {
    let (_, aberta) = abertura.lista(TipoBloco::Assinatura, Some(unidade))?;
    let tela = aberta.tela;
    let lista = aberta.lista;
    let cookie = abertura.sessao.cookie().valor()?;
    // Obter ambos os resultados antes de propagar erro cadastral:
    // o negativo SemEfeito também precisa de releitura independente do detalhe.
    let cadastro = reler_cadastro(
        &tela.instalacao,
        &tela.url,
        &lista,
        numero,
        cookie,
        abertura.envio,
    );
    let detalhe = ler_detalhe(
        &tela.instalacao,
        &tela.url,
        &lista,
        numero,
        cookie,
        abertura.envio,
    );
    Ok((cadastro?, detalhe?))
}

pub(super) fn enviar_e_conferir<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: &str,
    numero: &str,
    submissao: SubmissaoDerivada,
    esperado: &CadastroConfirmacao,
    antes: &BlocoDetalhado,
) -> Result<(), ErroDestino> {
    // A submissão não é Clone e o envio a consome. Não seguir 302 nem repetir POST.
    let resposta = enviar_submissao_via(submissao, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    });
    let Ok(RespostaDoEnvio::Redirecionamento(r)) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    let (cadastro, detalhe) =
        reler(&mut abertura, unidade, numero).map_err(|_| FalhaLeitura::NaoConfirmado)?;
    if !aceite(&r) || &cadastro != esperado || &detalhe != antes {
        return Err(FalhaLeitura::NaoConfirmado.into());
    }
    Ok(())
}
