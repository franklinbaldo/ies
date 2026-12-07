//! Prévia de nível/hipótese. Escrita depende da ampliação do banco descartável.
use super::*;
use crate::dominio::NivelDeAcesso;
use crate::formulario_web::localizar_formulario;

type Hipotese<'a> = (&'a str, &'a str);

fn alvo(pedida: &str) -> Result<(&str, Option<Hipotese<'_>>), ErroPropriedades> {
    if pedida == "publico" {
        return Ok(("0", None));
    }
    let (id, nome) = pedida
        .strip_prefix("restrito#")
        .and_then(|s| s.split_once('#'))
        .filter(|(id, nome)| !id.is_empty() && !nome.is_empty())
        .ok_or(ErroPropriedades::NivelDeAcessoForaDaFormaObservada)?;
    Ok(("1", Some((id, nome))))
}

pub(super) fn anterior(cadastro: &PropriedadesLidas) -> String {
    let nivel = cadastro.nivel_de_acesso.como_texto();
    match (&cadastro.id_hipotese_legal, &cadastro.hipotese_legal) {
        (Some(id), Some(nome)) => format!("{nivel}#{id}#{nome}"),
        _ => nivel.to_owned(),
    }
}

pub(super) fn atualizar(
    cadastro: &mut PropriedadesLidas,
    pedida: &str,
) -> Result<(), ErroPropriedades> {
    let (_, hipotese) = alvo(pedida)?;
    cadastro.nivel_de_acesso = if hipotese.is_some() {
        NivelDeAcesso::Restrito
    } else {
        NivelDeAcesso::Publico
    };
    cadastro.id_hipotese_legal = hipotese.map(|(id, _)| id.to_owned());
    cadastro.hipotese_legal = hipotese.map(|(_, nome)| espacos(nome));
    Ok(())
}

/// A opção precisa estar publicada e habilitada no próprio formulário.
fn conferir_controles(
    html: &crate::tela_html::HtmlServido,
    pedida: &str,
) -> Result<bool, ErroAlterar> {
    let (valor, hipotese) = alvo(pedida)?;
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro")?;
    let radios: Vec<_> = form
        .elementos("input")
        .filter(|no| {
            no.atributo("name") == Some("rdoNivelAcesso") && no.atributo("value") == Some(valor)
        })
        .collect();
    let id = if valor == "0" {
        "optPublico"
    } else {
        "optRestrito"
    };
    if !matches!(radios.as_slice(), [no] if no.atributo("id") == Some(id)
        && no.atributo("type") == Some("radio") && !no.presente("disabled"))
    {
        return Err(ErroPropriedades::NivelDeAcessoForaDaFormaObservada.into());
    }
    let selects: Vec<_> = form.com_id("selHipoteseLegal").collect();
    let [select] = selects.as_slice() else {
        return Err(ErroPropriedades::CampoDasPropriedadesAusente.into());
    };
    if select.nome() != "select"
        || select.atributo("name") != Some("selHipoteseLegal")
        || (hipotese.is_some() && select.presente("disabled"))
    {
        return Err(ErroPropriedades::CampoDasPropriedadesAusente.into());
    }
    Ok(!select.presente("disabled")
        && select
            .elementos("option")
            .any(|no| no.atributo("value") == Some("null") && !no.presente("disabled")))
}

pub(super) fn consultar(
    rede: &mut impl EnvioDoControle,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    pedida: &str,
) -> Result<(), ErroAlterar> {
    let _ = conferir_controles(tela.html, pedida)?;
    if let Some(escolha) = pedida.strip_prefix("restrito#") {
        let mut consultas = 0;
        let _ = crate::processo_criar_hipotese::resolver(
            rede,
            instalacao,
            tela,
            cookie,
            &mut consultas,
            Some(escolha),
        )?;
    }
    Ok(())
}

pub(super) fn pares(
    html: &crate::tela_html::HtmlServido,
    antes: &PropriedadesLidas,
    pedida: &str,
) -> Result<Vec<(&'static str, String)>, ErroAlterar> {
    let tem_placeholder = conferir_controles(html, pedida)?;
    let (valor, hipotese) = alvo(pedida)?;
    let mut pares = pares_de_alteracao(html, &antes.especificacao, None, None, None, None, None)?;
    pares.retain(|(nome, _)| !matches!(*nome, "rdoNivelAcesso" | "selHipoteseLegal"));
    pares.push(("rdoNivelAcesso", valor.to_owned()));
    if let Some((id, _)) = hipotese {
        pares.push(("selHipoteseLegal", id.to_owned()));
    } else if tem_placeholder {
        pares.push(("selHipoteseLegal", "null".to_owned()));
    }
    Ok(pares)
}
