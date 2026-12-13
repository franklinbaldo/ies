//! Metadados cadastrais extras em `documento criar` (`--numero`, `--nome-arvore`, `--observacao`).
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDoProcesso, OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};

pub(super) const CADASTRAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro"],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(super) const CADASTRAR_TEXTO_PADRAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie", "hdnIdTextoPadrao"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro", "hdnIdTextoPadrao"],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtTextoPadrao",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(super) const CADASTRAR_MODELO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro"],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtProtocoloDocumentoTextoBase",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CamposExtrasCriacao<'a> {
    pub(crate) numero: Option<&'a str>,
    pub(crate) nome_arvore: Option<&'a str>,
    pub(crate) observacao: Option<&'a str>,
}

impl CamposExtrasCriacao<'_> {
    pub(crate) fn vazio(&self) -> bool {
        self.numero.is_none() && self.nome_arvore.is_none() && self.observacao.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroCamposExtrasCriacao {
    NumeroNaoOferecido,
    NumeroInvalido,
    NomeArvoreNaoOferecido,
    NomeArvoreInvalido,
    ObservacaoNaoOferecida,
    ObservacaoInvalida,
}

fn limite_input(form: crate::tela_html::Elemento<'_>, nome: &str) -> Option<usize> {
    let tag = form.descendentes().find(|el| {
        el.nome().eq_ignore_ascii_case("input")
            && el.atributo("name") == Some(nome)
            && !el.presente("disabled")
            && !el.presente("readonly")
            && el.atributo("type").map(str::to_ascii_lowercase).as_deref() != Some("hidden")
    })?;
    Some(
        tag.atributo("maxlength")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(50),
    )
}

fn tem_textarea(form: crate::tela_html::Elemento<'_>, nome: &str) -> bool {
    form.descendentes().any(|el| {
        el.nome().eq_ignore_ascii_case("textarea")
            && el.atributo("name") == Some(nome)
            && !el.presente("disabled")
            && !el.presente("readonly")
    })
}

pub(crate) fn validar_campos_extras(
    html: &HtmlServido,
    extras: CamposExtrasCriacao<'_>,
) -> Result<(), ErroCamposExtrasCriacao> {
    if extras.vazio() {
        return Ok(());
    }
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmDocumentoCadastro").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroCamposExtrasCriacao::ObservacaoNaoOferecida);
    };
    if let Some(numero) = extras.numero {
        let Some(max) = limite_input(*form, "txtNumero") else {
            return Err(ErroCamposExtrasCriacao::NumeroNaoOferecido);
        };
        if numero.trim().is_empty()
            || numero.chars().any(char::is_control)
            || numero.encode_utf16().count() > max
        {
            return Err(ErroCamposExtrasCriacao::NumeroInvalido);
        }
    }
    if let Some(nome_arvore) = extras.nome_arvore {
        let Some(max) = limite_input(*form, "txtNomeArvore") else {
            return Err(ErroCamposExtrasCriacao::NomeArvoreNaoOferecido);
        };
        if nome_arvore.trim().is_empty()
            || nome_arvore.chars().any(char::is_control)
            || nome_arvore.encode_utf16().count() > max
        {
            return Err(ErroCamposExtrasCriacao::NomeArvoreInvalido);
        }
    }
    if let Some(obs) = extras.observacao {
        if !tem_textarea(*form, "txaObservacoes") {
            return Err(ErroCamposExtrasCriacao::ObservacaoNaoOferecida);
        }
        let norm = obs.replace("\r\n", "\n").replace('\r', "\n");
        if norm.trim().is_empty()
            || norm.as_bytes().contains(&0)
            || norm
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
            || norm.encode_utf16().count() > 1000
        {
            return Err(ErroCamposExtrasCriacao::ObservacaoInvalida);
        }
    }
    Ok(())
}

pub(super) fn derivar_submissao_criacao(
    operacao: &OperacaoDeFormulario,
    instalacao: &Instalacao,
    servida: &TelaServida<'_>,
    unidade: Option<&str>,
    campos_base: &[(&str, &str)],
    extras: CamposExtrasCriacao<'_>,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    let obs_crlf = extras.observacao.map(|o| {
        o.replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\n', "\r\n")
    });
    let mut campos = campos_base.to_vec();
    if let Some(numero) = extras.numero {
        campos.push(("txtNumero", numero));
    }
    if let Some(nome_arvore) = extras.nome_arvore {
        campos.push(("txtNomeArvore", nome_arvore));
    }
    if let Some(ref obs) = obs_crlf {
        campos.push(("txaObservacoes", obs.as_str()));
    }
    derivar_submissao(operacao, instalacao, servida, unidade, &campos)
}

