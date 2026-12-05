//! R433: candidato para src/grupo_envio_cli/alterar_leitura.rs.
//! Perfil sintético estrito; não substitui a consulta pública.
use super::{ErroGrupo, Grupo, Membro};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use std::collections::HashSet;

fn campo<'d>(
    form: Elemento<'d>,
    nome: &str,
    tag: &str,
    tipo: Option<&str>,
) -> Result<Elemento<'d>, ErroGrupo> {
    let achados: Vec<_> = form
        .descendentes()
        .filter(|n| n.atributo("name") == Some(nome))
        .collect();
    match achados.as_slice() {
        [n] if n.nome() == tag && tipo.is_none_or(|t| n.atributo("type") == Some(t)) => Ok(*n),
        _ => Err(ErroGrupo::ConsultaInesperada),
    }
}

fn membros(form: Elemento<'_>) -> Result<Vec<Membro>, ErroGrupo> {
    campo(form, "hdnUnidades", "input", Some("hidden"))?;
    let select = campo(form, "selUnidades", "select", None)?;
    if !select.presente("multiple") {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    let mut ids = HashSet::new();
    let mut lista = Vec::new();
    for opcao in select.elementos("option") {
        let id = opcao
            .atributo("value")
            .filter(|id| !id.is_empty())
            .ok_or(ErroGrupo::ConsultaInesperada)?;
        let nome = opcao.texto();
        if nome.trim().is_empty() || !ids.insert(id) {
            return Err(ErroGrupo::IdentidadeAmbigua);
        }
        lista.push(Membro {
            id: id.to_owned(),
            nome,
        });
    }
    Ok(lista)
}

/// Foto literal no DOM interpretado. Não promete recuperar bytes perdidos
/// na renderização nem provar que a foto ainda é corrente no servidor.
pub(super) fn ler_literal(html: &HtmlServido, id: &str) -> Result<Grupo, ErroGrupo> {
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroGrupo::ConsultaInesperada);
    };
    if form.nome() != "form"
        || id.is_empty()
        || campo(*form, "hdnIdGrupoUnidade", "input", Some("hidden"))?.atributo("value") != Some(id)
    {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    let nome = campo(*form, "txtNome", "input", Some("text"))?
        .atributo("value")
        .filter(|n| !n.trim().is_empty())
        .ok_or(ErroGrupo::ConsultaInesperada)?
        .to_owned();
    let descricao = campo(*form, "txaDescricao", "textarea", None)?.texto();
    Ok(Grupo {
        id: id.to_owned(),
        nome,
        descricao,
        unidades: membros(*form)?,
    })
}

/// Valor literal publicado somente pelo simulador, nunca sintetizado pelo cliente.
pub(super) fn foto_servida(html: &HtmlServido) -> Result<String, ErroGrupo> {
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroGrupo::ConsultaInesperada);
    };
    let n = campo(*form, "aiesFotoGrupoAnterior", "input", Some("hidden"))?;
    if n.presente("disabled") {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    Ok(n.atributo("value")
        .ok_or(ErroGrupo::ConsultaInesperada)?
        .to_owned())
}

