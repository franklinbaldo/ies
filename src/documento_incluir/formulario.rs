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

const INCLUIR_TEXTO_PADRAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerarMultiplo,
    formulario: "frmDocumentoGeracaoMultiplo",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmGerar"),
    campos_ocultos_exigidos: &["hdnProcedimentos", "hdnIdTextoPadrao"],
    campos_ocultos_reescritos: &["hdnProcedimentos", "hdnIdTextoPadrao"],
    campos_usuario: INCLUIR.campos_usuario,
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(super) enum ConteudoInicial<'a> {
    Modelo(&'a crate::documento::NumeroDocumento),
    TextoPadrao(&'a crate::documento_criar::texto_padrao::TextoPadrao),
}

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
        .filter(|n| !n.presente("disabled"))
        .filter_map(|n| {
            n.atributo("value").map(|id| {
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

#[cfg(test)]
pub(super) fn gerar(
    inst: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    alvos: &[Alvo],
    tipo: &str,
    modelo: &crate::documento::NumeroDocumento,
) -> Result<SubmissaoDerivada> {
    gerar_com_opcoes(
        inst,
        tela,
        unidade,
        alvos,
        tipo,
        ConteudoInicial::Modelo(modelo),
        crate::dominio::NivelDeCriacao::Publico,
        None,
        None,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "parâmetros explícitos do formulário frmDocumentoGeracaoMultiplo"
)]
pub(super) fn gerar_com_opcoes(
    inst: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    alvos: &[Alvo],
    tipo: &str,
    conteudo: ConteudoInicial<'_>,
    nivel: crate::dominio::NivelDeCriacao,
    hipotese_id: Option<&str>,
    bloco: Option<&str>,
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
        radio(form, "rdoNivelAcesso", nivel.valor_radio()),
        "Nível de acesso indisponível no cadastro"
    );
    let mut pares = vec![
        ("selSerie", *serie),
        ("hdnProcedimentos", procedimentos.as_str()),
        ("rdoNivelAcesso", nivel.valor_radio()),
    ];
    let operacao = match conteudo {
        ConteudoInicial::Modelo(modelo) => {
            ensure!(
                radio(form, "rdoTextoInicial", "D"),
                "Modelo inicial indisponível no cadastro"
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
            pares.push(("rdoTextoInicial", "D"));
            pares.push(("txtProtocoloDocumentoTextoBase", modelo.as_str()));
            if form
                .elementos("input")
                .any(|n| n.atributo("name") == Some("txtTextoPadrao") && !n.presente("disabled"))
            {
                pares.push(("txtTextoPadrao", ""));
            }
            &INCLUIR
        }
        ConteudoInicial::TextoPadrao(texto) => {
            ensure!(
                radio(form, "rdoTextoInicial", "T"),
                "Texto padrão indisponível no cadastro"
            );
            pares.push(("rdoTextoInicial", "T"));
            pares.push(("txtTextoPadrao", texto.nome.as_str()));
            pares.push(("hdnIdTextoPadrao", texto.id.as_str()));
            &INCLUIR_TEXTO_PADRAO
        }
    };
    let inclui_hipotese = if nivel == crate::dominio::NivelDeCriacao::Restrito {
        let id = hipotese_id.context("Hipótese legal obrigatória para nível restrito")?;
        pares.push(("selHipoteseLegal", id));
        false
    } else {
        true
    };
    let inclui_bloco = if let Some(b) = bloco {
        ensure!(
            !b.is_empty() && b != "null" && b.bytes().all(|c| c.is_ascii_digit()),
            "Número de bloco inválido para inclusão"
        );
        let blocos = opcoes(form, "selBloco")?;
        let encontrados: Vec<_> = blocos.iter().filter(|(id, _)| *id == b).collect();
        let [(id_bloco, _)] = encontrados.as_slice() else {
            anyhow::bail!("Bloco {b} ausente ou ambíguo nas opções de selBloco");
        };
        pares.push(("selBloco", *id_bloco));
        false
    } else {
        true
    };
    for (nome, verificar) in [
        ("selBloco", inclui_bloco),
        ("selHipoteseLegal", inclui_hipotese),
        ("selGrauSigilo", true),
    ] {
        if !verificar {
            continue;
        }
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
    Ok(derivar_submissao(
        operacao,
        inst,
        tela,
        Some(unidade),
        &pares,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::NivelDeCriacao;
    use crate::formulario_web::CodificacaoDaTela;
    use crate::tela_html::HtmlServido;

    #[test]
    fn gerar_com_bloco_seleciona_e_recusa_bloco_ausente() {
        let inst = Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap();
        let html = HtmlServido::de_teste(
            r#"<form id="frmDocumentoGeracaoMultiplo" method="post" action="controlador.php?acao=documento_gerar_multiplo&amp;infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa">
            <button type="submit" name="sbmGerar" value="Salvar">Salvar</button>
            <input type="hidden" name="hdnProcedimentos" value="">
            <select name="selProcedimentos" multiple>
              <option value="1">00001.000001/2026-01</option>
              <option value="2">00001.000002/2026-02</option>
            </select>
            <select name="selSerie"><option value="10">Despacho</option></select>
            <select name="selBloco">
              <option value="null" selected></option>
              <option value="2195">2195 - Assinatura</option>
            </select>
            <input type="radio" name="rdoTextoInicial" value="D" checked>
            <input type="text" name="txtProtocoloDocumentoTextoBase" value="">
            <input type="radio" name="rdoNivelAcesso" value="0">
            </form>"#,
        );
        let tela = TelaServida {
            url: "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_gerar_multiplo",
            html: &html,
            codificacao: CodificacaoDaTela::Utf8,
        };
        let alvos = [
            Alvo {
                id: "1".into(),
                nup: crate::processo::NumeroProcesso::novo("00001.000001/2026-01").unwrap(),
                trabalho: None,
            },
            Alvo {
                id: "2".into(),
                nup: crate::processo::NumeroProcesso::novo("00001.000002/2026-02").unwrap(),
                trabalho: None,
            },
        ];
        let modelo = crate::documento::NumeroDocumento::novo("0001234").unwrap();
        let sub = gerar_com_opcoes(
            &inst,
            &tela,
            "U-A",
            &alvos,
            "Despacho",
            ConteudoInicial::Modelo(&modelo),
            NivelDeCriacao::Publico,
            None,
            Some("2195"),
        )
        .unwrap();
        let corpo = std::str::from_utf8(sub.corpo()).unwrap();
        assert!(corpo.contains("selBloco=2195"));

        let err = gerar_com_opcoes(
            &inst,
            &tela,
            "U-A",
            &alvos,
            "Despacho",
            ConteudoInicial::Modelo(&modelo),
            NivelDeCriacao::Publico,
            None,
            Some("9999"),
        )
        .unwrap_err();
        assert!(err.to_string().contains("Bloco 9999"));
    }
}
