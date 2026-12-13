//! WIP #876, base #958@51a7a9ba. Abrir Concluído no filtro padrão.
//! Forma observada em Todos menu_blocos.html (8c1195a4); POST não capturado.
//! Chamador: somente quando releitura fresca não mostra alvo; sem restaurar filtro.
use super::FalhaLeitura;
use crate::bloco::{self, TipoBloco};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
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
const fn operacao_filtrar(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao(),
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
    }
}

pub(in crate::bloco_cli) fn derivar_filtro_tipado(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    tipo: TipoBloco,
    unidade: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    // Escopo limitado ao perfil padrão já reconhecido pelo IES. Não
    // limpar filtros personalizados implicitamente nem inventar opções.
    anyhow::ensure!(
        bloco::escopo_criacao(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    derivar_estados(instalacao, tela, tipo, unidade, true)
}

pub(in crate::bloco_cli) fn derivar_restauracao_padrao_tipada(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    tipo: TipoBloco,
    unidade: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        bloco::escopo_lista_assinatura(tela.html, true),
        FalhaLeitura::NaoConfirmado
    );
    derivar_estados(instalacao, tela, tipo, unidade, false)
}

pub(in crate::bloco_cli) fn derivar_estados_ativos_tipado(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    tipo: TipoBloco,
    unidade: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        escopo_sem_filtros_extras(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    derivar_estados(instalacao, tela, tipo, unidade, false)
}

fn escopo_sem_filtros_extras(html: &crate::tela_html::HtmlServido) -> bool {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmBlocoLista");
    let Some(form) = forms.next() else {
        return false;
    };
    if form.nome() != "form" || forms.next().is_some() {
        return false;
    }
    let controle = |nome: &str| {
        let mut nos = form
            .descendentes()
            .filter(|no| no.atributo("name") == Some(nome));
        let no = nos.next()?;
        (nos.next().is_none() && !no.presente("disabled")).then_some(no)
    };
    let select_vazio = |nome: &str| {
        controle(nome).is_some_and(|no| {
            if no.nome() != "select" || no.presente("multiple") {
                return false;
            }
            let mut selecionadas = no.elementos("option").filter(|o| o.presente("selected"));
            selecionadas
                .next()
                .is_some_and(|o| o.atributo("value") == Some("") && !o.presente("disabled"))
                && selecionadas.next().is_none()
        })
    };
    let valor = |nome: &str, esperado: &str| {
        controle(nome).is_some_and(|no| {
            no.nome() == "input"
                && no.atributo("type") != Some("checkbox")
                && no.atributo("value") == Some(esperado)
        })
    };
    select_vazio("selGrupoBloco")
        && select_vazio("selUnidadeGeradora")
        && valor("txtPalavrasPesquisaBloco", "")
        && valor("hdnMeusBlocos", "T")
        && [
            ("chkSinPrioridade", false),
            ("chkSinRevisao", false),
            ("chkSinComentario", false),
            ("chkSinEstadoDisponibilizado", false),
            ("chkSinEstadoConcluido", false),
        ]
        .into_iter()
        .all(|(nome, marcado)| {
            controle(nome).is_some_and(|no| {
                no.nome() == "input"
                    && no.atributo("type") == Some("checkbox")
                    && no.presente("checked") == marcado
            })
        })
}

fn derivar_estados(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    tipo: TipoBloco,
    unidade: &str,
    incluir_concluido: bool,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let filtrar = operacao_filtrar(tipo);
    let form = crate::formulario_web::localizar_formulario(&dom, filtrar.formulario)?;
    let mut campos = vec![
        ("txtPalavrasPesquisaBloco", ""),
        ("selGrupoBloco", ""),
        ("selUnidadeGeradora", ""),
        ("hdnInfraPaginaAtual", "0"),
    ];
    for nome in ESTADOS {
        if !incluir_concluido && nome == "chkSinEstadoConcluido" {
            continue;
        }
        let no = form
            .descendentes()
            .find(|no| no.atributo("name") == Some(nome))
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        // HTML: checkbox sem atributo value envia o valor padrão "on".
        campos.push((nome, no.atributo("value").unwrap_or("on")));
    }
    Ok(derivar_submissao(
        &filtrar,
        instalacao,
        tela,
        Some(unidade),
        &campos,
    )?)
}
