//! Consulta do grupo de contatos pela identidade publicada na lista.
use super::{Grupo, Lista, unico, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::{self, FalhaTransporte, sessao::ReferenciasDaSessao};
use crate::{colheita_do_controle::Colheita, indice_local::IndiceLocal, instalacao::Instalacao};
use anyhow::{Context, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Args)]
pub(crate) struct GrupoContato {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Debug, Subcommand)]
enum Acao {
    /// Mostra o grupo e seus contatos
    Obter {
        /// ID publicado ou nome completo do grupo
        grupo: String,
    },
    /// Lê o cadastro ou cria um grupo com um contato existente na bancada
    Criar {
        #[command(flatten)]
        cadastro: super::criacao::Cadastro,
    },
    /// Prepara a troca de membro e a nova descrição de um grupo existente
    Alterar {
        #[command(flatten)]
        alteracao: super::alteracao::Alteracao,
    },
    /// Lê a prévia ou exclui um grupo de contatos individual na bancada
    Excluir {
        /// ID publicado na unidade, preservando zeros à esquerda
        #[arg(value_parser = super::exclusao::id_lexical)]
        id: String,
        /// Confirma exclusivamente na bancada e relê o catálogo
        #[arg(long)]
        confirmar: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct Contato {
    pub(super) id: String,
    pub(super) nome: String,
}

#[derive(Serialize)]
pub(super) struct Detalhes {
    pub(super) id: String,
    pub(super) nome: String,
    pub(super) descricao: String,
    pub(super) contatos: Vec<Contato>,
}

pub(super) fn limpo(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn escolher<'a>(lista: &'a Lista, pedido: &str) -> anyhow::Result<&'a Grupo> {
    let alvo = pedido.trim();
    ensure!(
        !alvo.is_empty(),
        "Informe o ID ou o nome do grupo de contatos"
    );
    if let Some(grupo) = lista.grupos.iter().find(|grupo| grupo.id == alvo) {
        return Ok(grupo);
    }
    let nome = limpo(alvo).to_lowercase();
    let mut achados = lista
        .grupos
        .iter()
        .filter(|g| limpo(&g.nome).to_lowercase() == nome);
    let grupo = achados.next().context("Grupo de contatos não encontrado")?;
    ensure!(
        achados.next().is_none(),
        "Nome de grupo de contatos ambíguo; use o ID"
    );
    Ok(grupo)
}

pub(super) fn campo<'d>(form: Elemento<'d>, tag: &str, nome: &str) -> anyhow::Result<Elemento<'d>> {
    unico(
        form.elementos(tag)
            .filter(|e| e.atributo("name") == Some(nome)),
    )
    .with_context(|| format!("Campo {nome} ausente ou ambíguo"))
}

pub(super) fn ler_detalhes(
    html: &HtmlServido,
    unidade: &str,
    grupo: &Grupo,
) -> anyhow::Result<Detalhes> {
    ler_detalhes_pelo_id(html, unidade, &grupo.id, Some(&grupo.nome))
}

fn ler_detalhes_pelo_id(
    html: &HtmlServido,
    unidade: &str,
    grupo_id: &str,
    nome_esperado: Option<&str>,
) -> anyhow::Result<Detalhes> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&dom, unidade)?,
        "Unidade inesperada na consulta do grupo de contatos"
    );
    ensure!(
        unico(dom.com_id("divInfraBarraLocalizacao"))
            .is_some_and(|titulo| titulo.texto().trim() == "Consultar Grupo de Contatos"),
        "Tela de consulta de grupo de contatos inesperada"
    );
    let form = crate::formulario_web::localizar_formulario(&dom, "frmGrupoContatoCadastro")?;
    let id = campo(form, "input", "hdnIdGrupoContato")?;
    ensure!(
        id.atributo("type") == Some("hidden") && id.atributo("value") == Some(grupo_id),
        "Grupo de contatos diferente do escolhido"
    );
    let nome = campo(form, "input", "txtNome")?;
    ensure!(
        nome.atributo("type") == Some("text"),
        "Campo de nome do grupo inesperado"
    );
    let nome = limpo(nome.atributo("value").context("Nome do grupo ausente")?);
    if let Some(nome_esperado) = nome_esperado {
        ensure!(
            nome == limpo(nome_esperado),
            "Nome do grupo diferente do publicado na lista"
        );
    }
    let descricao = limpo(&campo(form, "textarea", "txaDescricao")?.texto());
    let contatos = ler_contatos(form)?;
    Ok(Detalhes {
        id: grupo_id.to_owned(),
        nome,
        descricao,
        contatos,
    })
}

