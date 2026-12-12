//! Candidato privado GREEN #876: derivação pura do POST sintético.
//! Aplicar SOMENTE após RED causal e autorização, não compila isoladamente.
//! Requer cadastro-confirmacao.rs R446 e `EstadoDoProcesso::DestinoAcrescentadoAoBloco`.
use super::{
    ErroDestino,
    cadastro::{CadastroConfirmacao, ErroCadastro, UnidadeAtual},
};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    valor_da_lupa,
};
use crate::instalacao::Instalacao;

const ALTERAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::BlocoAssinaturaAlterar,
    formulario: "frmBlocoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarBloco"),
    campos_ocultos_exigidos: &["hdnIdBloco", "hdnIdUnidade", "hdnUnidades"],
    campos_ocultos_reescritos: &["hdnIdUnidade", "hdnUnidades"],
    campos_usuario: &[
        "txtUnidade",
        "txtDescricao",
        "txaDescricao",
        "selGrupoBloco",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DestinoAcrescentadoAoBloco,
    },
};

fn crlf(texto: &str) -> String {
    texto
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n")
}

/// Apenas no ramo de confirmação, após o gate de origem sintética e
/// leitura do detalhe completo. Estado e tela vêm da MESMA resposta GET.
/// O no-op já associado não chama esta função nem realiza POST.
pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    estado: &CadastroConfirmacao,
    novo: &UnidadeAtual,
) -> Result<SubmissaoDerivada, ErroDestino> {
    let destinos = estado.destinos.iter().chain(std::iter::once(novo));
    if destinos.clone().any(|d| {
        d.id.is_empty()
            || d.nome.is_empty()
            || d.id.contains(['¥', '±'])
            || d.nome.contains(['¥', '±'])
    }) || estado.destinos.iter().any(|d| d.id == novo.id)
    {
        return Err(ErroCadastro::Opcao.into());
    }
    let unidades = valor_da_lupa(destinos.map(|d| (d.id.as_str(), d.nome.as_str())));
    let descricao = crlf(&estado.descricao);
    let submissao = derivar_submissao(
        &ALTERAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtUnidade", ""),
            ("hdnIdUnidade", ""),
            (estado.campo_descricao, &descricao),
            ("selGrupoBloco", &estado.grupo),
            ("hdnUnidades", &unidades),
        ],
    )?;
    // O primitivo confere ação, instalação e hash; a identidade do bloco
    // pertence a esta operação. Não reconstruir nem registrar a URL.
    let (_, query) = submissao
        .url()
        .split_once('?')
        .ok_or(ErroCadastro::Identidade)?;
    let consulta = ConsultaDoControlador::ler(query).map_err(|_| ErroCadastro::Identidade)?;
    let id_no_action = match consulta.unico("id_bloco") {
        Ok(id) => id == numero,
        Err(_) => consulta.valores("id_bloco").next().is_none(),
    };
    if !id_no_action
        || consulta.acao_de_origem() != Ok(AcaoDoSei::BlocoAssinaturaAlterar.como_na_url())
    {
        return Err(ErroCadastro::Identidade.into());
    }
    let campos_enviados: Vec<&str> = submissao
        .nomes_dos_campos()
        .iter()
        .map(String::as_str)
        .collect();
    let obrigatorios = [
        "hdnIdBloco",
        "txtUnidade",
        "hdnIdUnidade",
        estado.campo_descricao,
        "selGrupoBloco",
        "hdnUnidades",
        "sbmAlterarBloco",
    ];
    if !obrigatorios
        .iter()
        .all(|esperado| campos_enviados.iter().filter(|&&c| c == *esperado).count() == 1)
    {
        return Err(ErroCadastro::Forma.into());
    }
    Ok(submissao)
}
