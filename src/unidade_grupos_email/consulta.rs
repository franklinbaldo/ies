//! Detalhes acessíveis pelo link assinado da linha do grupo escolhido.
use super::{Grupo, Lista, limpo};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::id_decimal;
use crate::instalacao::Instalacao;
use crate::tela_html::{Documento, Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use crate::{colheita_do_controle::Colheita, indice_local::IndiceLocal};
use anyhow::{Context, ensure};
use clap::{Args, Subcommand};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

const ACAO: AcaoDoSei = AcaoDoSei::GrupoEmailConsultar;
pub(super) const CHAVE: &str = "id_grupo_email";

#[derive(Debug, Args)]
pub(crate) struct GrupoEmail {
    #[command(subcommand)]
    acao: GrupoEmailAcao,
}

#[derive(Debug, Subcommand)]
enum GrupoEmailAcao {
    /// Prévia da alteração. Com --confirmar, envia uma única vez
    Alterar(super::criacao::AlterarArgs),
    /// Prévia do cadastro. Com --confirmar, envia uma única vez
    Criar(super::criacao::CriarArgs),
    /// Prévia de exclusão. Com --confirmar, envia uma única vez
    Excluir {
        #[arg(value_parser = super::criacao::id_da_cli)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Mostra um grupo da unidade e seus endereços de e-mail
    Obter {
        /// ID publicado ou nome completo do grupo
        grupo: String,
    },
}

#[derive(Serialize)]
pub(super) struct Email {
    id: String,
    pub(super) email: String,
    pub(super) descricao: String,
}

#[derive(Serialize)]
pub(super) struct Detalhes {
    pub(super) id: String,
    pub(super) nome: String,
    pub(super) descricao: String,
    pub(super) emails: Vec<Email>,
}

fn escolher<'a>(lista: &'a Lista, pedido: &str) -> anyhow::Result<&'a Grupo> {
    ensure!(
        !lista.paginada && lista.itens.len() == lista.total_declarado,
        "A consulta exige a lista de grupos de e-mail completa em uma página"
    );
    let alvo = pedido.trim();
    ensure!(
        !alvo.is_empty(),
        "Informe o ID ou o nome do grupo de e-mail"
    );
    if let Some(grupo) = lista.itens.iter().find(|grupo| grupo.id == alvo) {
        return Ok(grupo);
    }
    let nome = limpo(alvo).to_lowercase();
    let mut achados = lista.itens.iter().filter(|g| g.nome.to_lowercase() == nome);
    let grupo = achados.next().context("Grupo de e-mail não encontrado")?;
    ensure!(
        achados.next().is_none(),
        "Nome de grupo de e-mail ambíguo; use o ID"
    );
    Ok(grupo)
}

pub(super) fn colher_ofertas(lista: &Lista, instalacao: &Instalacao, colheita: &Colheita<'_>) {
    if lista.paginada || lista.itens.len() != lista.total_declarado {
        return;
    }
    for grupo in &lista.itens {
        if let Ok(url) = url_da_linha(instalacao, grupo) {
            colheita.guardar_menu_contextual(ACAO, &url, &grupo.id);
        }
    }
}

pub(super) fn colher_oferta_confirmada(
    lista: &Lista,
    instalacao: &Instalacao,
    grupo: &Grupo,
    colheita: &Colheita<'_>,
) {
    if lista.paginada
        || lista.itens.len() != lista.total_declarado
        || lista
            .itens
            .iter()
            .filter(|item| item.id == grupo.id)
            .count()
            != 1
    {
        return;
    }
    if let Ok(url) = url_da_linha(instalacao, grupo) {
        colheita.guardar_menu_contextual(ACAO, &url, &grupo.id);
    }
}

pub(super) fn campo<'d>(
    form: Elemento<'d>,
    tag: &str,
    nome: &'static str,
    tipo: Option<&str>,
) -> anyhow::Result<Elemento<'d>> {
    let mut campos = form
        .elementos(tag)
        .filter(|n| n.atributo("name") == Some(nome));
    let campo = campos
        .next()
        .with_context(|| format!("Campo {nome} ausente"))?;
    ensure!(
        campos.next().is_none() && tipo.is_none_or(|t| campo.atributo("type") == Some(t)),
        "Campo {nome} inesperado"
    );
    Ok(campo)
}

pub(super) fn enderecos(valor: &str) -> anyhow::Result<Vec<Email>> {
    let mut ids = HashSet::new();
    valor
        .split('¥')
        .filter(|item| !item.is_empty())
        .map(|item| {
            let campos: Vec<_> = item.split('±').map(str::trim).collect();
            let [id, email, descricao] = campos.as_slice() else {
                anyhow::bail!("Endereço de grupo de e-mail malformado");
            };
            ensure!(
                !id.is_empty() && !email.is_empty() && ids.insert(*id),
                "Identidade do endereço de grupo de e-mail inválida"
            );
            Ok(Email {
                id: (*id).to_owned(),
                email: (*email).to_owned(),
                descricao: limpo(descricao),
            })
        })
        .collect()
}

pub(super) fn ler_detalhes(
    html: &HtmlServido,
    unidade: &str,
    grupo: &Grupo,
) -> anyhow::Result<Detalhes> {
    let dom = arvore(html);
    ler_campos(formulario_dos_detalhes(&dom, unidade)?, grupo)
}

fn formulario_dos_detalhes<'a>(dom: &'a Documento, unidade: &str) -> anyhow::Result<Elemento<'a>> {
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(dom, unidade)?,
        "Unidade inesperada na consulta de grupo de e-mail"
    );
    let mut titulos = dom.com_id("divInfraBarraLocalizacao");
    ensure!(
        titulos
            .next()
            .is_some_and(|titulo| super::texto(titulo) == "Consultar Grupo de E-mail")
            && titulos.next().is_none(),
        "Tela de consulta de grupo de e-mail inesperada"
    );
    Ok(crate::formulario_web::localizar_formulario(
        dom,
        "frmGrupoCadastro",
    )?)
}