pub(super) fn ler_contatos(form: Elemento<'_>) -> anyhow::Result<Vec<Contato>> {
    let lista = campo(form, "select", "selContatos")?;
    ensure!(lista.presente("multiple"), "Campo de contatos inesperado");
    let mut ids = HashSet::new();
    lista
        .elementos("option")
        .map(|opcao| {
            let id = opcao
                .atributo("value")
                .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
                .context("Identidade do contato ausente")?;
            let nome = limpo(&opcao.texto());
            ensure!(
                !nome.is_empty() && ids.insert(id),
                "Contato ausente ou repetido no grupo"
            );
            Ok(Contato {
                id: id.to_owned(),
                nome,
            })
        })
        .collect()
}

#[cfg(test)]
pub(super) fn obter_com(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    esperada: Option<&str>,
    pedido: &str,
    mut get: impl FnMut(&str) -> Result<HtmlServido, FalhaTransporte>,
) -> anyhow::Result<Detalhes> {
    let (unidade, lista) = web::ler_com(instalacao, url_controle, controle, esperada, &mut get)?;
    obter_detalhes(instalacao, url_controle, &unidade, &lista, pedido, get)
}

fn obter_detalhes(
    instalacao: &Instalacao,
    url_controle: &str,
    unidade: &str,
    lista: &Lista,
    pedido: &str,
    mut get: impl FnMut(&str) -> Result<HtmlServido, FalhaTransporte>,
) -> anyhow::Result<Detalhes> {
    let grupo = escolher(lista, pedido)?;
    let contexto = web::Contexto::do_controle(instalacao, url_controle);
    ensure!(
        contexto.is_some() && contexto == web::Contexto::do_controle(instalacao, &grupo.consulta),
        "Link de consulta publicado para outro contexto de unidade"
    );
    let html = get(&grupo.consulta)?;
    ler_detalhes(&html, unidade, grupo)
}

fn obter_pela_oferta(
    instalacao: &Instalacao,
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    unidade_esperada: Option<&str>,
    id: &str,
) -> anyhow::Result<Option<(String, Detalhes)>> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    let Some((_, unidade)) =
        colheita.link_da_unidade(AcaoDoSei::GrupoContatoListar, unidade_esperada)
    else {
        return Ok(None);
    };
    let Some(url) = colheita.link(AcaoDoSei::GrupoContatoConsultar, id) else {
        return Ok(None);
    };
    if !super::ofertas::conferir(instalacao, sessao.url_do_controle(), &url, id) {
        colheita.esquecer_link_lido(AcaoDoSei::GrupoContatoConsultar, id, &url);
        return Ok(None);
    }
    let resposta = match transporte::get_https(&url, sessao.cookie().valor()?) {
        Ok(resposta) => resposta,
        Err(erro)
            if erro
                .status_http()
                .is_some_and(|r| matches!(r.status, 404 | 410)) =>
        {
            colheita.esquecer_link_lido(AcaoDoSei::GrupoContatoConsultar, id, &url);
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let (html, _) = transporte::envio_post::decodificar_tela_get(instalacao, &url, resposta)?;
    match ler_detalhes_pelo_id(&html, &unidade, id, None) {
        Ok(detalhes) => Ok(Some((unidade, detalhes))),
        Err(_) => {
            colheita.esquecer_link_lido(AcaoDoSei::GrupoContatoConsultar, id, &url);
            Ok(None)
        }
    }
}

pub(crate) fn obter(cli: &crate::Cli, args: &GrupoContato) -> anyhow::Result<()> {
    let grupo = match &args.acao {
        Acao::Obter { grupo } => grupo,
        Acao::Criar { cadastro } => return super::criacao::executar(cli, cadastro),
        Acao::Alterar { alteracao } => return super::alteracao::executar(cli, alteracao),
        Acao::Excluir { id, confirmar } => return super::exclusao::executar(cli, id, *confirmar),
    };
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let detalhes = obter_pela_oferta(
        &instalacao,
        &sessao,
        &colheita,
        cli.unidade.as_deref(),
        grupo,
    )?;
    let detalhes = if let Some((_, detalhes)) = detalhes {
        detalhes
    } else {
        let (unidade, lista, _) = web::ler_listagem_completa(
            sessao.url_do_controle(),
            sessao.origem(),
            sessao.cookie(),
            cli.unidade.as_deref(),
            &colheita,
            &mut crate::visao_do_controle::EnvioHttps,
        )?;
        super::ofertas::guardar(&indice, &sessao, &unidade, &lista.grupos);
        obter_detalhes(
            &instalacao,
            sessao.url_do_controle(),
            &unidade,
            &lista,
            grupo,
            |url| {
                transporte::envio_post::decodificar_tela_get(
                    &instalacao,
                    url,
                    transporte::get_https(url, sessao.cookie().valor()?)?,
                )
                .map(|(html, _)| html)
            },
        )?
    };
    if cli.json {
        println!("{}", serde_json::to_string(&detalhes)?);
    } else {
        println!("{} {}", detalhes.id, detalhes.nome);
        if !detalhes.descricao.is_empty() {
            println!("{}", detalhes.descricao);
        }
        for contato in detalhes.contatos {
            println!("{} {}", contato.id, contato.nome);
        }
    }
    Ok(())
}
