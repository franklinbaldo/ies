use super::Elemento;

/// Reconhece a lista vazia que a Infra publica sem tabela e com contador explícito.
pub(crate) fn lista_vazia_sem_tabela(form: Elemento<'_>) -> bool {
    let mut areas = form.com_id("divInfraAreaTabela");
    let Some(area) = areas.next() else {
        return false;
    };
    if form.atributo("method") != Some("post")
        || areas.next().is_some()
        || area.nome() != "div"
        || area.filhos().next().is_some()
        || !area.texto().trim().is_empty()
        || form.elementos("table").next().is_some()
    {
        return false;
    }
    [
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraNroItens", "0"),
        ("hdnInfraItens", ""),
        ("hdnInfraItensSelecionados", ""),
        ("hdnInfraItemId", ""),
    ]
    .into_iter()
    .all(|(nome, valor)| {
        let mut campos = form
            .descendentes()
            .filter(|e| e.atributo("name") == Some(nome));
        campos.next().is_some_and(|c| {
            c.nome() == "input"
                && c.atributo("type") == Some("hidden")
                && c.atributo("value") == Some(valor)
                && !c.presente("disabled")
        }) && campos.next().is_none()
    })
}
