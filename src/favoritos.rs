//! Gestão de Favoritos (`protocolo_modelo_*`) e Grupos de Favoritos (`grupo_protocolo_modelo_*`).
use crate::tela_html::Elemento;
use anyhow::{Context, ensure};

pub(crate) mod cli;
pub(crate) mod gerir;
pub(crate) mod grupos;
pub(crate) mod grupos_escrita;
pub(crate) mod protocolo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpcaoGrupo {
    pub(crate) valor: String,
    pub(crate) nome: String,
    pub(crate) selecionada: bool,
}

pub(crate) fn normalizar_texto(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn validar_nome_grupo(texto: &str) -> Result<String, String> {
    let limpo = normalizar_texto(texto);
    if limpo.is_empty() {
        return Err("O nome do grupo de favoritos não pode ser vazio".to_owned());
    }
    if limpo.chars().any(char::is_control) {
        return Err(
            "O nome do grupo de favoritos não pode conter caracteres de controle".to_owned(),
        );
    }
    if limpo.encode_utf16().count() > 50 {
        return Err("O nome do grupo de favoritos excede 50 caracteres UTF-16".to_owned());
    }
    Ok(limpo)
}

pub(crate) fn validar_descricao(texto: &str) -> Result<String, String> {
    let limpo = texto.trim();
    if limpo.encode_utf16().count() > 1000 {
        return Err("A descrição do favorito excede 1000 caracteres UTF-16".to_owned());
    }
    Ok(limpo.to_owned())
}

pub(crate) fn validar_id_numerico(texto: &str) -> Result<String, String> {
    let limpo = texto.trim();
    if limpo.is_empty() || !limpo.bytes().all(|b| b.is_ascii_digit()) {
        return Err("O identificador numérico precisa conter apenas dígitos".to_owned());
    }
    Ok(limpo.to_owned())
}

pub(crate) fn extrair_url_location_href(onclick: &str) -> Option<&str> {
    let resto = onclick.trim().strip_prefix("location.href=")?;
    let aspas = resto.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let resto = &resto[aspas.len_utf8()..];
    let fim = resto.find(aspas)?;
    let cauda = resto[fim + aspas.len_utf8()..].trim();
    (cauda.is_empty() || cauda == ";").then_some(&resto[..fim])
}

pub(crate) fn ler_opcoes_grupo(form: Elemento<'_>) -> anyhow::Result<Vec<OpcaoGrupo>> {
    let mut selects = form
        .descendentes()
        .filter(|e| e.nome() == "select" && e.atributo("name") == Some("selGrupoProtocoloModelo"));
    let select = selects
        .next()
        .context("Select selGrupoProtocoloModelo ausente no cadastro de favorito")?;
    ensure!(
        selects.next().is_none(),
        "Select selGrupoProtocoloModelo repetido no cadastro de favorito"
    );
    let mut opcoes = Vec::new();
    for opt in select.filhos().filter(|n| n.nome() == "option") {
        let valor = opt
            .atributo("value")
            .context("Opção de grupo de favoritos sem value")?
            .to_owned();
        let nome = normalizar_texto(&opt.texto());
        let selecionada = opt.presente("selected");
        opcoes.push(OpcaoGrupo {
            valor,
            nome,
            selecionada,
        });
    }
    ensure!(
        !opcoes.is_empty(),
        "Select selGrupoProtocoloModelo sem opções"
    );
    Ok(opcoes)
}

pub(crate) fn resolver_grupo_select<'a>(
    opcoes: &'a [OpcaoGrupo],
    pedido: Option<&str>,
) -> anyhow::Result<&'a OpcaoGrupo> {
    let Some(alvo) = pedido else {
        let mut vazios = opcoes.iter().filter(|o| o.valor == "null");
        let escolhido = vazios
            .next()
            .context("Opção sem grupo ('null') ausente em selGrupoProtocoloModelo")?;
        ensure!(
            vazios.next().is_none(),
            "Opção sem grupo ('null') repetida em selGrupoProtocoloModelo"
        );
        return Ok(escolhido);
    };
    let alvo_norm = normalizar_texto(alvo);
    let por_id: Vec<_> = opcoes
        .iter()
        .filter(|o| o.valor != "null" && o.valor == alvo_norm)
        .collect();
    if let [unico] = por_id.as_slice() {
        return Ok(unico);
    }
    ensure!(por_id.is_empty(), "Grupo de favoritos ambíguo para ID");
    let por_nome: Vec<_> = opcoes
        .iter()
        .filter(|o| o.valor != "null" && o.nome == alvo_norm)
        .collect();
    match por_nome.as_slice() {
        [unico] => Ok(unico),
        [] => anyhow::bail!("Grupo de favoritos não oferecido em selGrupoProtocoloModelo: {alvo}"),
        [_, ..] => anyhow::bail!("Grupo de favoritos ambíguo pelo nome: {alvo}"),
    }
}

pub(crate) fn campo_oculto_unico<'a>(form: Elemento<'a>, nome: &str) -> anyhow::Result<&'a str> {
    let mut campos = form.descendentes().filter(|e| {
        e.nome() == "input"
            && e.atributo("type") == Some("hidden")
            && e.atributo("name") == Some(nome)
    });
    let campo = campos
        .next()
        .with_context(|| format!("Campo oculto ausente: {nome}"))?;
    ensure!(campos.next().is_none(), "Campo oculto repetido: {nome}");
    campo
        .atributo("value")
        .with_context(|| format!("Campo oculto sem value: {nome}"))
}

pub(crate) fn ler_textarea(form: Elemento<'_>, nome: &str) -> anyhow::Result<String> {
    let mut campos = form
        .descendentes()
        .filter(|e| e.nome() == "textarea" && e.atributo("name") == Some(nome));
    let campo = campos
        .next()
        .with_context(|| format!("Campo textarea ausente: {nome}"))?;
    ensure!(campos.next().is_none(), "Campo textarea repetido: {nome}");
    Ok(campo.texto())
}

pub(crate) fn acao_excluir_do_html(html: &str, acao_nome: &str) -> Option<String> {
    let inicio = html.find("function acaoExcluir(")?;
    let bloco = &html[inicio..];
    let marcador = format!("acao={acao_nome}");
    let pos = bloco.find(&marcador)?;
    let antes = &bloco[..pos];
    let inicio_url = antes.rfind('\'')?;
    let cauda = &bloco[inicio_url + 1..];
    let fim_url = cauda.find('\'')?;
    Some(crate::formulario_web::decodificar_atributo(
        &cauda[..fim_url],
    ))
}
