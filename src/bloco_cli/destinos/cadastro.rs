//! Leitura consultiva do cadastro de destinos do bloco pela CLI.
//! Apenas leitura de controles. A URL AJAX e seu efeito são conferidos à parte.
use crate::formulario_web::localizar_formulario;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::bloco_cli) struct UnidadeAtual {
    pub(in crate::bloco_cli) id: String,
    pub(in crate::bloco_cli) nome: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(in crate::bloco_cli) enum ErroCadastro {
    Forma,
    Identidade,
    Opcao,
}

fn controle<'d>(
    form: Elemento<'d>,
    nome: &str,
    tag: &str,
    tipo: Option<&str>,
) -> Result<Elemento<'d>, ErroCadastro> {
    let mut candidatos = form
        .descendentes()
        .filter(|no| no.atributo("name") == Some(nome) || no.atributo("id") == Some(nome));
    let no = candidatos.next().ok_or(ErroCadastro::Forma)?;
    if candidatos.next().is_some()
        || no.nome() != tag
        || no.atributo("name") != Some(nome)
        || no.presente("disabled")
        || tipo.is_some_and(|t| no.atributo("type") != Some(t))
    {
        return Err(ErroCadastro::Forma);
    }
    Ok(no)
}

/// O select representa a lista inteira, não só as opções selecionadas.
/// IDs são strings opacas; não converter para número nem usar rótulo como chave.
pub(super) fn ler(html: &HtmlServido, numero: &str) -> Result<Vec<UnidadeAtual>, ErroCadastro> {
    let mut atuais = ler_literal(html, numero)?;
    for atual in &mut atuais {
        atual.nome = atual.nome.trim().to_owned();
    }
    Ok(atuais)
}

/// Fonte comum da prévia e da confirmação; o wire precisa dos rótulos
/// literais, enquanto o recibo preserva a projeção pública aparada.
fn ler_literal(html: &HtmlServido, numero: &str) -> Result<Vec<UnidadeAtual>, ErroCadastro> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoCadastro").map_err(|_| ErroCadastro::Forma)?;
    let id = controle(form, "hdnIdBloco", "input", Some("hidden"))?
        .atributo("value")
        .ok_or(ErroCadastro::Identidade)?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) || id != numero {
        return Err(ErroCadastro::Identidade);
    }
    let select = controle(form, "selUnidades", "select", None)?;
    // O construtor JS usa IDs do documento, não o name do formulário.
    // Recusar IDs ausentes, divergentes ou sombreados em qualquer posição.
    for (nome, tipo) in [("txtUnidade", "text"), ("hdnIdUnidade", "hidden")] {
        let campo = controle(form, nome, "input", Some(tipo))?;
        let mut globais = dom.com_id(nome);
        if globais.next() != Some(campo) || globais.next().is_some() {
            return Err(ErroCadastro::Forma);
        }
    }
    let mut ids = HashSet::new();
    let mut atuais = Vec::new();
    for opcao in select.elementos("option") {
        let id = opcao.atributo("value").ok_or(ErroCadastro::Opcao)?;
        let nome = opcao.texto();
        if id.is_empty() || nome.trim().is_empty() || !ids.insert(id) {
            return Err(ErroCadastro::Opcao);
        }
        atuais.push(UnidadeAtual {
            id: id.to_owned(),
            nome,
        });
    }
    Ok(atuais)
}

/// Estado cadastral literal do contrato sintético R447.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::bloco_cli) struct CadastroConfirmacao {
    pub(super) campo_descricao: &'static str,
    pub(super) descricao: String,
    pub(in crate::bloco_cli) grupo: String,
    pub(in crate::bloco_cli) destinos: Vec<UnidadeAtual>,
}

fn campo_descricao(form: Elemento<'_>) -> Result<(&'static str, String), ErroCadastro> {
    let mut campos = form
        .elementos("textarea")
        .filter_map(|no| match no.atributo("name") {
            Some("txtDescricao") if !no.presente("disabled") => Some(("txtDescricao", no.texto())),
            Some("txaDescricao") if !no.presente("disabled") => Some(("txaDescricao", no.texto())),
            _ => None,
        });
    let campo = campos.next().ok_or(ErroCadastro::Forma)?;
    if campos.next().is_some() {
        return Err(ErroCadastro::Forma);
    }
    Ok(campo)
}

