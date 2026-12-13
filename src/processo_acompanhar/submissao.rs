//! Derivação pura do POST de inclusão de Acompanhamento Especial (#254).
//! Não faz I/O: o formulário e a URL devem vir da MESMA resposta servida.
//! Caso do Todos `tests/test_processo_acompanhar_010.py` @323eb01.
use super::ErroAcompanhar;
use super::{escolher_grupo, grupos_do_cadastro};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    CampoDeTexto, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
};
use crate::instalacao::Instalacao;

/// Cadastro observado na `UnB`: botão de envio e oculto do processo originais.
/// O primitivo recusa action fora da instalação, hash inválido, botão ausente,
/// duplicidade de controles e campos não ofertados.
const INCLUIR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::AcompanhamentoCadastrar,
    formulario: "frmAcompanhamentoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarAcompanhamento"),
    campos_ocultos_exigidos: &["hdnIdProtocolo"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["selGrupoAcompanhamento", "txaObservacao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AcompanhamentoEspecial,
    },
};

/// Constrói exatamente UM POST, mantendo ocultos e botão do formulário,
/// grupo por nome exato e observação na codificação da tela. Não o envia.
pub(crate) fn derivar_inclusao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    id_procedimento: &str,
    unidade: &str,
    grupo: Option<&str>,
    observacao: CampoDeTexto<'_>,
) -> Result<SubmissaoDerivada, ErroAcompanhar> {
    let grupos = grupos_do_cadastro(tela.html, id_procedimento)?;
    let escolhido = escolher_grupo(&grupos, grupo)?;
    derivar_submissao(
        &INCLUIR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("selGrupoAcompanhamento", &escolhido.valor),
            ("txaObservacao", observacao.enviado()),
        ],
    )
    .map_err(ErroAcompanhar::Formulario)
}

/// Exclusão pelo `submit()` do formulário observado na lista. Sem botão.
const EXCLUIR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::AcompanhamentoExcluir,
    formulario: "frmGerenciarAcompanhamento",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AcompanhamentoEspecial,
    },
};

/// A action assinada e o alvo foram conferidos na mesma tela servida.
pub(crate) fn derivar_exclusao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    id_alvo: &str,
    action_observada: &str,
) -> Result<SubmissaoDerivada, ErroAcompanhar> {
    crate::formulario_web::derivar_submissao_com_action(
        &EXCLUIR,
        instalacao,
        tela,
        Some(unidade),
        &[("hdnInfraItemId", id_alvo)],
        Some(action_observada),
    )
    .map_err(ErroAcompanhar::Formulario)
}

const ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::AcompanhamentoAlterar,
    formulario: "frmAcompanhamentoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarAcompanhamento"),
    campos_ocultos_exigidos: &["hdnIdAcompanhamento", "hdnIdProtocolo"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["selGrupoAcompanhamento", "txaObservacao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AcompanhamentoEspecial,
    },
};

/// Constrói exatamente UM POST de alteração mantendo `hdnIdAcompanhamento` e `hdnIdProtocolo`.
pub(crate) fn derivar_alteracao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    id_procedimento: &str,
    id_acompanhamento: &str,
    unidade: &str,
    grupo: Option<&str>,
    observacao: CampoDeTexto<'_>,
) -> Result<SubmissaoDerivada, ErroAcompanhar> {
    let (grupos, _) =
        super::dados_do_cadastro_alterar(tela.html, id_procedimento, id_acompanhamento)?;
    let escolhido = escolher_grupo(&grupos, grupo)?;
    derivar_submissao(
        &ALTERAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("selGrupoAcompanhamento", &escolhido.valor),
            ("txaObservacao", observacao.enviado()),
        ],
    )
    .map_err(ErroAcompanhar::Formulario)
}
