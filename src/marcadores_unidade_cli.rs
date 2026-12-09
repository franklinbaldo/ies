//! Leitura e troca temporária da vista do catálogo de marcadores (#880).
pub(crate) mod alterar_confirmado;
mod confirmacao;
mod criar_confirmado;
pub(crate) mod estado_confirmado;
pub(crate) mod excluir_confirmado;
mod filtro_sn;
mod listagem;

#[cfg(test)]
pub(crate) use filtro_sn::derivar as derivar_filtro_producao;
pub(crate) mod listar_processos;
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::{self, ErroCatalogo, Estado};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{self, FalhaTransporte, sessao::ReferenciasDaSessao};
use crate::url_observada::{UrlHttps, pasta};
use crate::{configuracao, controle_reconhecido, relogin_cli};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum FalhaLeitura {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] crate::erro_web::ErroCaixa),
    Catalogo(#[from] ErroCatalogo),
    UnidadeInesperada,
    #[error("Troca de vista: {0:#}")]
    TrocaDeVista(#[source] anyhow::Error),
    LinkAusente,
    LinkAmbiguo,
    LinkInvalido,
    Consulta(#[from] crate::consulta_do_controlador::ErroConsultaDoControlador),
}

impl FalhaLeitura {
    fn sessao_encerrada(&self) -> bool {
        matches!(self, Self::Transporte(erro) if erro.sessao_encerrada())
    }
}

/// A janela derivada pode omitir a barra; se a publicar, deve confirmar a unidade.
fn conferir_unidade_da_lista(html: &HtmlServido, esperada: &str) -> Result<(), FalhaLeitura> {
    let dom = arvore(html);
    if dom.com_id("lnkInfraUnidade").next().is_some()
        && crate::controle_contexto::unidade_html(&dom)?.as_deref() != Some(esperada)
    {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    Ok(())
}

/// Só o link da ação publicado pelo Controle; nunca inventa hash ou rota.
fn link_do_menu(
    html: &HtmlServido,
    servida: &str,
    instalacao: &Instalacao,
) -> Result<String, FalhaLeitura> {
    let dom = arvore(html);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, AcaoDoSei::MarcadorListar));
    let href = links.next().ok_or(FalhaLeitura::LinkAusente)?;
    if links.next().is_some() {
        return Err(FalhaLeitura::LinkAmbiguo);
    }
    url_publicada(href, servida, instalacao, AcaoDoSei::MarcadorListar)
}

/// Oferta do Controle, limitada ao mesmo sistema e à unidade da sessão.
pub(crate) fn link_para_indice(
    html: &HtmlServido,
    controle: &str,
    instalacao: &Instalacao,
) -> Option<String> {
    let sistema = crate::consulta_do_controlador::id_decimal(controle, "infra_sistema").ok()?;
    let unidade =
        crate::consulta_do_controlador::id_decimal(controle, "infra_unidade_atual").ok()?;
    let url = link_do_menu(html, controle, instalacao).ok()?;
    (crate::consulta_do_controlador::id_decimal(&url, "infra_sistema") == Ok(sistema)
        && crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual") == Ok(unidade))
    .then_some(url)
}

fn url_publicada(
    href: &str,
    servida: &str,
    instalacao: &Instalacao,
    acao: AcaoDoSei,
) -> Result<String, FalhaLeitura> {
    let consulta = href
        .strip_prefix("controlador.php?")
        .ok_or(FalhaLeitura::LinkInvalido)?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    if consulta.acao() != Ok(acao.como_na_url())
        || consulta.valores("acao_ajax").next().is_some()
        || !consulta.sem_chaves_repetidas()
        || !consulta
            .unico("infra_hash")
            .is_ok_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(FalhaLeitura::LinkInvalido);
    }
    let base = UrlHttps::interpretar(servida).ok_or(FalhaLeitura::LinkInvalido)?;
    let dir = pasta(base.caminho).ok_or(FalhaLeitura::LinkInvalido)?;
    let url = format!("https://{}/{dir}/{href}", base.host);
    let alvo = UrlHttps::interpretar(&url).ok_or(FalhaLeitura::LinkInvalido)?;
    if !instalacao.autoriza_controlador(alvo.host, alvo.caminho) {
        return Err(FalhaLeitura::LinkInvalido);
    }
    Ok(url)
}

pub(super) fn listar(unidade: Option<&str>, json_mode: bool, inativos: bool) -> anyhow::Result<()> {
    listagem::listar(unidade, json_mode, inativos)
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum FalhaPrevia {
    NomeInvalido,
    DescricaoInvalida,
    NomeJaObservado,
    FormularioNaoReconhecido,
    CorNaoOferecidaOuAmbigua,
}

fn link_novo(
    html: &HtmlServido,
    servida: &str,
    instalacao: &Instalacao,
) -> Result<String, FalhaLeitura> {
    let dom = arvore(html);
    let mut links = dom.com_id("btnNovo").map(|botao| {
        if botao.nome() != "button" || botao.atributo("type") != Some("button") {
            return Err(FalhaLeitura::LinkInvalido);
        }
        botao
            .atributo("onclick")
            .and_then(crate::sessao_login::tela::url_do_onclick)
            .ok_or(FalhaLeitura::LinkInvalido)
    });
    let href = links.next().ok_or(FalhaLeitura::LinkAusente)??;
    // A lista real repete o mesmo botão no topo e no rodapé.
    for link in links {
        if link? != href {
            return Err(FalhaLeitura::LinkAmbiguo);
        }
    }
    url_publicada(href, servida, instalacao, AcaoDoSei::MarcadorCadastrar)
}

fn cor_do_formulario(
    html: &HtmlServido,
    servida: &str,
    instalacao: &Instalacao,
    pedida: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let mut formularios = dom.com_id("frmMarcadorCadastro");
    let form = formularios
        .next()
        .ok_or(FalhaPrevia::FormularioNaoReconhecido)?;
    if formularios.next().is_some()
        || form.nome() != "form"
        || form.atributo("method") != Some("post")
    {
        return Err(FalhaPrevia::FormularioNaoReconhecido.into());
    }
    url_publicada(
        form.atributo("action")
            .ok_or(FalhaPrevia::FormularioNaoReconhecido)?,
        servida,
        instalacao,
        AcaoDoSei::MarcadorCadastrar,
    )?;
    for (tag, campo) in [
        ("input", "txtNome"),
        ("textarea", "txaDescricao"),
        ("input", "hdnStaIcone"),
        ("button", "sbmCadastrarMarcador"),
    ] {
        if form
            .elementos(tag)
            .filter(|e| e.atributo("name") == Some(campo))
            .count()
            != 1
        {
            return Err(FalhaPrevia::FormularioNaoReconhecido.into());
        }
    }
    let mut seletores = form
        .elementos("select")
        .filter(|e| e.atributo("name") == Some("selStaIcone"));
    let seletor = seletores
        .next()
        .ok_or(FalhaPrevia::FormularioNaoReconhecido)?;
    if seletores.next().is_some() {
        return Err(FalhaPrevia::FormularioNaoReconhecido.into());
    }
    let mut cores = seletor
        .elementos("option")
        .filter(|e| e.texto().trim() == pedida);
    let opcao = cores.next().ok_or(FalhaPrevia::CorNaoOferecidaOuAmbigua)?;
    if cores.next().is_some() {
        return Err(FalhaPrevia::CorNaoOferecidaOuAmbigua.into());
    }
    let codigo = opcao
        .atributo("value")
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(FalhaPrevia::CorNaoOferecidaOuAmbigua)?;
    Ok(codigo.to_owned())
}

#[derive(Serialize)]
struct ResultadoCriacao<'a> {
    unidade: &'a str,
    nome: &'a str,
    cor: &'a str,
    codigo_cor: String,
    descricao: &'a str,
    previa: bool,
    criado: bool,
    requisicoes: u8,
}

/// Prévia não abre sessão nova, não alterna filtro e não submete formulário.
pub(super) fn criar(
    unidade: Option<&str>,
    json_mode: bool,
    nome: &str,
    cor: &str,
    descricao: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    if confirmar {
        return criar_confirmado::executar(unidade, json_mode, nome, cor, descricao);
    }
    let nome = nome.trim();
    if nome.is_empty() || nome.encode_utf16().count() > 50 {
        return Err(FalhaPrevia::NomeInvalido.into());
    }
    if descricao.encode_utf16().count() > 250 {
        return Err(FalhaPrevia::DescricaoInvalida.into());
    }
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let controle = transporte::envio_post::ler_tela_do_controle(&sessao)?;
    let atual = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade.is_some_and(|esperada| esperada != atual) {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let url = link_do_menu(&controle.html, &controle.url, &controle.instalacao)?;
    let resposta = transporte::get_https(&url, sessao.cookie().valor()?)?;
    let lista = transporte::decodificar_resposta(resposta)?;
    conferir_unidade_da_lista(&lista, &atual)?;
    let observada = marcadores_unidade::ler(&lista)?;
    if observada
        .itens
        .iter()
        .any(|m| m.estado == Estado::Ativo && m.nome.to_lowercase() == nome.to_lowercase())
    {
        return Err(FalhaPrevia::NomeJaObservado.into());
    }
    let novo = link_novo(&lista, &url, &controle.instalacao)?;
    let resposta = transporte::get_https(&novo, sessao.cookie().valor()?)?;
    let formulario = transporte::decodificar_resposta(resposta)?;
    if crate::controle_contexto::unidade_html(&arvore(&formulario))?.as_deref()
        != Some(atual.as_str())
    {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let codigo = cor_do_formulario(&formulario, &novo, &controle.instalacao, cor)?;
    if json_mode {
        println!(
            "{}",
            serde_json::to_string(&ResultadoCriacao {
                unidade: &atual,
                nome,
                cor,
                codigo_cor: codigo,
                descricao,
                previa: true,
                criado: false,
                requisicoes: 3,
            })?
        );
    } else {
        println!("Prévia: criar marcador {nome} na unidade {atual}, cor {cor} (código {codigo}).");
        println!("Descrição: {descricao}");
        println!("Nenhum marcador criado; confirmação restrita à bancada sintética.");
    }
    Ok(())
}

#[cfg(test)]
mod previa_replay;

#[cfg(test)]
mod tests;
