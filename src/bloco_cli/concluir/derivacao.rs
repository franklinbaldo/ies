//! Candidato #876: derivação da escrita individual em lista sintética.
//! Base #958@51a7a9ba. Requer variantes BlocoAssinaturaConcluirSintetico
//! e BlocoConcluido nos enums existentes. Não é replay do POST original.
//! Chamador confere unidade, alvo, oferta individual e action literal servida.
//! Não passar URL de listagem, URL reconstruída ou action de fonte histórica.
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao_com_action,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaConcluirSintetico;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmBlocoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[
        "txtPalavrasPesquisaBloco",
        "selGrupoBloco",
        "selUnidadeGeradora",
        "chkSinEstadoGerado",
        "chkSinEstadoDisponibilizado",
        "chkSinEstadoRecebido",
        "chkSinEstadoRetornado",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::BlocoConcluido,
    },
};

/// Fatia sintética: perfil inicial padrão, sem seleção coletiva.
/// O receptor sintético deve interpretar apenas a identidade singular.
/// A lista real não é enviada por este candidato.
pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    action_observada: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        instalacao.host() == "sei.test"
            && tela
                .url
                .starts_with("https://sei.test/sei/controlador.php?")
            && !numero.is_empty()
            && numero.bytes().all(|b| b.is_ascii_digit()),
        FalhaLeitura::NaoConfirmado
    );
    // Aproveitar a guarda do perfil padrão existente; não introduzir
    // requisito de lista integral para confirmação positiva posterior.
    anyhow::ensure!(
        crate::bloco::escopo_criacao(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    for nome in ["hdnInfraItemId", "hdnInfraItensSelecionados"] {
        let mut nos = form
            .descendentes()
            .filter(|n| n.atributo("name") == Some(nome));
        let no = nos.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(
            nos.next().is_none()
                && no.nome() == "input"
                && no.atributo("type") == Some("hidden")
                && !no.presente("disabled")
                && no.atributo("value") == Some(""),
            FalhaLeitura::NaoConfirmado
        );
    }
    anyhow::ensure!(
        !form.descendentes().any(|n| n
            .atributo("name")
            .is_some_and(|v| v.starts_with("chkInfraItem"))
            && n.presente("checked")),
        FalhaLeitura::NaoConfirmado
    );
    let s = derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("hdnInfraItemId", numero),
            ("txtPalavrasPesquisaBloco", ""),
            ("selGrupoBloco", ""),
            ("selUnidadeGeradora", ""),
            ("chkSinEstadoGerado", "on"),
            ("chkSinEstadoDisponibilizado", "on"),
            ("chkSinEstadoRecebido", "on"),
            ("chkSinEstadoRetornado", "on"),
        ],
        Some(action_observada),
    )?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        q.sem_chaves_repetidas()
            && q.acao_de_origem() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .filter(|n| n.as_str() == "hdnInfraItemId")
                .count()
                == 1
            && !s
                .nomes_dos_campos()
                .iter()
                .any(|n| n == "sbmPesquisar" || n.starts_with("chkInfraItem")),
        FalhaLeitura::NaoConfirmado
    );
    Ok(s)
}
