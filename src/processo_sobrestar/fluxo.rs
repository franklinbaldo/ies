//! Uma operação de escrita por confirmação, sem redirecionamento seguido,
//! sem retry e com uma leitura nova para verificar o estado do processo.
//! O formulário e a função são extraídos da mesma geração da sessão.
use super::{
    Acao, ErroSobrestamento, EstadoDaMudanca, PedidoDaMudanca, Preparada, Previa,
    preparar_com_acao, tela,
};
use crate::arvore_processo::{AbertoEm, ler_endereco_de_retomar};
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, RespostaDoEnvio, TelaServida, derivar_consulta_ajax,
    derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::FalhaDoEnvio;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela, pela_funcao};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, obter_processo, reler_arvore_publicada,
    reler_arvore_publicada_com_unidade,
};
use crate::transporte::{FalhaTransporte, decodificar_resposta_xml};
use crate::unidade_sobrestados::{VinculoObservado, ler_vinculo_na_lista, link_para_indice};
use crate::visao_do_controle::EnvioDoControle as _;

const IDENTIFICAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::ProtocoloRi1023,
    campos: &["idProcedimento"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN1/UFRJ/GO: procedimento_sobrestar objAjaxProtocoloRI1023 XML",
    },
};

/// A função também aceita prévia para que teste e comando usem o mesmo
/// contrato. O estado de entrada e a ação são conferidos antes de enviar.
pub(crate) fn executar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDaMudanca<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroSobrestamento> {
    let PedidoDaMudanca {
        nup,
        unidade,
        acao,
        motivo,
        vincular,
        confirmar,
    } = *pedido;
    if acao == Acao::Sobrestar && motivo.is_none_or(|m| m.trim().is_empty()) {
        return Err(ErroSobrestamento::MotivoVazio);
    }
    if acao == Acao::Sobrestar && vincular.is_some_and(|v| v == nup) {
        return Err(ErroSobrestamento::VincularAoProprioProcesso);
    }
    let mut rede = Contador::novo(envio);
    let Preparada {
        mut previa,
        endereco,
        cookie,
        arvore,
    } = preparar_com_acao(sessao, nup, unidade, acao, indice, &mut rede)?;
    if !confirmar && (acao != Acao::Sobrestar || vincular.is_none()) {
        return Ok(previa);
    }
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroSobrestamento::Abertura(
        ErroProcessoObter::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    ))?;
    let resposta_de_escrita_aceita = match acao {
        Acao::Sobrestar => {
            let (html, mime) =
                obter_tela(&mut rede, &cookie, endereco.as_str()).map_err(mapear_tela)?;
            tela::conferir_formulario(&html, &previa.id_procedimento)?;
            let codificacao =
                codificacao_da_tela(&mime).ok_or(ErroSobrestamento::CharsetNaoSuportado)?;
            let tela_servida = TelaServida {
                url: endereco.as_str(),
                html: &html,
                codificacao,
            };
            if let Some(vinc_nup) = vincular {
                let url_ajax = tela::url_consulta_destino(html.as_str())
                    .ok_or(ErroSobrestamento::ConsultaNaoDeclarada)?;
                let consulta = derivar_consulta_ajax(
                    &IDENTIFICAR,
                    &instalacao,
                    &tela_servida,
                    url_ajax,
                    &[("idProcedimento", vinc_nup.as_str())],
                )?;
                let resposta = rede.post(consulta, &cookie)?;
                if resposta.resposta.status_code == 302 {
                    return Err(ErroSobrestamento::TelaRedirecionada);
                }
                let xml = decodificar_resposta_xml(resposta.resposta)?;
                let destino = crate::processo_anexar::ler_destino(&xml)?;
                if destino.id == previa.id_procedimento {
                    return Err(ErroSobrestamento::VincularAoProprioProcesso);
                }
                previa.destino = Some(destino);
                previa.requisicoes = rede.feitas();
            }
            if !confirmar {
                return Ok(previa);
            }
            let (rdo, dest_nup, dest_tipo, dest_id) = match &previa.destino {
                Some(d) => ("V", d.nup.as_str(), d.tipo.as_str(), d.id.as_str()),
                None => ("S", "", "", ""),
            };
            let valores = [
                ("rdoSobrestar", rdo),
                ("txtProcedimentoDestino", dest_nup),
                ("txtIdentificacaoProcedimentoDestino", dest_tipo),
                ("hdnIdProcedimentoDestino", dest_id),
                ("txaMotivo", motivo.unwrap_or_default()),
            ];
            let submissao = derivar_submissao(
                &tela::OPERACAO,
                &instalacao,
                &tela_servida,
                Some(previa.unidade.as_str()),
                &valores,
            )?;
            // A submissão é consumida no POST único. Qualquer falha depois
            // do início do envio segue para a leitura de reconciliação.
            let mut enviado = false;
            let resposta = enviar_submissao_via(submissao, sessao.cookie, |s, c| {
                enviado = true;
                rede.post(s, c)
            });
            if !enviado {
                if let Err(e) = resposta {
                    return Err(ErroSobrestamento::Formulario(e));
                }
                return Err(ErroSobrestamento::NaoConfirmado);
            }
            // Um 302 esperado é evidência, nunca prova suficiente. 200,
            // 502 ou resposta perdida exigem a mesma verificação por leitura.
            matches!(
                resposta,
                Ok(RespostaDoEnvio::Redirecionamento(ref r))
                    if tela::redirecionamento_esperado(
                        r.localizacao(), r.url_do_envio(), &previa.id_procedimento,
                    )
            )
        }
        Acao::Retomar => {
            // A URL da função só existe na tela do nó. A primeira URL
            // da barra é GET de leitura, não a escrita.
            let (html, _) =
                obter_tela(&mut rede, &cookie, endereco.as_str()).map_err(mapear_tela)?;
            let url = ler_endereco_de_retomar(&instalacao, &html, &previa.id_procedimento)?;
            pela_funcao(
                &mut rede,
                &cookie,
                url.as_str(),
                FalhaDoEnvio::RedirecionamentoNaFuncao,
            )
            .is_none()
        }
    };
    let pedido = leitura(nup, unidade, false);
    let lida = match arvore {
        Some(arvore) if unidade.is_some() => reler_arvore_publicada_com_unidade(
            sessao,
            &pedido,
            indice,
            &mut rede,
            &arvore,
            &previa.id_procedimento,
        ),
        Some(arvore) => reler_arvore_publicada(
            sessao,
            &pedido,
            indice,
            &mut rede,
            &arvore,
            &previa.id_procedimento,
        ),
        None => Ok(None),
    }
    .map_err(ErroSobrestamento::NaoConfirmadoNaReleitura)?;
    let depois = match lida {
        Some(arvore) => arvore,
        None => {
            obter_processo(sessao, &pedido, indice, &mut rede)
                .map_err(ErroSobrestamento::NaoConfirmadoNaReleitura)?
                .arvore
        }
    }
    .aberto_em;
    // O estado posterior pode ter mudado por outro agente; resposta de
    // escrita recusada ou perdida não prova autoria, mesmo se coincidir.
    if !resposta_de_escrita_aceita {
        previa.requisicoes = rede.feitas();
        return Err(ErroSobrestamento::NaoConfirmado);
    }
    let mut aplicado = match (acao, depois) {
        (Acao::Sobrestar, AbertoEm::Sobrestado(unidades)) => {
            unidades.iter().any(|u| u.sigla == previa.unidade)
        }
        (Acao::Retomar, AbertoEm::Unidades(unidades)) => {
            unidades.iter().any(|u| u.sigla == previa.unidade)
        }
        (_, AbertoEm::NaoLido(_)) => return Err(ErroSobrestamento::NaoConfirmado),
        _ => false,
    };
    if aplicado
        && let Some(dest) = &previa.destino
        && let Ok((ctrl_html, _)) = obter_tela(&mut rede, &cookie, sessao.url_do_controle)
        && let Some(url_lista) = link_para_indice(&instalacao, sessao.url_do_controle, &ctrl_html)
    {
        let (lista_html, _) = obter_tela(&mut rede, &cookie, &url_lista).map_err(mapear_tela)?;
        match ler_vinculo_na_lista(&lista_html, &previa.unidade, &previa.id_procedimento) {
            Some(VinculoObservado::Encontrado(id_vinc)) => {
                aplicado = id_vinc.as_deref() == Some(dest.id.as_str());
            }
            Some(VinculoObservado::AusenteEmListaCompleta) => {
                aplicado = false;
            }
            Some(VinculoObservado::ListaParcial) | None => {}
        }
    }
    previa.requisicoes = rede.feitas();
    if !aplicado {
        return Err(ErroSobrestamento::EscritaNaoAplicada);
    }
    previa.estado = EstadoDaMudanca::Aplicada;
    Ok(previa)
}

fn mapear_tela(falha: FalhaDaTela) -> ErroSobrestamento {
    match falha {
        FalhaDaTela::Transporte(e) => ErroSobrestamento::TelaDaEscrita(e),
        FalhaDaTela::Redirecionada => ErroSobrestamento::TelaRedirecionada,
        FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
            ErroSobrestamento::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        }
    }
}