/// Guarda conservadora exclusiva da alteração sintética, anterior à derivação.
/// Não equivale à implementação geral de successful controls nem ao JS do SEI.
/// A foto literal continua separada; não normalizar silenciosamente seu nome.
pub(super) fn validar_submissao(html: &HtmlServido, nome_novo: &str) -> Result<(), ErroGrupo> {
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroGrupo::ConsultaInesperada);
    };
    if form.nome() != "form" {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    let controles: Vec<_> = form
        .descendentes()
        .filter(|n| matches!(n.nome(), "input" | "button" | "select" | "textarea"))
        .collect();
    // Recusa inclusive associação explícita ao próprio form. Externo não
    // associado ou associado a outro id não altera este perfil.
    if form.descendentes().any(|n| n.presente("form"))
        || [
            "input", "button", "select", "textarea", "fieldset", "object", "output",
        ]
        .iter()
        .any(|tag| {
            dom.elementos(tag)
                .any(|n| n.atributo("form") == Some("frmGrupoCadastro"))
        })
        || dom
            .elementos("fieldset")
            .filter(|n| n.presente("disabled"))
            .any(|fs| fs.descendentes().any(|n| controles.contains(&n)))
    {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    for (nome, tag, tipo) in [
        ("hdnIdGrupoUnidade", "input", Some("hidden")),
        ("txtNome", "input", Some("text")),
        ("txaDescricao", "textarea", None),
        ("selUnidades", "select", None),
        ("hdnUnidades", "input", Some("hidden")),
    ] {
        if campo(*form, nome, tag, tipo)?.presente("disabled") {
            return Err(ErroGrupo::ConsultaInesperada);
        }
    }
    let nome_atual = campo(*form, "txtNome", "input", Some("text"))?
        .atributo("value")
        .ok_or(ErroGrupo::ConsultaInesperada)?;
    if [nome_atual, nome_novo]
        .iter()
        .any(|n| n.trim().is_empty() || n.contains(['\r', '\n']))
    {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = "<html><form id='frmGrupoCadastro'><input type='hidden' name='hdnIdGrupoUnidade' value='001'><input type='text' name='txtNome' value='A  B'><textarea name='txaDescricao'>x  y &amp; z</textarea><select name='selUnidades' multiple><option value='021'>X  Y</option><option value='21'>Z±W</option></select><input type='hidden' name='hdnUnidades' value=''></form></html>";

    #[test]
    fn fotografia_literal_e_lexical() {
        let g = ler_literal(&HtmlServido::de_teste(BASE), "001").unwrap();
        assert_eq!(g.id, "001");
        assert_eq!(g.nome, "A  B");
        assert_eq!(g.descricao, "x  y & z");
        assert_eq!(
            g.unidades
                .iter()
                .map(|m| (m.id.as_str(), m.nome.as_str()))
                .collect::<Vec<_>>(),
            [("021", "X  Y"), ("21", "Z±W")]
        );
        let vazio = BASE.replace(
            "<option value='021'>X  Y</option><option value='21'>Z±W</option>",
            "",
        );
        assert_eq!(
            ler_literal(&HtmlServido::de_teste(&vazio), "001")
                .unwrap()
                .unidades
                .len(),
            0
        );
        let externo = BASE.replace("</form>", "</form><input name='txtNome' value='outside'>");
        assert_eq!(
            ler_literal(&HtmlServido::de_teste(&externo), "001").unwrap(),
            g
        );
    }

    #[test]
    fn recusa_forma_ambigua_ou_identidade_invalida() {
        for html in [
            BASE.replace("value='001'", "value='1'"),
            BASE.replace(
                "type='hidden' name='hdnIdGrupoUnidade'",
                "type='text' name='hdnIdGrupoUnidade'",
            ),
            BASE.replace(
                "</form>",
                "<textarea name='txtNome'>shadow</textarea></form>",
            ),
            BASE.replace("name='hdnUnidades'", "name='outro'"),
            BASE.replace(" multiple", ""),
            BASE.replace("value='021'", "value=''"),
            BASE.replace("value='21'", "value='021'"),
            BASE.replace("X  Y", "  "),
            BASE.replace("</form>", "</form><div id='frmGrupoCadastro'></div>"),
        ] {
            assert!(ler_literal(&HtmlServido::de_teste(&html), "001").is_err());
        }
    }

    #[test]
    fn guarda_recusa_associacao_e_desabilitacao() {
        let nome = "<input type='text' name='txtNome' value='A  B'>";
        for html in [
            format!("{BASE}<input form='frmGrupoCadastro' name='txtNome'>"),
            BASE.replace(nome, &nome.replace("type=", "form='other' type=")),
            BASE.replace(
                nome,
                &nome.replace("type=", "form='frmGrupoCadastro' type="),
            ),
            BASE.replace(nome, &nome.replace("type=", "disabled type=")),
            BASE.replace(nome, &format!("<fieldset disabled>{nome}</fieldset>")),
            BASE.replace(
                nome,
                &format!("<fieldset disabled><legend>{nome}</legend></fieldset>"),
            ),
            BASE.replace("<form", "<fieldset disabled><form")
                .replace("</form>", "</form></fieldset>"),
        ] {
            assert!(validar_submissao(&HtmlServido::de_teste(&html), "Novo").is_err());
        }
    }

    #[test]
    fn guarda_nome_e_controles_positivos() {
        for entidade in ["&#10;", "&#13;", "&#13;&#10;"] {
            let html = BASE.replace("A  B", &format!("A{entidade}B"));
            assert!(validar_submissao(&HtmlServido::de_teste(&html), "Novo").is_err());
        }
        for nome in ["A\nB", "A\rB", "A\r\nB"] {
            assert!(validar_submissao(&HtmlServido::de_teste(BASE), nome).is_err());
        }
        for html in [
            BASE.to_owned(),
            BASE.replace("A  B", "A&#9;B"),
            format!("{BASE}<input name='txtNome'>"),
            format!("{BASE}<input form='other' name='txtNome'>"),
        ] {
            assert!(validar_submissao(&HtmlServido::de_teste(&html), "A\tB").is_ok());
        }
    }
}
