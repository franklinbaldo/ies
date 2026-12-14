//! Consumidor GREEN candidato #876. Somente após RED causal e autorização.
use super::cadastro::{self, CadastroConfirmacao};
use super::{Abertura, EnvioDoControle, ErroDestino, FalhaLeitura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ErroBloco, ListaComLinks, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ErroSubmissaoFormulario, Redirecionamento302, RespostaDoEnvio, SubmissaoDerivada,
    consulta_do_controlador, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::transporte;

pub(in crate::bloco_cli) fn ler_detalhe_tipado<V: EnvioDoControle>(
    instalacao: &Instalacao,
    url_lista: &str,
    lista: &ListaComLinks,
    numero: &str,
    tipo: TipoBloco,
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
    let detalhe = ler_detalhe_anotacoes_literais(&html, numero, tipo, estado)
        .map_err(FalhaLeitura::Detalhe)?;
    if detalhe.itens.len() != detalhe.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    Ok(detalhe)
}

// O Location sintético ou real (ex: #ID-118) é conferido como dado antes de emitir o recibo.
fn aceite(r: &Redirecionamento302, tipo: TipoBloco) -> bool {
    r.localizacao()
        .and_then(|l| consulta_do_controlador(l, r.url_do_envio()))
        .map(|q| q.split_once('#').map_or(q, |(sem_frag, _)| sem_frag))
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| {
            q.acao() == Ok(tipo.acao().como_na_url())
                && q.acao_de_origem() == Ok(tipo.acao_alterar().como_na_url())
        })
}

fn reler_cadastro<V: EnvioDoControle>(
    instalacao: &Instalacao,
    url_lista: &str,
    lista: &ListaComLinks,
    tipo: TipoBloco,
    numero: &str,
    cookie: &str,
    envio: &mut V,
) -> Result<CadastroConfirmacao, ErroDestino> {
    let url = lista
        .url_de_alteracao_tipada(instalacao, url_lista, numero, tipo)
        .map_err(FalhaLeitura::from)?;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
    Ok(cadastro::ler_confirmacao(&html, numero)?)
}

fn reler<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    unidade: &str,
    tipo: TipoBloco,
    numero: &str,
) -> Result<(CadastroConfirmacao, BlocoDetalhado), ErroDestino> {
    let (_, aberta) = abertura.lista(tipo, Some(unidade))?;
    let tela = aberta.tela;
    let lista = aberta.lista;
    let cookie = abertura.sessao.cookie().valor()?;
    // Obter ambos os resultados antes de propagar erro cadastral:
    // o negativo SemEfeito também precisa de releitura independente do detalhe.
    let cadastro = reler_cadastro(
        &tela.instalacao,
        &tela.url,
        &lista,
        tipo,
        numero,
        cookie,
        abertura.envio,
    );
    let detalhe = ler_detalhe_tipado(
        &tela.instalacao,
        &tela.url,
        &lista,
        numero,
        tipo,
        cookie,
        abertura.envio,
    );
    combinar_releituras(cadastro, detalhe)
}

fn combinar_releituras(
    cadastro: Result<CadastroConfirmacao, ErroDestino>,
    detalhe: Result<BlocoDetalhado, FalhaLeitura>,
) -> Result<(CadastroConfirmacao, BlocoDetalhado), ErroDestino> {
    match (cadastro, detalhe) {
        (Ok(cadastro), Ok(detalhe)) => Ok((cadastro, detalhe)),
        (cadastro, detalhe) => Err(super::ErroDestino::Releitura(ErroReleitura {
            cadastro: cadastro.err().map(Box::new),
            detalhe: detalhe.err().map(Box::new),
        })),
    }
}

fn redirecionamento_do_post(
    resposta: Result<RespostaDoEnvio, ErroSubmissaoFormulario>,
) -> Result<Redirecionamento302, ErroDestino> {
    match resposta {
        Ok(RespostaDoEnvio::Redirecionamento(r)) => Ok(r),
        Ok(RespostaDoEnvio::Html(_)) => Err(FalhaLeitura::NaoConfirmado.into()),
        Err(causa) => Err(causa.into()),
    }
}

fn mesmo_cadastro(a: &CadastroConfirmacao, b: &CadastroConfirmacao) -> bool {
    let norm = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
    let mut destinos_a: Vec<_> = a
        .destinos
        .iter()
        .map(|d| (d.id.as_str(), d.nome.as_str()))
        .collect();
    let mut destinos_b: Vec<_> = b
        .destinos
        .iter()
        .map(|d| (d.id.as_str(), d.nome.as_str()))
        .collect();
    destinos_a.sort_unstable();
    destinos_b.sort_unstable();
    a.campo_descricao == b.campo_descricao
        && norm(&a.descricao) == norm(&b.descricao)
        && a.grupo == b.grupo
        && destinos_a == destinos_b
}

pub(super) fn enviar_e_conferir<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: &str,
    tipo: TipoBloco,
    numero: &str,
    submissao: SubmissaoDerivada,
    esperado: &CadastroConfirmacao,
    antes: &BlocoDetalhado,
) -> Result<(), ErroDestino> {
    // A submissão não é Clone e o envio a consome. Não seguir 302 nem repetir POST.
    let resposta = enviar_submissao_via(submissao, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    });
    let r = redirecionamento_do_post(resposta)?;
    let (cadastro, detalhe) = reler(&mut abertura, unidade, tipo, numero)?;
    if !aceite(&r, tipo) || !mesmo_cadastro(&cadastro, esperado) || &detalhe != antes {
        return Err(FalhaLeitura::NaoConfirmado.into());
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
#[error("ErroReleitura {{ cadastro: {cadastro:?}, detalhe: {detalhe:?} }}")]
pub(in crate::bloco_cli) struct ErroReleitura {
    cadastro: Option<Box<ErroDestino>>,
    detalhe: Option<Box<FalhaLeitura>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recusa_do_sei_permanece_tipificada_sem_releitura() {
        let erro = redirecionamento_do_post(Err(
            ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei("Destino recusado".into()),
        ))
        .expect_err("recusa explícita não é aceite");
        assert!(matches!(
            erro,
            ErroDestino::Submissao(
                ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(ref mensagem)
            ) if mensagem == "Destino recusado"
        ));
    }

    #[test]
    fn preserva_causas_tipadas_do_cadastro_e_do_detalhe() {
        let erro = combinar_releituras(
            Err(ErroDestino::Cadastro(cadastro::ErroCadastro::Forma)),
            Err(FalhaLeitura::NaoConfirmado),
        )
        .expect_err("nenhuma leitura conseguiu confirmar o cadastro");
        assert!(matches!(
            erro,
            ErroDestino::Releitura(ErroReleitura {
                cadastro: Some(cadastro),
                detalhe: Some(detalhe),
            }) if matches!(cadastro.as_ref(), ErroDestino::Cadastro(cadastro::ErroCadastro::Forma))
                && matches!(detalhe.as_ref(), FalhaLeitura::NaoConfirmado)
        ));
    }
}
