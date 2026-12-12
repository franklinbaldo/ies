//! WIP #876, base #958@51a7a9ba. Abrir Concluído no filtro padrão.
//! Forma observada em Todos menu_blocos.html (8c1195a4); POST não capturado.
//! Chamador: somente quando releitura fresca não mostra alvo; sem restaurar filtro.
use super::FalhaLeitura;
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;

const ESTADOS: [&str; 5] = [
    "chkSinEstadoGerado",
    "chkSinEstadoDisponibilizado",
    "chkSinEstadoRecebido",
    "chkSinEstadoRetornado",
    "chkSinEstadoConcluido",
];
const FILTRAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::BlocoAssinaturaListar,
    formulario: "frmBlocoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnMeusBlocos", "hdnInfraPaginaAtual"],
    campos_ocultos_reescritos: &["hdnInfraPaginaAtual"],
    campos_usuario: &[
        "txtPalavrasPesquisaBloco",
        "selGrupoBloco",
        "selUnidadeGeradora",
        "chkSinEstadoGerado",
        "chkSinEstadoDisponibilizado",
        "chkSinEstadoRecebido",
        "chkSinEstadoRetornado",
        "chkSinEstadoConcluido",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

pub(in crate::bloco_cli) fn derivar_filtro(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    // Escopo limitado ao perfil padrão já reconhecido pelo IES. Não
    // limpar filtros personalizados implicitamente nem inventar opções.
    anyhow::ensure!(
        bloco::escopo_criacao(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, FILTRAR.formulario)?;
    let mut campos = vec![
        ("txtPalavrasPesquisaBloco", ""),
        ("selGrupoBloco", ""),
        ("selUnidadeGeradora", ""),
        ("hdnInfraPaginaAtual", "0"),
    ];
    for nome in ESTADOS {
        let no = form
            .descendentes()
            .find(|no| no.atributo("name") == Some(nome))
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        // HTML: checkbox sem atributo value envia o valor padrão "on".
        campos.push((nome, no.atributo("value").unwrap_or("on")));
    }
    Ok(derivar_submissao(
        &FILTRAR,
        instalacao,
        tela,
        Some(unidade),
        &campos,
    )?)
}

pub(in crate::bloco_cli) fn derivar_filtro_padrao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        bloco::escopo_lista_assinatura(tela.html, true),
        FalhaLeitura::NaoConfirmado
    );
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, FILTRAR.formulario)?;
    let mut campos = vec![
        ("txtPalavrasPesquisaBloco", ""),
        ("selGrupoBloco", ""),
        ("selUnidadeGeradora", ""),
        ("hdnInfraPaginaAtual", "0"),
    ];
    for nome in &ESTADOS[..4] {
        let no = form
            .descendentes()
            .find(|no| no.atributo("name") == Some(nome))
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        campos.push((nome, no.atributo("value").unwrap_or("on")));
    }
    Ok(derivar_submissao(
        &FILTRAR,
        instalacao,
        tela,
        Some(unidade),
        &campos,
    )?)
}

pub(in crate::bloco_cli) fn restaurar_se_real<V: super::super::EnvioDoControle>(
    abertura: &mut super::super::abertura::Abertura<'_, '_, V>,
    instalacao: &Instalacao,
    url: &str,
    html: &crate::tela_html::HtmlServido,
    unidade: &str,
) -> anyhow::Result<()> {
    if super::super::oferta_lista::eh_sintetica(abertura.sessao.origem()) {
        return Ok(());
    }
    let restaurar = derivar_filtro_padrao(
        instalacao,
        &TelaServida {
            url,
            html,
            codificacao: crate::formulario_web::CodificacaoDaTela::Iso88591,
        },
        unidade,
    )?;
    let RespostaDoEnvio::Html(_) = crate::formulario_web::enviar_submissao_via(
        restaurar,
        abertura.sessao.cookie(),
        |s, c| abertura.envio.post(s, c),
    )?
    else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    Ok(())
}
