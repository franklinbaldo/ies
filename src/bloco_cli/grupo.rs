//! Leitura e resolução das opções de `selGrupoBloco` em `frmBlocoCadastro`.
use crate::formulario_web::localizar_formulario;
use crate::tela_html::{HtmlServido, arvore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::bloco_cli) struct OpcaoGrupo {
    pub(in crate::bloco_cli) id: String,
    pub(in crate::bloco_cli) nome: String,
    pub(in crate::bloco_cli) selecionado: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(in crate::bloco_cli) enum ErroGrupo {
    SeletorDeGrupoAusente,
    GrupoDeBlocoNaoEncontrado,
    GrupoDeBlocoAmbiguo,
}

fn normalizar(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(in crate::bloco_cli) fn ler_opcoes(html: &HtmlServido) -> Result<Vec<OpcaoGrupo>, ErroGrupo> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoCadastro")
        .map_err(|_| ErroGrupo::SeletorDeGrupoAusente)?;
    let mut selects = form
        .elementos("select")
        .filter(|s| s.atributo("name") == Some("selGrupoBloco"));
    let select = selects.next().ok_or(ErroGrupo::SeletorDeGrupoAusente)?;
    if selects.next().is_some() || select.presente("disabled") {
        return Err(ErroGrupo::SeletorDeGrupoAusente);
    }
    let mut opcoes = Vec::new();
    for opt in select.elementos("option") {
        if opt.presente("disabled") {
            continue;
        }
        let Some(id) = opt.atributo("value") else {
            return Err(ErroGrupo::SeletorDeGrupoAusente);
        };
        opcoes.push(OpcaoGrupo {
            id: id.to_owned(),
            nome: normalizar(&opt.texto()),
            selecionado: opt.presente("selected"),
        });
    }
    if opcoes.is_empty() {
        return Err(ErroGrupo::SeletorDeGrupoAusente);
    }
    Ok(opcoes)
}

pub(in crate::bloco_cli) fn selecionado(opcoes: &[OpcaoGrupo]) -> Option<&OpcaoGrupo> {
    opcoes
        .iter()
        .rfind(|o| o.selecionado)
        .or_else(|| opcoes.first())
}

fn unico<'a>(
    mut matches: impl Iterator<Item = &'a OpcaoGrupo>,
) -> Result<Option<&'a OpcaoGrupo>, ErroGrupo> {
    let Some(primeiro) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(ErroGrupo::GrupoDeBlocoAmbiguo);
    }
    Ok(Some(primeiro))
}

pub(in crate::bloco_cli) fn resolver<'a>(
    opcoes: &'a [OpcaoGrupo],
    pedido: &str,
) -> Result<&'a OpcaoGrupo, ErroGrupo> {
    let alvo = normalizar(pedido);
    if alvo.is_empty() || alvo.eq_ignore_ascii_case("null") || alvo.eq_ignore_ascii_case("nenhum") {
        return unico(opcoes.iter().filter(|o| {
            o.id == "null" || o.id.is_empty() || normalizar(&o.nome).eq_ignore_ascii_case("nenhum")
        }))?
        .ok_or(ErroGrupo::GrupoDeBlocoNaoEncontrado);
    }
    if let Some(encontrado) = unico(opcoes.iter().filter(|o| o.id == alvo))? {
        return Ok(encontrado);
    }
    if let Some(encontrado) = unico(opcoes.iter().filter(|o| o.nome == alvo))? {
        return Ok(encontrado);
    }
    let alvo_lower = alvo.to_lowercase();
    if let Some(encontrado) = unico(
        opcoes
            .iter()
            .filter(|o| o.nome.to_lowercase() == alvo_lower),
    )? {
        return Ok(encontrado);
    }
    Err(ErroGrupo::GrupoDeBlocoNaoEncontrado)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_por_id_nome_case_insensitive_e_limpeza() {
        let html = HtmlServido::de_teste(
            "<form id='frmBlocoCadastro'><select name='selGrupoBloco'>
             <option value='null' selected>Nenhum</option>
             <option value='12'>  Revisão  Jurídica </option>
             <option value='15'>Urgente</option>
             </select></form>",
        );
        let ops = ler_opcoes(&html).unwrap();
        assert_eq!(selecionado(&ops).unwrap().id, "null");
        assert_eq!(resolver(&ops, "12").unwrap().id, "12");
        assert_eq!(resolver(&ops, "revisão jurídica").unwrap().id, "12");
        assert_eq!(resolver(&ops, "").unwrap().id, "null");
        assert_eq!(resolver(&ops, "nenhum").unwrap().id, "null");
        assert_eq!(
            resolver(&ops, "inexistente").unwrap_err(),
            ErroGrupo::GrupoDeBlocoNaoEncontrado
        );
    }
}
