//! Remover relacionamento: action servida no handler, POST único e releitura.
//! A remoção não é inferida do HTML devolvido pelo POST nem só do estado final.
use super::{FalhaRelacionar, tela};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::formulario_web::{
    CampoDeTexto, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    FalhaNaTentativa, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida,
    consulta_do_controlador, derivar_submissao, derivar_submissao_com_action, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso};
use crate::visao_do_controle::EnvioDoControle as _;

const REMOVER: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoExcluirRelacionamento,
    formulario: "frmProcedimentoListarRelacionamentos",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::RelacionamentosDoProcesso,
    },
};

const ADICIONAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoRelacionar,
    formulario: "frmProcedimentoListarRelacionamentos",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAdicionar"),
    campos_ocultos_exigidos: &["hdnIdProtocolo"],
    campos_ocultos_reescritos: &["hdnIdProtocolo"],
    campos_usuario: &["txtProtocolo", "txtIdentificacaoProtocolo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::RelacionamentosDoProcesso,
    },
};

/// A action do script precisa identificar o processo que abriu a tela.
pub(super) fn action_do_processo(url: &str, id: &str) -> bool {
    let Some(query) = url.strip_prefix("controlador.php?") else {
        return false;
    };
    ConsultaDoControlador::ler(query).is_ok_and(|query| query.unico("id_procedimento") == Ok(id))
}

/// O `id_procedimento` da tela de origem: uma vez só na consulta da URL servida.
fn id_da_origem(url: &str) -> Result<&str, FalhaRelacionar> {
    let Some((_, consulta)) = url.split_once('?') else {
        return Err(FalhaRelacionar::IdDaOrigemNaActionAusente);
    };
    let consulta =
        ConsultaDoControlador::ler(consulta).map_err(FalhaRelacionar::ConsultaDaOrigemIlegivel)?;
    consulta
        .unico("id_procedimento")
        .map_err(FalhaRelacionar::IdDaOrigemIlegivel)
}

fn falha_da_tentativa(falha: FalhaNaTentativa) -> FalhaRelacionar {
    match falha {
        FalhaNaTentativa::AntesDoTransporte(erro) => FalhaRelacionar::ConsultaDerivacao(erro),
        FalhaNaTentativa::RecusaExplicitaDoSei(mensagem) => FalhaRelacionar::RecusadoPeloSei(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
        ),
        FalhaNaTentativa::AposChamarTransporte(erro) => FalhaRelacionar::NaoConfirmado(Some(erro)),
    }
}

/// O 302 de aceite volta à tela; resultado=1 e ação únicos.
pub(crate) fn aceite_da_remocao(localizacao: &str, url_post: &str, id: &str) -> bool {
    let Some(query) = consulta_do_controlador(localizacao, url_post) else {
        return false;
    };
    let Ok(query) = ConsultaDoControlador::ler(query) else {
        return false;
    };
    let ids: Vec<_> = query.valores("id_procedimento").collect();
    query.acao() == Ok(AcaoDoSei::ProcedimentoRelacionar.como_na_url())
        && query.unico("resultado") == Ok("1")
        && (ids.is_empty() || ids == [id])
}

/// O sucesso requer duas provas: POST com 302 de aceite e GET novo sem vínculo.
/// Mesmo que a GET já não mostre o vínculo, falha/recusa do POST jamais vira 0.
pub(super) fn remover<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    cookie: &str,
    servida: &TelaServida<'_>,
    id_alvo: &str,
    relacionados_antes: &[tela::Relacionamento],
    rede: &mut Contador<'_, V>,
) -> Result<(), FalhaRelacionar> {
    let alvo = relacionados_antes
        .iter()
        .find(|relacao| relacao.id == id_alvo)
        .ok_or(FalhaRelacionar::DestinoARemoverSemIdentificador)?;
    let url_exclusao = tela::url_exclusao(servida.html)
        .ok_or(FalhaRelacionar::AcaoExcluirRelacionamentoNaoDeclarada)?;
    // A action deve pertencer ao mesmo processo de origem, não a outro.
    let id_origem = id_da_origem(servida.url)?;
    if !action_do_processo(&url_exclusao, id_origem) {
        return Err(FalhaRelacionar::ActionDeRemocaoDeOutroProcesso);
    }
    let submissao = derivar_submissao_com_action(
        &REMOVER,
        instalacao,
        servida,
        None,
        &[("hdnInfraItemId", id_alvo)],
        Some(&url_exclusao),
    )
    .map_err(FalhaRelacionar::ConsultaDerivacao)?;
    let resposta = tentar_submissao_via(submissao, sessao.cookie, |post, c| rede.post(post, c))
        .map_err(falha_da_tentativa)?;
    match resposta {
        RespostaDoEnvio::Redirecionamento(redir)
            if redir
                .localizacao()
                .is_some_and(|loc| aceite_da_remocao(loc, redir.url_do_envio(), id_origem)) => {}
        RespostaDoEnvio::Html(_) | RespostaDoEnvio::Redirecionamento(_) => {
            return Err(FalhaRelacionar::NaoConfirmado(None));
        }
    }
    let (nova_tela, _) =
        obter_tela(rede, cookie, servida.url).map_err(FalhaRelacionar::NaoConfirmadoNaReleitura)?;
    let linhas = tela::ler_linhas(&nova_tela)
        .map_err(FalhaRelacionar::NaoConfirmadoNaTelaDeRelacionamentos)?;
    // Um id removido não prova a remoção do NUP: a relação pode ter
    // reaparecido sob outro id, ou outra relação pode ter sido perdida.
    let destino_permanece = linhas
        .iter()
        .any(|linha| linha.id == id_alvo || super::mesmo_protocolo(&linha.nup, &alvo.nup));
    let outras_preservadas = relacionados_antes
        .iter()
        .filter(|relacao| relacao.id != id_alvo)
        .all(|relacao| {
            linhas.iter().any(|linha| {
                linha.id == relacao.id && super::mesmo_protocolo(&linha.nup, &relacao.nup)
            })
        });
    if destino_permanece || !outras_preservadas {
        return Err(FalhaRelacionar::NaoConfirmado(None));
    }
    Ok(())
}

