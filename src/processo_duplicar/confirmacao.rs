//! Envio seletivo e leitura independente do processo criado.
use super::{Documento, aceite, conferir_formulario};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use anyhow::{Context, ensure};

const SELECAO: &str = "hdnInfraItensSelecionados";
const FLAG: &str = "hdnFlagDuplicarProcesso";
const FORMULARIO: &str = "frmProcedimentoDuplicar";

const DUPLICAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoDuplicar,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdProtocolo",
        "hdnIdInteressado",
        FLAG,
        "hdnInfraNroItens",
        "hdnInfraItemId",
        "hdnInfraItens",
        "hdnInfraItensHash",
        SELECAO,
        "hdnInfraSelecoes",
    ],
    campos_ocultos_reescritos: &[FLAG, SELECAO],
    campos_usuario: &["txtInteressado", "chkInfraItem*"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::ProcessoCriadoNaUnidade,
    },
};

fn controle<'a>(form: Elemento<'a>, nome: &str) -> anyhow::Result<Elemento<'a>> {
    let mut encontrados = form
        .descendentes()
        .filter(|e| e.atributo("name") == Some(nome));
    let encontrado = encontrados.next().context("ControleDeDuplicacaoAusente")?;
    ensure!(
        encontrado.nome() == "input" && encontrados.next().is_none(),
        "ControleDeDuplicacaoAmbiguo"
    );
    Ok(encontrado)
}

pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    id: &str,
    escolhido: &Documento,
    unidade: Option<&str>,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    ensure!(
        controle(form, "hdnIdProtocolo")?.atributo("value") == Some(id)
            && controle(form, "hdnIdInteressado")?.atributo("value") == Some("")
            && controle(form, "txtInteressado")?
                .atributo("value")
                .unwrap_or("")
                .is_empty(),
        "FormularioDeDuplicacaoDivergente"
    );
    let mut botoes = form.com_id("btnDuplicarProcesso");
    let botao = botoes.next().context("BotaoDeDuplicacaoAusente")?;
    ensure!(
        botoes.next().is_none()
            && botao
                .atributo("onclick")
                .is_some_and(|js| js.trim().trim_end_matches(';') == "duplicar()"),
        "EnvioDeDuplicacaoDesconhecido"
    );
    Ok(derivar_submissao(
        &DUPLICAR,
        instalacao,
        tela,
        unidade,
        &[
            ("txtInteressado", ""),
            (FLAG, "1"),
            (SELECAO, escolhido.id.as_str()),
            (escolhido.campo.as_str(), escolhido.id.as_str()),
        ],
    )?)
}

pub(super) fn aceitar(
    instalacao: &Instalacao,
    resposta: &HtmlServido,
    id: &str,
    escolhido: &Documento,
) -> anyhow::Result<aceite::Destino> {
    conferir_formulario(instalacao, resposta, id, escolhido)?;
    let dom = arvore(resposta);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let selecao = controle(form, SELECAO)?.atributo("value");
    let mut marcados = form.elementos("input").filter(|e| {
        e.atributo("type") == Some("checkbox")
            && e.atributo("name")
                .is_some_and(|nome| nome.starts_with("chkInfraItem"))
            && e.presente("checked")
            && !e.presente("disabled")
    });
    let marcado = marcados.next().context("DuplicacaoSemSelecaoNoAceite")?;
    ensure!(
        selecao == Some(escolhido.id.as_str())
            && marcado.atributo("name") == Some(escolhido.campo.as_str())
            && marcado.atributo("value") == Some(escolhido.id.as_str())
            && marcados.next().is_none(),
        "DuplicacaoComSelecaoDivergente"
    );
    aceite::destino(instalacao, resposta, id)
}

pub(super) struct ProcessoDuplicado {
    pub(super) nup: String,
    pub(super) id: String,
    pub(super) numero_da_copia: String,
    pub(super) id_da_copia: String,
}

pub(super) fn conferir_copia(
    html: &HtmlServido,
    id: &str,
    nup_origem: &str,
    oferta: &[Documento],
    escolhido: &Documento,
) -> anyhow::Result<ProcessoDuplicado> {
    let nup = nup_declarado_na_arvore(html.as_str()).context("NupDaDuplicacaoAusente")?;
    ensure!(nup != nup_origem, "DuplicacaoRetornouOrigem");
    let arvore = ler_arvore(html.as_str(), &nup, id)?;
    ensure!(
        arvore
            .pastas
            .iter()
            .all(|pasta| pasta.verificacao.is_some()),
        "ArvoreDaDuplicacaoParcial"
    );
    let [copia] = arvore.documentos.as_slice() else {
        anyhow::bail!("QuantidadeDeDocumentosDaDuplicacaoDivergente");
    };
    let numero = copia
        .numero_sei
        .as_deref()
        .context("NumeroDaCopiaAusente")?;
    let sufixo = format!("({numero})");
    let rotulo = copia
        .rotulo
        .strip_suffix(&sufixo)
        .or_else(|| copia.rotulo.strip_suffix(numero))
        .unwrap_or(&copia.rotulo)
        .trim();
    ensure!(
        rotulo == escolhido.nome
            && oferta
                .iter()
                .all(|doc| doc.numero != numero && doc.id != copia.id),
        "DocumentoDaDuplicacaoDivergente"
    );
    Ok(ProcessoDuplicado {
        nup,
        id: id.to_owned(),
        numero_da_copia: numero.to_owned(),
        id_da_copia: copia.id.clone(),
    })
}

#[cfg(test)]
mod acervo;
