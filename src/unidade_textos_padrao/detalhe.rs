//! Segue o link de consulta da linha e confere os campos do detalhe.
use super::*;

const CONSULTAR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoConsultar;
const CHAVE_ID: &str = "id_texto_padrao_interno";

#[derive(Serialize)]
struct Detalhe {
    unidade: String,
    id: String,
    nome: String,
    descricao: String,
    conteudo_html: String,
}

pub(super) fn link_do_texto(catalogo: &Catalogo, item: &TextoPadrao) -> anyhow::Result<String> {
    let [href] = item.consultas.as_slice() else {
        anyhow::bail!("A linha do texto padrão precisa oferecer um único link de consulta");
    };
    let url =
        conferir_endereco_relativo_por(&catalogo.instalacao, href, CONSULTAR, CHAVE_ID, &item.id)?;
    let (_, query) = href
        .split_once('?')
        .context("Link de consulta sem parâmetros")?;
    let query = ConsultaDoControlador::ler(query)?;
    ensure!(
        query.unico(CHAVE_UNIDADE)? == catalogo.unidade_id
            && query.unico("acao_origem")? == ACAO.como_na_url()
            && query.unico("acao_retorno")? == ACAO.como_na_url(),
        "O link de consulta não pertence ao catálogo da unidade ativa"
    );
    Ok(url)
}

pub(super) fn conteudo(
    html: &HtmlServido,
    catalogo: &Catalogo,
    item: &TextoPadrao,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_html(&dom)?.as_deref()
            == Some(catalogo.lista.unidade.as_str()),
        "Unidade do detalhe de texto padrão divergente"
    );
    let form = localizar_formulario(&dom, "frmTextoPadraoInternoCadastro")?;
    conferir_endereco_relativo_por(
        &catalogo.instalacao,
        form.atributo("action")
            .context("Ação do detalhe de texto padrão ausente")?,
        CONSULTAR,
        CHAVE_UNIDADE,
        &catalogo.unidade_id,
    )?;
    ler_campos(form, item)
}

pub(super) fn ler_campos(
    form: crate::tela_html::Elemento<'_>,
    item: &TextoPadrao,
) -> anyhow::Result<String> {
    let campo = |tag, nome| {
        let mut candidatos = form
            .elementos(tag)
            .filter(|n| n.atributo("id") == Some(nome) || n.atributo("name") == Some(nome));
        let campo = candidatos
            .next()
            .context("Campo do detalhe de texto padrão ausente")?;
        ensure!(
            candidatos.next().is_none(),
            "Campo do detalhe de texto padrão ambíguo"
        );
        Ok::<_, anyhow::Error>(campo)
    };
    let valor = |nome, tipo| {
        let input = campo("input", nome)?;
        ensure!(
            input.atributo("type") == Some(tipo),
            "Tipo de campo do detalhe divergente"
        );
        input
            .atributo("value")
            .context("Valor do detalhe de texto padrão ausente")
    };
    ensure!(
        valor("hdnIdTextoPadraoInterno", "hidden")? == item.id
            && valor("txtNome", "text")?.trim() == item.nome
            && valor("txtDescricao", "text")?.trim() == item.descricao,
        "ID, nome ou descrição do detalhe de texto padrão divergente"
    );
    Ok(campo("textarea", "txaConteudo")?.texto())
}

fn obter_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Detalhe> {
    let catalogo = catalogo_via(url_controle, origem, cookie, unidade, colheita, &mut get)?;
    let item = catalogo
        .lista
        .itens
        .iter()
        .find(|item| item.id == id)
        .context("O ID do texto padrão não consta do catálogo da unidade ativa")?;
    let url = link_do_texto(&catalogo, item)?;
    let html = transporte::decodificar_resposta(get(&url, cookie.valor()?)?)?;
    Ok(Detalhe {
        conteudo_html: conteudo(&html, &catalogo, item)?,
        unidade: catalogo.lista.unidade.clone(),
        id: item.id.clone(),
        nome: item.nome.clone(),
        descricao: item.descricao.clone(),
    })
}

pub(crate) fn executar(unidade: Option<&str>, json: bool, id: &str) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = obter_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        id,
        &colheita,
        transporte::get_https,
    )?;
    if json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else {
        std::io::Write::write_all(
            &mut std::io::stdout().lock(),
            resultado.conteudo_html.as_bytes(),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