pub(super) fn ler_campos(form: Elemento<'_>, grupo: &Grupo) -> anyhow::Result<Detalhes> {
    ler_campos_do_id(form, &grupo.id, Some(&grupo.nome))
}

fn ler_campos_do_id(
    form: Elemento<'_>,
    grupo_id: &str,
    nome_da_lista: Option<&str>,
) -> anyhow::Result<Detalhes> {
    let id = campo(form, "input", "hdnIdGrupoEmail", Some("hidden"))?.atributo("value");
    ensure!(
        id == Some(grupo_id),
        "Grupo de e-mail diferente do escolhido"
    );
    let nome = limpo(
        campo(form, "input", "txtNome", Some("text"))?
            .atributo("value")
            .context("Nome de grupo de e-mail ausente")?,
    );
    ensure!(
        nome_da_lista.is_none_or(|esperado| nome == esperado),
        "Nome de grupo de e-mail diferente do publicado na lista"
    );
    let descricao = super::texto(campo(form, "textarea", "txaDescricao", None)?);
    let emails = enderecos(
        campo(form, "input", "hdnEnderecosEletronicos", Some("hidden"))?
            .atributo("value")
            .context("Endereços de grupo de e-mail ausentes")?,
    )?;
    Ok(Detalhes {
        id: grupo_id.to_owned(),
        nome,
        descricao,
        emails,
    })
}

pub(super) fn obter_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    pedido: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Detalhes> {
    let instalacao = Instalacao::interpretar(origem).context("Origem do SEI não reconhecida")?;
    if let Some(detalhes) = oferta_por_id(
        &instalacao,
        url_controle,
        cookie,
        unidade_pedida,
        pedido.trim(),
        colheita,
        &mut get,
    )? {
        return Ok(detalhes);
    }
    let lista = super::ler_listagem_via(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        &mut get,
    )?;
    let grupo = escolher(&lista, pedido)?;
    consultar_linha(&instalacao, &lista.unidade, grupo, cookie, get)
}

fn mesmo_escopo(url: &str, controle: &str) -> bool {
    ["infra_sistema", "infra_unidade_atual"]
        .into_iter()
        .all(|chave| id_decimal(url, chave).is_ok_and(|id| id_decimal(controle, chave) == Ok(id)))
}

fn oferta_por_id<R: Read>(
    instalacao: &Instalacao,
    controle: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    get: impl FnOnce(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Option<Detalhes>> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    let Some((_, unidade)) = colheita.link_da_unidade(AcaoDoSei::GrupoEmailListar, unidade_pedida)
    else {
        return Ok(None);
    };
    let Some(url) = colheita.link(ACAO, id) else {
        return Ok(None);
    };
    if id_decimal(&url, CHAVE) == Ok(id) && mesmo_escopo(&url, controle) {
        match decodificar_tela_get(instalacao, &url, get(&url, cookie.valor()?)?) {
            Ok((html, _)) => {
                let dom = arvore(&html);
                if crate::controle_contexto::unidade_html(&dom)
                    .ok()
                    .flatten()
                    .as_deref()
                    == Some(unidade.as_str())
                    && let Ok(form) = formulario_dos_detalhes(&dom, &unidade)
                    && form
                        .atributo("action")
                        .is_some_and(|action| mesmo_escopo(action, controle))
                    && let Ok(detalhes) = ler_campos_do_id(form, id, None)
                {
                    return Ok(Some(detalhes));
                }
            }
            Err(erro)
                if erro
                    .status_http()
                    .is_some_and(|r| matches!(r.status, 404 | 410)) => {}
            Err(erro) => return Err(erro.into()),
        }
    }
    colheita.esquecer_link_lido(ACAO, id, &url);
    Ok(None)
}

pub(super) fn consultar_linha<R: Read>(
    instalacao: &Instalacao,
    unidade: &str,
    grupo: &Grupo,
    cookie: &CookieDaSessao,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Detalhes> {
    let url = url_da_linha(instalacao, grupo)?;
    let html = transporte::decodificar_resposta(get(&url, cookie.valor()?)?)?;
    ler_detalhes(&html, unidade, grupo)
}

fn url_da_linha(instalacao: &Instalacao, grupo: &Grupo) -> anyhow::Result<String> {
    let [href] = grupo.links_de_consulta.as_slice() else {
        anyhow::bail!("A linha do grupo de e-mail precisa oferecer um único link de consulta");
    };
    Ok(conferir_endereco_relativo_por(
        instalacao, href, ACAO, CHAVE, &grupo.id,
    )?)
}

pub(crate) fn executar(cli: &crate::Cli, args: &GrupoEmail) -> anyhow::Result<()> {
    let grupo = match &args.acao {
        GrupoEmailAcao::Alterar(args) => return super::criacao::alterar(cli, args),
        GrupoEmailAcao::Criar(args) => return super::criacao::executar(cli, args),
        GrupoEmailAcao::Excluir { id, confirmar } => {
            return super::exclusao::executar(cli, id, *confirmar);
        }
        GrupoEmailAcao::Obter { grupo } => grupo,
    };
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let detalhes = obter_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        grupo,
        &colheita,
        transporte::get_https,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&detalhes)?);
    } else {
        println!("{} {}", detalhes.id, detalhes.nome);
        if !detalhes.descricao.is_empty() {
            println!("{}", detalhes.descricao);
        }
        for email in detalhes.emails {
            println!("{} {}", email.email, email.descricao);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "consulta_acervo.rs"]
mod acervo;
