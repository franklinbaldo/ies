use super::*;
use crate::formulario_web::Redirecionamento302;
use crate::processo_obter::abrir_arvore_pelo_trabalho_com_html;
use crate::transporte::FalhaTransporte;

pub(super) struct ContextoDaLeitura<'a, 's, 'v, V> {
    pub(super) sessao: &'a SessaoDoProcesso<'s>,
    pub(super) numero: &'a NumeroProcesso,
    pub(super) unidade: Option<&'a str>,
    pub(super) id: &'a str,
    pub(super) indice: &'a IndiceLocal,
    pub(super) rede: &'a mut Contador<'v, V>,
}

pub(super) fn enviar_e_reler<V: EnvioDoProcesso>(
    mut contexto: ContextoDaLeitura<'_, '_, '_, V>,
    submissao: SubmissaoDerivada,
    esperado: &PropriedadesLidas,
    trabalho: Option<&str>,
    cookie: &crate::transporte::sessao::CookieLido,
) -> Result<bool, ErroAlterar> {
    let resposta =
        crate::formulario_web::tentar_submissao_via(submissao, contexto.sessao.cookie, |s, c| {
            contexto.rede.post(s, c)
        });
    let (redirecionamento, falha) = match resposta {
        Err(crate::formulario_web::FalhaNaTentativa::AntesDoTransporte(erro)) => {
            return Err(ErroAlterar::Formulario(erro));
        }
        Err(crate::formulario_web::FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
            return Err(ErroAlterar::Formulario(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
            ));
        }
        Err(crate::formulario_web::FalhaNaTentativa::AposChamarTransporte(erro)) => {
            (None, Some(erro))
        }
        Ok(RespostaDoEnvio::Redirecionamento(redirecionamento)) => (Some(redirecionamento), None),
        Ok(_) => (None, None),
    };
    let lidas = if let Some(redirecionamento) = redirecionamento {
        por_redirecionamento(&mut contexto, &redirecionamento, cookie)?
    } else {
        None
    };
    let lidas = if let Some(lidas) = lidas {
        Some(lidas)
    } else {
        match trabalho {
            Some(trabalho) => match por_trabalho(&mut contexto, trabalho, cookie) {
                Ok(lidas) => lidas,
                Err(ErroAlterar::Abertura(leitura)) => {
                    return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                        envio: falha,
                        leitura: Box::new(leitura),
                    });
                }
                Err(erro) => return Err(erro),
            },
            None => None,
        }
    };
    let lidas = if let Some(lidas) = lidas {
        lidas
    } else {
        let mut pedido = leitura(contexto.numero, contexto.unidade, true);
        pedido.propriedades = true;
        let relido = match obter_processo(contexto.sessao, &pedido, contexto.indice, contexto.rede)
        {
            Ok(relido) => relido,
            Err(leitura) => {
                return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                    envio: falha,
                    leitura: Box::new(leitura),
                });
            }
        };
        if relido.arvore.processo.id != contexto.id {
            return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
        }
        match relido.propriedades {
            Propriedades::Lidas(lidas) => *lidas,
            _ => return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha)),
        }
    };
    if &lidas != esperado {
        return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
    }
    Ok(falha.is_some())
}

