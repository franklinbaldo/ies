//! Candidato privado GREEN #876: derivação pura do POST sintético.
//! Aplicar SOMENTE após RED causal e autorização, não compila isoladamente.
//! Requer cadastro-confirmacao.rs R446 e `EstadoDoProcesso::DestinoAcrescentadoAoBloco`.
use super::{
    ErroDestino,
    cadastro::{CadastroConfirmacao, ErroCadastro},
};
use crate::bloco::TipoBloco;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    valor_da_lupa,
};
use crate::instalacao::Instalacao;

const fn operacao(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao_alterar(),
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
    }
}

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
    tipo: TipoBloco,
    esperado: &CadastroConfirmacao,
) -> Result<SubmissaoDerivada, ErroDestino> {
    if esperado.destinos.iter().any(|d| {
        d.id.is_empty()
            || d.nome.is_empty()
            || d.id.contains(['¥', '±'])
            || d.nome.contains(['¥', '±'])
    }) {
        return Err(ErroCadastro::Opcao.into());
    }
    let mut ids = std::collections::HashSet::new();
    if esperado.destinos.iter().any(|d| !ids.insert(d.id.as_str())) {
        return Err(ErroCadastro::Opcao.into());
    }
    let unidades = if esperado.destinos.is_empty() {
        String::new()
    } else {
        valor_da_lupa(
            esperado
                .destinos
                .iter()
                .map(|d| (d.id.as_str(), d.nome.as_str())),
        )
    };
    let descricao = crlf(&esperado.descricao);
    let op = operacao(tipo);
    let submissao = derivar_submissao(
        &op,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtUnidade", ""),
            ("hdnIdUnidade", ""),
            (esperado.campo_descricao, &descricao),
            ("selGrupoBloco", &esperado.grupo),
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
    if !id_no_action || consulta.acao_de_origem() != Ok(tipo.acao_alterar().como_na_url()) {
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
        esperado.campo_descricao,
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
