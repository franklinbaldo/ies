//! Cadastro de documentos internos em vários processos.
use super::caixa::Alvo;
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    localizar_formulario, valor_da_lupa,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, arvore};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

const INCLUIR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerarMultiplo,
    formulario: "frmDocumentoGeracaoMultiplo",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmGerar"),
    campos_ocultos_exigidos: &["hdnProcedimentos"],
    campos_ocultos_reescritos: &["hdnProcedimentos"],
    campos_usuario: &[
        "selSerie",
        "rdoTextoInicial",
        "txtProtocoloDocumentoTextoBase",
        "rdoNivelAcesso",
        "selBloco",
        "selHipoteseLegal",
        "selGrauSigilo",
        "txtTextoPadrao",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

fn opcoes<'a>(form: Elemento<'a>, nome: &str) -> Result<Vec<(&'a str, String)>> {
    let mut opcoes = form
        .elementos("select")
        .filter(|n| n.atributo("name") == Some(nome));
    let seletor = opcoes.next().context("Seletor não publicado no cadastro")?;
    ensure!(
        opcoes.next().is_none() && !seletor.presente("disabled"),
        "Seletor indisponível ou ambíguo"
    );
    Ok(seletor
        .elementos("option")
        .filter_map(|n| {
            (!n.presente("disabled"))
                .then(|| n.atributo("value"))
                .flatten()
                .map(|id| {
                    (
                        id,
                        n.texto().split_whitespace().collect::<Vec<_>>().join(" "),
                    )
                })
        })
        .collect())
}

fn radio(form: Elemento<'_>, nome: &str, valor: &str) -> bool {
    form.elementos("input")
        .filter(|n| {
            n.atributo("type") == Some("radio")
                && n.atributo("name") == Some(nome)
                && n.atributo("value") == Some(valor)
                && !n.presente("disabled")
        })
        .count()
        == 1
}

pub(super) fn gerar(
    inst: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    alvos: &[Alvo],
    tipo: &str,
    modelo: &crate::documento::NumeroDocumento,
) -> Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, INCLUIR.formulario)?;
    let processos = opcoes(form, "selProcedimentos")?;
    let ids: BTreeSet<_> = processos.iter().map(|(id, _)| *id).collect();
    let pedidos: BTreeSet<_> = alvos.iter().map(|a| a.id.as_str()).collect();
    ensure!(
        processos.len() == alvos.len()
            && ids == pedidos
            && processos
                .iter()
                .all(|(_, nome)| !nome.is_empty() && !nome.contains(['±', '¥'])),
        "O cadastro não publicou exatamente os processos selecionados"
    );
    let procedimentos = valor_da_lupa(processos.iter().map(|(id, nome)| (*id, nome.as_str())));
    let tipos = opcoes(form, "selSerie")?;
    let tipos: Vec<_> = tipos
        .iter()
        .filter(|(id, nome)| {
            !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && nome == tipo
        })
        .collect();
    let [(serie, _)] = tipos.as_slice() else {
        anyhow::bail!("Tipo de documento ausente ou ambíguo na inclusão");
    };
    ensure!(
        radio(form, "rdoTextoInicial", "D") && radio(form, "rdoNivelAcesso", "0"),
        "Modelo ou nível público indisponível no cadastro"
    );
    if let Some(limite) = form
        .elementos("input")
        .find(|n| n.atributo("name") == Some("txtProtocoloDocumentoTextoBase"))
        .and_then(|n| n.atributo("maxlength"))
        .map(str::parse::<usize>)
        .transpose()?
    {
        ensure!(
            modelo.as_str().len() <= limite,
            "Número do modelo excede o limite publicado"
        );
    }
    let mut pares = vec![
        ("selSerie", *serie),
        ("hdnProcedimentos", procedimentos.as_str()),
        ("rdoTextoInicial", "D"),
        ("txtProtocoloDocumentoTextoBase", modelo.as_str()),
        ("rdoNivelAcesso", "0"),
    ];
    for nome in ["selBloco", "selHipoteseLegal", "selGrauSigilo"] {
        let mut listas = form
            .elementos("select")
            .filter(|n| n.atributo("name") == Some(nome));
        if let Some(lista) = listas.next() {
            ensure!(
                listas.next().is_none(),
                "Campo opcional de cadastro ambíguo"
            );
            if !lista.presente("disabled")
                && let Some(padrao) = lista.elementos("option").find(|n| n.presente("selected"))
            {
                let valor = padrao
                    .atributo("value")
                    .context("Campo opcional sem valor")?;
                ensure!(
                    matches!(valor, "" | "null"),
                    "Campo opcional já preenchido no cadastro"
                );
                pares.push((nome, valor));
            }
        }
    }
    if form
        .elementos("input")
        .any(|n| n.atributo("name") == Some("txtTextoPadrao") && !n.presente("disabled"))
    {
        pares.push(("txtTextoPadrao", ""));
    }
    Ok(derivar_submissao(
        &INCLUIR,
        inst,
        tela,
        Some(unidade),
        &pares,
    )?)
}
