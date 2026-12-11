//! A retirada confirmada consome um POST e exige releitura independente.
use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{FalhaNaTentativa, tentar_submissao_via};

/// Depois do único POST, comprovar a perda exclusiva da linha escolhida.
/// Resposta do POST ou releitura insuficiente devolvem escrita não confirmada (saída 1).
#[allow(clippy::too_many_arguments)] // Contexto exato da mesma leitura e submissão.
pub(super) fn confirmar_remocao<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    id: &str,
    link: &str,
    cookie: &str,
    antes: &[Acompanhamento],
    mut plano: Previa,
    submissao: SubmissaoDerivada,
    unidade_id: Option<&str>,
) -> Result<Previa, ErroAcompanhar> {
    let resposta = tentar_submissao_via(submissao, sessao.cookie, |formulario, cookie| {
        rede.post(formulario, cookie)
    });
    let aceite = match &resposta {
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => {
            return Err(ErroAcompanhar::Formulario(erro.clone()));
        }
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
            return Err(ErroAcompanhar::Formulario(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
                    mensagem.clone(),
                ),
            ));
        }
        Ok(RespostaDoEnvio::Redirecionamento(redirecionamento)) => redirecionamento
            .localizacao()
            .and_then(|local| {
                crate::formulario_web::consulta_do_controlador(
                    local,
                    redirecionamento.url_do_envio(),
                )
            })
            .is_some_and(|consulta| {
                let destino = format!("controlador.php?{consulta}");
                crate::arvore_processo::conferir_endereco_relativo(
                    instalacao,
                    &destino,
                    AcaoDoSei::AcompanhamentoGerenciar,
                    id,
                )
                .is_ok()
                    && unidade_id.is_none_or(|unidade| {
                        crate::consulta_do_controlador::id_decimal(&destino, "infra_unidade_atual")
                            .ok()
                            == Some(unidade)
                    })
            }),
        Ok(RespostaDoEnvio::Html(_)) | Err(FalhaNaTentativa::AposChamarTransporte(_)) => false,
    };
    // A releitura é obrigatória mesmo que o POST tenha falhado; não repetir a escrita.
    let resposta = rede
        .get_sem_seguir(link, cookie)
        .map_err(ErroAcompanhar::ReleituraFalhou)?;
    let depois = if resposta.resposta.status_code == 302 {
        // Quando havia apenas uma linha, o SEI redireciona acompanhamento_gerenciar
        // ao cadastro vazio; seguimos somente quando antes.len() == 1 e conferimos
        // o destino assinado e o formulário vazio do mesmo processo.
        if antes.len() != 1 {
            return Err(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado);
        }
        let url_cadastro =
            redirecionamento_do_gerenciar(instalacao, resposta.localizacao.as_deref(), link, id)?;
        if unidade_id.is_some_and(|esperada| {
            crate::consulta_do_controlador::id_decimal(&url_cadastro, "infra_unidade_atual").ok()
                != Some(esperada)
        }) {
            return Err(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado);
        }
        let (html_cadastro, _) = html_da_tela(rede, cookie, &url_cadastro).map_err(|erro| {
            if let ErroAcompanhar::Transporte(t) = erro {
                ErroAcompanhar::ReleituraFalhou(t)
            } else {
                erro
            }
        })?;
        grupos_do_cadastro(&html_cadastro, id)?;
        Vec::new()
    } else {
        let html =
            decodificar_resposta(resposta.resposta).map_err(ErroAcompanhar::ReleituraFalhou)?;
        if unidade_id
            .is_some_and(|unidade| !super::formulario_do_gerenciador_confere(&html, id, unidade))
        {
            return Err(ErroAcompanhar::AcompanhamentoNaoConfirmado);
        }
        acompanhamentos_da_lista(&html)?
    };
    let confirmado = aceite
        && super::super::conferir_remocao(
            antes,
            &depois,
            plano.id_de_remocao.as_deref().unwrap_or_default(),
        )
        .is_ok();
    if !confirmado {
        return Err(ErroAcompanhar::AcompanhamentoNaoConfirmado);
    }
    plano.estado = EstadoDoAcompanhamento::Removido;
    plano.requisicoes = rede.feitas();
    Ok(plano)
}