/// Usa o 302 assinado do POST apenas quando ele conserva o processo e o
/// escopo sistema/unidade da action submetida. Lê árvore e cadastro novos;
/// qualquer oferta recusada cai no percurso por `procedimento_trabalhar`.
fn por_redirecionamento<V: EnvioDoProcesso>(
    contexto: &mut ContextoDaLeitura<'_, '_, '_, V>,
    redirecionamento: &Redirecionamento302,
    cookie: &str,
) -> Result<Option<PropriedadesLidas>, ErroAlterar> {
    let Some(location) = redirecionamento.localizacao() else {
        return Ok(None);
    };
    let post_url = redirecionamento.url_do_envio();
    let Some(consulta_post) = post_url.split_once('?').map(|(_, q)| q) else {
        return Ok(None);
    };
    let Ok(post) = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta_post) else {
        return Ok(None);
    };
    let Some(consulta) = crate::formulario_web::consulta_do_controlador(location, post_url) else {
        return Ok(None);
    };
    let Ok(alvo) = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta) else {
        return Ok(None);
    };
    let contexto_igual = |chave| {
        post.unico(chave)
            .ok()
            .is_some_and(|valor| alvo.unico(chave).ok() == Some(valor))
    };
    let Ok(hash) = alvo.unico("infra_hash") else {
        return Ok(None);
    };
    if post.acao() != Ok("procedimento_alterar")
        || !post.sem_chaves_repetidas()
        || post.unico("id_procedimento") != Ok(contexto.id)
        || alvo.acao() != Ok("arvore_visualizar")
        || alvo.acao_de_origem() != Ok("procedimento_alterar")
        || alvo.unico("id_procedimento") != Ok(contexto.id)
        || !contexto_igual("infra_sistema")
        || !contexto_igual("infra_unidade_atual")
        || !alvo.sem_chaves_repetidas()
        || alvo.valores("acao_ajax").next().is_some()
        || hash.len() != 64
        || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Ok(None);
    }
    let Some((base, _)) = post_url.split_once('?') else {
        return Ok(None);
    };
    let url = format!("{base}?{consulta}");
    let Some(instalacao) = Instalacao::interpretar(contexto.sessao.origem) else {
        return Err(ErroAlterar::OrigemNaoAutorizada);
    };
    let html = match ler_pagina_atual(contexto, &url, cookie) {
        Ok(html) => html,
        Err(falha) if falha_terminal(&falha) => {
            return Err(ErroAlterar::Abertura(ErroProcessoObter::Transporte(falha)));
        }
        Err(_) => return Ok(None),
    };
    if crate::arvore_processo::ler_arvore(&html, contexto.numero.as_str(), contexto.id).is_err() {
        return Ok(None);
    }
    let Ok(Some(link)) = ler_link_das_propriedades(&instalacao, &html, contexto.id) else {
        return Ok(None);
    };
    if link.fonte != FonteDasPropriedades::Alterar {
        return Ok(None);
    }
    let html = match ler_pagina_atual(contexto, link.as_str(), cookie) {
        Ok(html) => html,
        Err(falha) if falha_terminal(&falha) => {
            return Err(ErroAlterar::Abertura(ErroProcessoObter::Transporte(falha)));
        }
        Err(_) => return Ok(None),
    };
    let Ok(propriedades) = ler_propriedades(
        &html,
        contexto.numero.as_str(),
        contexto.id,
        FonteDasPropriedades::Alterar,
    ) else {
        return Ok(None);
    };
    Ok(Some(propriedades))
}

fn ler_pagina_atual<V: EnvioDoProcesso>(
    contexto: &mut ContextoDaLeitura<'_, '_, '_, V>,
    url: &str,
    cookie: &str,
) -> Result<crate::tela_html::HtmlServido, FalhaTransporte> {
    let instalacao = Instalacao::interpretar(contexto.sessao.origem)
        .ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let resposta = contexto.rede.get_sem_seguir(url, cookie)?;
    crate::transporte::envio_post::decodificar_tela_get(&instalacao, url, resposta.resposta)
        .map(|(html, _)| html)
}

fn falha_terminal(falha: &FalhaTransporte) -> bool {
    matches!(
        falha,
        FalhaTransporte::BloqueioDeSegurancaDaInstalacao(_)
            | FalhaTransporte::ControleRedirecionadoParaOLogin(_)
            | FalhaTransporte::PaginaDeLoginRecebidaNoControle
    )
}

pub(super) fn por_trabalho<V: EnvioDoProcesso>(
    contexto: &mut ContextoDaLeitura<'_, '_, '_, V>,
    trabalho: &str,
    cookie: &str,
) -> Result<Option<PropriedadesLidas>, ErroAlterar> {
    let Some(partes) = crate::url_observada::UrlHttps::interpretar(trabalho) else {
        return Ok(None);
    };
    let Some(consulta) = partes.consulta else {
        return Ok(None);
    };
    let Ok(consulta) = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta) else {
        return Ok(None);
    };
    let protocolo = crate::consulta_do_controlador::id_decimal(trabalho, "id_protocolo").ok();
    let procedimento = crate::consulta_do_controlador::id_decimal(trabalho, "id_procedimento").ok();
    let alvo_valido = match (protocolo, procedimento) {
        (Some(alvo), None) | (None, Some(alvo)) => alvo == contexto.id,
        _ => false,
    };
    if consulta.acao() != Ok("procedimento_trabalhar")
        || !alvo_valido
        || consulta.valores("id_documento").next().is_some()
        || !consulta.sem_chaves_repetidas()
    {
        return Ok(None);
    }
    let pedido = leitura(contexto.numero, contexto.unidade, true);
    let Some(lida) = abrir_arvore_pelo_trabalho_com_html(
        contexto.sessao,
        &pedido,
        contexto.indice,
        contexto.rede,
        trabalho,
        contexto.id,
    )?
    else {
        return Ok(None);
    };
    if lida.arvore.processo.id != contexto.id {
        return Ok(None);
    }
    let instalacao =
        Instalacao::interpretar(contexto.sessao.origem).ok_or(ErroAlterar::OrigemNaoAutorizada)?;
    let link = ler_link_das_propriedades(&instalacao, &lida.html, contexto.id)?
        .filter(|link| link.fonte == FonteDasPropriedades::Alterar)
        .ok_or(ErroAlterar::AlteracaoNaoOferecida)?;
    let (html, _mime) = obter_tela(contexto.rede, cookie, link.as_str())?;
    Ok(Some(ler_propriedades(
        &html,
        contexto.numero.as_str(),
        contexto.id,
        FonteDasPropriedades::Alterar,
    )?))
}