/**
 * A tela PEN1 publica `sbmAdicionar`, `txtProtocolo`,
 * `txtIdentificacaoProtocolo` e `hdnIdProtocolo` (Todos @323eb01).
 * Um POST, aceite 302 explícito, releitura independente. Sem retry.
 */
pub(super) fn adicionar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    cookie: &str,
    servida: &TelaServida<'_>,
    destino: &tela::DestinoConsultado,
    relacionados_antes: &[tela::Relacionamento],
    rede: &mut Contador<'_, V>,
) -> Result<(), FalhaRelacionar> {
    let submissao = derivar_submissao(
        &ADICIONAR,
        instalacao,
        servida,
        None,
        &[
            ("txtProtocolo", &destino.nup),
            (
                "txtIdentificacaoProtocolo",
                CampoDeTexto::de(destino.tipo.as_deref()).enviado(),
            ),
            ("hdnIdProtocolo", &destino.id),
        ],
    )
    .map_err(FalhaRelacionar::ConsultaDerivacao)?;
    let id_origem = id_da_origem(servida.url)?;
    if id_decimal(submissao.url(), "id_procedimento") != Ok(id_origem) {
        return Err(FalhaRelacionar::ActionDeInclusaoDeOutroProcesso);
    }
    let resposta = tentar_submissao_via(submissao, sessao.cookie, |post, c| rede.post(post, c))
        .map_err(falha_da_tentativa)?;
    match resposta {
        // O mesmo marcador de retorno observado na tela de relacionamento:
        // ação única, resultado=1 e, quando presente, origem identificada.
        RespostaDoEnvio::Redirecionamento(redir)
            if redir
                .localizacao()
                .is_some_and(|loc| aceite_da_remocao(loc, redir.url_do_envio(), id_origem)) => {}
        RespostaDoEnvio::Html(_) | RespostaDoEnvio::Redirecionamento(_) => {
            return Err(FalhaRelacionar::NaoConfirmado(None));
        }
    }
    let (nova_tela, _) =
        obter_tela(rede, cookie, servida.url).map_err(FalhaRelacionar::NaoConfirmadoNaReleitura)?;
    let linhas = tela::ler_linhas(&nova_tela)
        .map_err(FalhaRelacionar::NaoConfirmadoNaTelaDeRelacionamentos)?;
    let destino_confirmado = linhas
        .iter()
        .any(|linha| linha.id == destino.id && super::mesmo_protocolo(&linha.nup, &destino.nup));
    let anteriores_preservados = relacionados_antes.iter().all(|anterior| {
        linhas.iter().any(|atual| {
            atual.id == anterior.id && super::mesmo_protocolo(&atual.nup, &anterior.nup)
        })
    });
    if !destino_confirmado || !anteriores_preservados {
        return Err(FalhaRelacionar::NaoConfirmado(None));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origem_repetida_ou_com_par_sem_igual_recusa_com_a_causa() {
        assert!(matches!(
            id_da_origem(
                "https://h/sei/controlador.php?acao=x&id_procedimento=1&id_procedimento=2"
            ),
            Err(FalhaRelacionar::IdDaOrigemIlegivel(
                crate::consulta_do_controlador::ErroParametroDaUrl::ParametroRepetido(
                    "id_procedimento"
                )
            ))
        ));
        assert!(matches!(
            id_da_origem("https://h/sei/controlador.php?acao=x&lixo&id_procedimento=1"),
            Err(FalhaRelacionar::ConsultaDaOrigemIlegivel(
                crate::consulta_do_controlador::ErroConsultaDoControlador::ParSemIgual
            ))
        ));
        assert!(matches!(
            id_da_origem("https://h/sei/controlador.php"),
            Err(FalhaRelacionar::IdDaOrigemNaActionAusente)
        ));
        assert_eq!(
            id_da_origem("https://h/sei/controlador.php?acao=x&id_procedimento=1").ok(),
            Some("1")
        );
    }

    #[test]
    fn aceite_precisa_da_acao_e_resultado_uma_vez() {
        let url = "https://sei.exemplo.gov.br/sei/controlador.php?acao=procedimento_excluir_relacionamento";
        assert!(aceite_da_remocao(
            "controlador.php?acao=procedimento_relacionar&resultado=1",
            url,
            "10"
        ));
        assert!(!aceite_da_remocao(
            "controlador.php?acao=procedimento_relacionar&resultado=0",
            url,
            "10"
        ));
        assert!(!aceite_da_remocao(
            "controlador.php?acao=procedimento_relacionar&resultado=1&resultado=1",
            url,
            "10"
        ));
        assert!(!aceite_da_remocao(
            "https://host-estranho.example/controlador.php?acao=procedimento_relacionar&resultado=1",
            url,
            "10"
        ));
    }
}
