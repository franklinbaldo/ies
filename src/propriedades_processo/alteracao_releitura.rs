use super::*;
use crate::processo_obter::abrir_arvore_pelo_trabalho_com_html;

pub(super) fn enviar_e_reler<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    (id, esperado): (&str, &PropriedadesLidas),
    trabalho: Option<&str>,
    cookie: &crate::transporte::sessao::CookieLido,
) -> Result<bool, ErroAlterar> {
    let mut tentou = false;
    let resposta = enviar_submissao_via(submissao, sessao.cookie, |s, c| {
        tentou = true;
        rede.post(s, c)
    });
    let falha = match resposta {
        Err(erro) if !tentou => return Err(ErroAlterar::Formulario(erro)),
        Err(erro) => Some(erro),
        Ok(_) => None,
    };
    let lidas = match trabalho {
        Some(trabalho) => {
            match por_trabalho(sessao, numero, unidade, id, indice, rede, trabalho, cookie) {
                Ok(lidas) => lidas,
                Err(ErroAlterar::Abertura(leitura)) => {
                    return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                        envio: falha,
                        leitura: Box::new(leitura),
                    });
                }
                Err(erro) => return Err(erro),
            }
        }
        None => None,
    };
    let lidas = if let Some(lidas) = lidas {
        lidas
    } else {
        let mut pedido = leitura(numero, unidade, true);
        pedido.propriedades = true;
        let relido = match obter_processo(sessao, &pedido, indice, rede) {
            Ok(relido) => relido,
            Err(leitura) => {
                return Err(ErroAlterar::NaoConfirmadoPorFalhaDeLeitura {
                    envio: falha,
                    leitura: Box::new(leitura),
                });
            }
        };
        if relido.arvore.processo.id != id {
            return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
        }
        match relido.propriedades {
            Propriedades::Lidas(lidas) => *lidas,
            _ => return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha)),
        }
    };
    if lidas != *esperado {
        return Err(ErroAlterar::NaoConfirmadoPorDivergencia(falha));
    }
    Ok(falha.is_some())
}

pub(super) fn por_trabalho<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    unidade: Option<&str>,
    id: &str,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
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
        (Some(alvo), None) | (None, Some(alvo)) => alvo == id,
        _ => false,
    };
    if consulta.acao() != Ok("procedimento_trabalhar")
        || !alvo_valido
        || consulta.valores("id_documento").next().is_some()
        || !consulta.sem_chaves_repetidas()
    {
        return Ok(None);
    }
    let pedido = leitura(numero, unidade, true);
    let Some((arvore, html)) =
        abrir_arvore_pelo_trabalho_com_html(sessao, &pedido, indice, rede, trabalho, id)?
    else {
        return Ok(None);
    };
    if arvore.processo.id != id {
        return Ok(None);
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroAlterar::OrigemNaoAutorizada)?;
    let link = ler_link_das_propriedades(&instalacao, &html, id)?
        .filter(|link| link.fonte == FonteDasPropriedades::Alterar)
        .ok_or(ErroAlterar::AlteracaoNaoOferecida)?;
    let (html, _mime) = obter_tela(rede, cookie, link.as_str())?;
    Ok(Some(ler_propriedades(
        &html,
        numero.as_str(),
        id,
        FonteDasPropriedades::Alterar,
    )?))
}