pub(in crate::bloco_cli) fn ler_confirmacao(
    html: &HtmlServido,
    numero: &str,
) -> Result<CadastroConfirmacao, ErroCadastro> {
    let destinos = ler_literal(html, numero)?;
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoCadastro").map_err(|_| ErroCadastro::Forma)?;
    let (campo_descricao, descricao) = campo_descricao(form)?;
    let grupo = controle(form, "selGrupoBloco", "select", None)?;
    let mut selecionadas = grupo.elementos("option").filter(|o| o.presente("selected"));
    let opcao = selecionadas.next();
    if selecionadas.next().is_some() {
        return Err(ErroCadastro::Forma);
    }
    let opcao = opcao
        .or_else(|| grupo.elementos("option").find(|o| !o.presente("disabled")))
        .ok_or(ErroCadastro::Forma)?;
    if opcao.presente("disabled") {
        return Err(ErroCadastro::Forma);
    }
    let grupo = opcao
        .atributo("value")
        .filter(|g| !g.is_empty())
        .ok_or(ErroCadastro::Forma)?;
    Ok(CadastroConfirmacao {
        campo_descricao,
        descricao,
        grupo: grupo.to_owned(),
        destinos,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = r#"<html><body><form id="frmBlocoCadastro">
<input type="hidden" name="hdnIdBloco" value="0479">
<input type="text" name="txtUnidade" id="txtUnidade">
<input type="hidden" name="hdnIdUnidade" id="hdnIdUnidade">
<select name="selUnidades"><option value="007">A &amp; B</option><option value="7">Outro</option></select>
</form></body></html>"#;

    #[test]
    fn confirmacao_le_literal_sem_mudar_previa() {
        let html = BASE
            .replace("A &amp; B", "  A &amp;\u{a0}B  ")
            .replace("</form>", "<textarea name='txtDescricao'>\n\n  texto\n</textarea><select name='selGrupoBloco'><option value='007' selected>Grupo</option></select></form>");
        let html = HtmlServido::de_teste(&html);
        let cadastro = ler_confirmacao(&html, "0479").unwrap();
        assert_eq!(cadastro.descricao, "\n  texto\n");
        assert_eq!(cadastro.grupo, "007");
        assert_eq!(cadastro.destinos[0].nome, "  A &\u{a0}B  ");
        let previa = ler(&html, "0479").unwrap();
        assert_eq!(previa[0].nome, "A &\u{a0}B");
        assert_eq!(previa[0].id, cadastro.destinos[0].id);
        assert_eq!(previa[1], cadastro.destinos[1]);
    }

    #[test]
    fn destinos_preservam_id_lexical_entidades_e_ordem() {
        let atuais = ler(&HtmlServido::de_teste(BASE), "0479").unwrap();
        assert_eq!(
            atuais,
            vec![
                UnidadeAtual {
                    id: "007".into(),
                    nome: "A & B".into()
                },
                UnidadeAtual {
                    id: "7".into(),
                    nome: "Outro".into()
                },
            ]
        );
        let vazio = BASE.replace(
            r#"<option value="007">A &amp; B</option><option value="7">Outro</option>"#,
            "",
        );
        assert_eq!(
            ler(&HtmlServido::de_teste(&vazio), "0479").unwrap(),
            Vec::<UnidadeAtual>::new()
        );
    }

    #[test]
    fn ids_do_autocomplete_sao_globais_e_apontam_para_os_controles_do_form() {
        for nome in ["txtUnidade", "hdnIdUnidade"] {
            let id = format!(r#" id="{nome}""#);
            let sombra = format!(r#"<i id="{nome}"></i>"#);
            let sem_id = BASE.replace(&id, "");
            let casos = [
                sem_id.clone(),
                BASE.replace(&id, &format!(r#" id="outro_{nome}""#)),
                BASE.replace("<form ", &format!("{sombra}<form ")),
                BASE.replace("</form>", &format!("</form>{sombra}")),
                sem_id.replace("</form>", &format!("</form>{sombra}")),
                BASE.replace("</form>", &format!("{sombra}</form>")),
            ];
            for caso in casos {
                assert!(matches!(
                    ler(&HtmlServido::de_teste(&caso), "0479"),
                    Err(ErroCadastro::Forma)
                ));
            }
        }
        for controle in [r#"<i id="outro"></i>"#, r#"<input name="txtUnidade">"#] {
            let caso = BASE.replace("</form>", &format!("</form>{controle}"));
            assert!(ler(&HtmlServido::de_teste(&caso), "0479").is_ok());
        }
    }

    #[test]
    fn forma_incompleta_ou_identidade_divergente_nao_projeta_lista() {
        let casos = [
            BASE.replace("0479", "479"),
            BASE.replace(r#"name="selUnidades""#, r#"name="outro""#),
            BASE.replace(
                "</select>",
                r#"</select><select name="selUnidades"></select>"#,
            ),
            BASE.replace(r#"value="7""#, r#"value="007""#),
            BASE.replace(r#"value="007""#, ""),
            BASE.replace("A &amp; B", " "),
            BASE.replace(r#"name="hdnIdBloco""#, r#"name="hdnIdBloco" disabled"#),
            BASE.replace(
                r#"<input type="hidden" name="hdnIdBloco" value="0479">"#,
                "",
            )
            .replace(
                "</form>",
                r#"</form><input type="hidden" name="hdnIdBloco" value="0479">"#,
            ),
            BASE.replace("</form>", r#"<input id="hdnIdUnidade"></form>"#),
            BASE.replace(
                r#"type="text" name="txtUnidade""#,
                r#"type="hidden" name="txtUnidade""#,
            ),
        ];
        for caso in casos {
            assert!(ler(&HtmlServido::de_teste(&caso), "0479").is_err());
        }
    }
}
