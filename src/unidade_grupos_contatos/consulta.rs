//! Consulta do grupo de contatos pela identidade publicada na lista.
use super::{Grupo, Lista, unico, web};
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

#[derive(Debug, PartialEq, Eq, Serialize)]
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
        id.atributo("type") == Some("hidden") && id.atributo("value") == Some(grupo.id.as_str()),
        "Grupo de contatos diferente do escolhido"
    );
    let nome = campo(form, "input", "txtNome")?;
    ensure!(
        nome.atributo("type") == Some("text"),
        "Campo de nome do grupo inesperado"
    );
    let nome = limpo(nome.atributo("value").context("Nome do grupo ausente")?);
    ensure!(
        nome == limpo(&grupo.nome),
        "Nome do grupo diferente do publicado na lista"
    );
    let descricao = limpo(&campo(form, "textarea", "txaDescricao")?.texto());
    let contatos = ler_contatos(form)?;
    Ok(Detalhes {
        id: grupo.id.clone(),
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
    let (unidade, lista, _) = web::ler_listagem_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        &colheita,
        transporte::get_https,
    )?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let detalhes = obter_detalhes(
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
    )?;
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