pub(crate) fn rotulo_interno_confere(
    rotulo: &str,
    tipo: &str,
    extras: CamposExtrasCriacao<'_>,
    numero_sei: &str,
) -> bool {
    let norm_tipo = normalizar_espacos(tipo);
    let norm = normalizar_espacos(rotulo);
    let Some(apos_tipo) = norm
        .strip_prefix(&norm_tipo)
        .and_then(|r| r.strip_prefix(' '))
    else {
        return false;
    };
    let Some(meio) = apos_tipo
        .strip_suffix(&format!("({numero_sei})"))
        .or_else(|| apos_tipo.strip_suffix(numero_sei))
        .map(str::trim)
    else {
        return false;
    };
    let num = extras
        .numero
        .map(normalizar_espacos)
        .filter(|s| !s.is_empty());
    let arv = extras
        .nome_arvore
        .map(normalizar_espacos)
        .filter(|s| !s.is_empty());
    match (num, arv) {
        (None, None) => meio.is_empty() || meio.bytes().all(|b| b.is_ascii_digit()),
        (Some(n), None) => meio == n || meio.bytes().all(|b| b.is_ascii_digit()),
        (None, Some(a)) => {
            meio == a
                || meio.strip_suffix(&format!(" {a}")).is_some_and(|pref| {
                    !pref.is_empty() && pref.bytes().all(|b| b.is_ascii_digit())
                })
        }
        (Some(n), Some(a)) => {
            meio == format!("{n} {a}")
                || meio.strip_suffix(&format!(" {a}")).is_some_and(|pref| {
                    !pref.is_empty() && pref.bytes().all(|b| b.is_ascii_digit())
                })
        }
    }
}

fn normalizar_espacos(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotulo_interno_aceita_numero_e_nome_arvore_em_sei4_e_sei5() {
        let extras = CamposExtrasCriacao {
            numero: Some("55"),
            nome_arvore: Some("Parecer"),
            observacao: None,
        };
        assert!(rotulo_interno_confere(
            "Despacho 55 Parecer 0012711",
            "Despacho",
            extras,
            "0012711"
        ));
        assert!(rotulo_interno_confere(
            "Ofício 55 Parecer (0012711)",
            "Ofício",
            extras,
            "0012711"
        ));
        assert!(rotulo_interno_confere(
            "Despacho 1407 Parecer (8446460)",
            "Despacho",
            CamposExtrasCriacao {
                numero: None,
                nome_arvore: Some("Parecer"),
                observacao: None,
            },
            "8446460"
        ));
        assert!(!rotulo_interno_confere(
            "Nota 55 Parecer 0012711",
            "Despacho",
            extras,
            "0012711"
        ));
    }

    #[test]
    fn valida_campos_extras_contra_dom_do_cadastro() {
        let html = HtmlServido::de_teste(
            r#"<form id="frmDocumentoCadastro">
                <input type="text" name="txtNumero" maxlength="10">
                <input type="text" name="txtNomeArvore" maxlength="10">
                <textarea name="txaObservacoes"></textarea>
            </form>"#,
        );
        assert!(
            validar_campos_extras(
                &html,
                CamposExtrasCriacao {
                    numero: Some("1234567890"),
                    nome_arvore: Some("Arv"),
                    observacao: Some("Obs\n2"),
                }
            )
            .is_ok()
        );
        assert_eq!(
            validar_campos_extras(
                &html,
                CamposExtrasCriacao {
                    numero: Some("12345678901"),
                    nome_arvore: None,
                    observacao: None,
                }
            ),
            Err(ErroCamposExtrasCriacao::NumeroInvalido)
        );
        let sem_obs = HtmlServido::de_teste(r#"<form id="frmDocumentoCadastro"></form>"#);
        assert_eq!(
            validar_campos_extras(
                &sem_obs,
                CamposExtrasCriacao {
                    numero: None,
                    nome_arvore: None,
                    observacao: Some("Obs"),
                }
            ),
            Err(ErroCamposExtrasCriacao::ObservacaoNaoOferecida)
        );
    }
}
