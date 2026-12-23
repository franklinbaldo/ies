//! Fachada interna de Textos Padrão para outros domínios da CLI (como
//! `ies repo`), reaproveitando o transporte, a colheita e as conferências de
//! unidade/releitura já implementadas neste módulo.
use super::{alteracao, catalogo_completo_via, criacao, detalhe};
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::{Escrita, exigir};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioHttps;
use anyhow::Context;

/// Resumo de um texto padrão listado na unidade ativa.
#[derive(Clone, Debug)]
pub(crate) struct TextoPadraoResumo {
    pub(crate) id: String,
    pub(crate) nome: String,
    pub(crate) descricao: String,
}

/// Lista todos os textos padrão da unidade ativa, devolvendo
/// `(host, unidade_resolvida, itens)`.
pub(crate) fn listar_textos_padrao(
    unidade: Option<&str>,
) -> anyhow::Result<(String, String, Vec<TextoPadraoResumo>)> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let catalogo = catalogo_completo_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        &mut EnvioHttps,
    )?;
    let host = catalogo.instalacao.host().to_owned();
    let unidade_resolvida = catalogo.lista.unidade;
    let itens = catalogo
        .lista
        .itens
        .into_iter()
        .map(|item| TextoPadraoResumo {
            id: item.id,
            nome: item.nome,
            descricao: item.descricao,
        })
        .collect();
    Ok((host, unidade_resolvida, itens))
}

/// Busca um texto padrão pelo nome exato na unidade ativa e lê seu HTML.
/// Devolve `None` se nenhum item tiver esse nome; falha se houver homônimos.
pub(crate) fn obter_conteudo_por_nome(
    unidade: Option<&str>,
    nome: &str,
) -> anyhow::Result<Option<(String, String, String, String)>> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).context("Origem do SEI não reconhecida")?;
    let host = instalacao.host().to_owned();
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let catalogo = catalogo_completo_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        &mut EnvioHttps,
    )?;
    let unidade_resolvida = catalogo.lista.unidade.clone();
    let mut matches = catalogo.lista.itens.iter().filter(|item| item.nome == nome);
    let Some(item) = matches.next() else {
        return Ok(None);
    };
    anyhow::ensure!(
        matches.next().is_none(),
        "Há mais de um texto padrão com o nome '{nome}' na unidade {unidade_resolvida}"
    );
    let id = item.id.clone();
    let lido = detalhe::obter_completo_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        Some(&unidade_resolvida),
        &id,
        &colheita,
        &mut EnvioHttps,
    )?;
    Ok(Some((host, unidade_resolvida, lido.id, lido.conteudo_html)))
}

/// Cria um texto padrão na unidade ativa com o conteúdo HTML informado.
/// Retorna `true` quando confirmado e gravado (releitura aprovada).
pub(crate) fn criar_texto_padrao(
    unidade: Option<&str>,
    nome: &str,
    descricao: &str,
    conteudo_html: &str,
    confirmar: bool,
) -> anyhow::Result<bool> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        exigir(Escrita::TextoPadraoCriar, sessao.origem())?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let pedido = criacao::Pedido {
        alvo: None,
        nome,
        descricao,
        conteudo_html,
        confirmar,
    };
    let resultado = criacao::cadastrar_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &pedido,
        &colheita,
        &mut EnvioHttps,
    )?;
    Ok(resultado.id.is_some())
}

/// Altera apenas o conteúdo HTML de um texto padrão existente na unidade ativa.
/// Retorna `true` quando confirmado e gravado (releitura aprovada).
pub(crate) fn alterar_texto_padrao(
    unidade: Option<&str>,
    id: &str,
    conteudo_html: &str,
    confirmar: bool,
) -> anyhow::Result<bool> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        exigir(Escrita::TextoPadraoAlterar, sessao.origem())?;
    }
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let args = alteracao::AlterarArgs {
        id: id.to_owned(),
        nome: None,
        descricao: None,
        conteudo_arquivo: None,
        confirmar,
    };
    let entrada = alteracao::EntradaValidada {
        nome: None,
        descricao: None,
        conteudo: Some(conteudo_html.to_owned()),
    };
    let resultado = alteracao::alterar_via(
        &sessao,
        unidade,
        &args,
        &entrada,
        &colheita,
        &mut EnvioHttps,
    )?;
    Ok(resultado.id.is_some())
}
