//! Segue o link de consulta da linha e confere os campos do detalhe.
use super::*;

const CONSULTAR: AcaoDoSei = AcaoDoSei::TextoPadraoInternoConsultar;
const CHAVE_ID: &str = "id_texto_padrao_interno";

#[derive(Serialize)]
pub(super) struct Detalhe {
    pub(super) unidade: String,
    pub(super) id: String,
    pub(super) nome: String,
    pub(super) descricao: String,
    pub(super) conteudo_html: String,
}

struct CamposDoDetalhe {
    id: String,
    nome: String,
    descricao: String,
    conteudo: String,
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

pub(super) fn guardar_ofertas(catalogo: &Catalogo, colheita: &Colheita<'_>) {
    for item in &catalogo.lista.itens {
        if let Ok(url) = link_do_texto(catalogo, item) {
            colheita.guardar_menu_contextual(CONSULTAR, &url, &item.id);
        }
    }
}

fn conferir_oferta(
    instalacao: &Instalacao,
    controle: &str,
    url: &str,
    id: &str,
) -> anyhow::Result<()> {
    let prefixo = format!("{}/", instalacao.url_base());
    let relativo = url
        .strip_prefix(&prefixo)
        .context("Oferta guardada fora da instalação")?;
    conferir_endereco_relativo_por(instalacao, relativo, CONSULTAR, CHAVE_ID, id)?;
    let (_, consulta) = relativo.split_once('?').context("Oferta sem parâmetros")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    let (_, contexto) = controle
        .split_once('?')
        .context("Controle sem parâmetros")?;
    let contexto = ConsultaDoControlador::ler(contexto)?;
    ensure!(
        consulta.sem_chaves_repetidas()
            && consulta.unico("acao_origem")? == ACAO.como_na_url()
            && consulta.unico("acao_retorno")? == ACAO.como_na_url()
            && consulta.unico("infra_sistema")? == contexto.unico("infra_sistema")?
            && consulta.unico(CHAVE_UNIDADE)? == contexto.unico(CHAVE_UNIDADE)?,
        "Oferta de detalhe fora do contexto ativo"
    );
    Ok(())
}

fn detalhe_direto(
    html: &HtmlServido,
    instalacao: &Instalacao,
    unidade_id: &str,
    sistema_id: &str,
    unidade: &str,
    id: &str,
) -> anyhow::Result<Detalhe> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade),
        "Unidade do detalhe de texto padrão divergente"
    );
    let form = localizar_formulario(&dom, "frmTextoPadraoInternoCadastro")?;
    let acao = form
        .atributo("action")
        .context("Ação do detalhe de texto padrão ausente")?;
    conferir_endereco_relativo_por(instalacao, acao, CONSULTAR, CHAVE_UNIDADE, unidade_id)?;
    let (_, consulta) = acao.split_once('?').context("Ação sem parâmetros")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        consulta.sem_chaves_repetidas() && consulta.unico("infra_sistema")? == sistema_id,
        "Sistema do detalhe de texto padrão divergente"
    );
    let campos = campos(form)?;
    ensure!(campos.id == id, "ID do texto padrão divergente da oferta");
    ensure!(
        !campos.nome.trim().is_empty(),
        "Nome do texto padrão ausente"
    );
    Ok(Detalhe {
        unidade: unidade.to_owned(),
        id: campos.id,
        nome: campos.nome.trim().to_owned(),
        descricao: campos.descricao.trim().to_owned(),
        conteudo_html: campos.conteudo,
    })
}

fn tentar_oferta<R: Read>(
    controle: &str,
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Option<Detalhe>> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    let Some((_, unidade)) = colheita.link_da_unidade(ACAO, unidade_pedida) else {
        return Ok(None);
    };
    let Some(url) = colheita.link(CONSULTAR, id) else {
        return Ok(None);
    };
    if conferir_oferta(instalacao, controle, &url, id).is_err() {
        colheita.esquecer_link_lido(CONSULTAR, id, &url);
        return Ok(None);
    }
    let resposta = match get(&url, cookie.valor()?) {
        Ok(resposta) => resposta,
        Err(erro)
            if erro
                .status_http()
                .is_some_and(|r| matches!(r.status, 404 | 410)) =>
        {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let html = match decodificar_tela_get(instalacao, &url, resposta) {
        Ok((html, _)) => html,
        Err(erro)
            if erro
                .status_http()
                .is_some_and(|r| matches!(r.status, 404 | 410)) =>
        {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let unidade_id = id_decimal(controle, CHAVE_UNIDADE)?;
    let sistema_id = id_decimal(controle, "infra_sistema")?;
    match detalhe_direto(&html, instalacao, unidade_id, sistema_id, &unidade, id) {
        Ok(detalhe) => Ok(Some(detalhe)),
        Err(_) => {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            Ok(None)
        }
    }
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
    let campos = campos(form)?;
    ensure!(
        campos.id == item.id
            && campos.nome.trim() == item.nome
            && campos.descricao.trim() == item.descricao,
        "ID, nome ou descrição do detalhe de texto padrão divergente"
    );
    Ok(campos.conteudo)
}

fn campos(form: crate::tela_html::Elemento<'_>) -> anyhow::Result<CamposDoDetalhe> {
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
    Ok(CamposDoDetalhe {
        id: valor("hdnIdTextoPadraoInterno", "hidden")?.to_owned(),
        nome: valor("txtNome", "text")?.to_owned(),
        descricao: valor("txtDescricao", "text")?.to_owned(),
        conteudo: campo("textarea", "txaConteudo")?.texto(),
    })
}

#[cfg(test)]
fn obter_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Detalhe> {
    let instalacao = Instalacao::interpretar(origem).context("Origem do SEI não reconhecida")?;
    if let Some(detalhe) = tentar_oferta(
        url_controle,
        &instalacao,
        cookie,
        unidade,
        id,
        colheita,
        &mut get,
    )? {
        return Ok(detalhe);
    }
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

pub(super) fn obter_completo_via<V: crate::visao_do_controle::EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Detalhe> {
    let instalacao = Instalacao::interpretar(origem).context("Origem do SEI não reconhecida")?;
    if let Some(detalhe) = tentar_oferta(
        url_controle,
        &instalacao,
        cookie,
        unidade,
        id,
        colheita,
        |url, c| envio.get(url, c),
    )? {
        return Ok(detalhe);
    }
    let catalogo =
        super::catalogo_completo_via(url_controle, origem, cookie, unidade, colheita, envio)?;
    let item = catalogo
        .lista
        .itens
        .iter()
        .find(|item| item.id == id)
        .context("O ID do texto padrão não consta do catálogo da unidade ativa")?;
    let url = link_do_texto(&catalogo, item)?;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie.valor()?)?)?;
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
    let resultado = obter_completo_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        id,
        &colheita,
        &mut crate::visao_do_controle::EnvioHttps,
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
