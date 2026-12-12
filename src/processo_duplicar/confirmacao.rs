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
        mesmo_nome_ou_numeracao(rotulo, &escolhido.nome)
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

fn prefixo_sem_numeracao_final(nome: &str) -> Option<&str> {
    let (prefixo, sufixo) = nome.trim().rsplit_once(' ')?;
    let sufixo = sufixo.trim();
    let eh_numeracao = sufixo.chars().next().is_some_and(|c| c.is_ascii_digit())
        && sufixo
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '/' | '-'));
    (eh_numeracao && !prefixo.trim().is_empty()).then_some(prefixo.trim())
}

fn mesmo_nome_ou_numeracao(rotulo: &str, escolhido: &str) -> bool {
    if rotulo == escolhido {
        return true;
    }
    matches!(
        (
            prefixo_sem_numeracao_final(rotulo),
            prefixo_sem_numeracao_final(escolhido)
        ),
        (Some(a), Some(b)) if a == b
    )
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formulario_web::ErroSubmissaoFormulario;
    use crate::transporte::FalhaTransporte;
    use crate::transporte::sessao::CookieDaSessao;

    fn submissao_duplicar() -> SubmissaoDerivada {
        let instalacao = Instalacao::interpretar("https://sei.exemplo/sei").unwrap();
        let url = format!(
            "https://sei.exemplo/sei/controlador.php?acao=procedimento_duplicar&id_procedimento=1&infra_hash={}",
            "a".repeat(64)
        );
        let action = format!(
            "controlador.php?acao=procedimento_duplicar&id_procedimento=1&infra_hash={}",
            "b".repeat(64)
        );
        let html = HtmlServido::de_teste(&format!(
            r#"<html><body><a id="lnkInfraUnidade">TESTE</a>
            <form name="frmProcedimentoDuplicar" method="post" action="{action}">
            <input type="hidden" name="hdnInfraTipoPagina" value="1">
            <input type="hidden" name="hdnIdProtocolo" value="1">
            <input type="hidden" name="hdnIdInteressado" value="">
            <input type="hidden" name="hdnFlagDuplicarProcesso" value="0">
            <input type="hidden" name="hdnInfraNroItens" value="1">
            <input type="hidden" name="hdnInfraItemId" value="">
            <input type="hidden" name="hdnInfraItens" value="">
            <input type="hidden" name="hdnInfraItensHash" value="">
            <input type="hidden" name="hdnInfraItensSelecionados" value="">
            <input type="hidden" name="hdnInfraSelecoes" value="Infra">
            <input type="text" name="txtInteressado" value="">
            <input type="checkbox" name="chkInfraItem0" value="13">
            <button id="btnDuplicarProcesso" onclick="duplicar();">Duplicar</button>
            </form></body></html>"#
        ));
        let escolhido = Documento {
            nome: "Despacho".into(),
            numero: "13".into(),
            id: "13".into(),
            campo: "chkInfraItem0".into(),
        };
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao: crate::formulario_web::CodificacaoDaTela::Iso88591,
        };
        derivar(&instalacao, &tela, "1", &escolhido, Some("TESTE")).unwrap()
    }

    #[test]
    fn recusa_explicita_nao_envolve_duplicacao_como_incerta() {
        struct Pasta(std::path::PathBuf);
        impl Drop for Pasta {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let dir = std::env::temp_dir().join(format!("ies-duplicar-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let _guard = Pasta(dir.clone());
        let arquivo = dir.join("cookie");
        std::fs::write(&arquivo, "PHPSESSID=teste\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&arquivo, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let cookie = CookieDaSessao::ler(&arquivo);

        let erro_recusa = super::super::enviar_duplicacao(submissao_duplicar(), &cookie, |_, _| {
            Ok(crate::transporte::testes_http::resposta_post(
                200,
                "text/html; charset=iso-8859-1",
                b"<html><body><textarea id=\"txaInfraValidacao\">Duplicacao recusada.</textarea></body></html>".to_vec(),
                None,
                None,
            ))
        })
        .unwrap_err();
        let texto_recusa = format!("{erro_recusa:#}");
        assert!(matches!(
            erro_recusa.downcast_ref::<ErroSubmissaoFormulario>(),
            Some(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(m)) if m == "Duplicacao recusada."
        ));
        assert!(
            !texto_recusa.contains("DuplicacaoIncerta"),
            "{texto_recusa}"
        );

        let erro_rede = super::super::enviar_duplicacao(submissao_duplicar(), &cookie, |_, _| {
            Err::<crate::formulario_web::RespostaDoPost<std::io::Cursor<Vec<u8>>>, _>(
                FalhaTransporte::Rede,
            )
        })
        .unwrap_err();
        assert!(format!("{erro_rede:#}").contains("DuplicacaoIncerta"));
    }

    #[test]
    fn aceita_renumeracao_sequencial_e_recusa_tipo_divergente() {
        assert!(mesmo_nome_ou_numeracao("Despacho", "Despacho"));
        assert!(mesmo_nome_ou_numeracao("Despacho 82", "Despacho 81"));
        assert!(mesmo_nome_ou_numeracao(
            "Despacho 2/2026",
            "Despacho 1/2026"
        ));
        assert!(!mesmo_nome_ou_numeracao("Ofício 82", "Despacho 81"));
        assert!(!mesmo_nome_ou_numeracao("Despacho 82", "Despacho"));
        assert!(!mesmo_nome_ou_numeracao("Ofício", "Despacho"));
    }
}
