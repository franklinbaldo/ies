//! Conclusão individual de bloco de assinatura, exclusivamente na bancada.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::{Cli, configuracao, controle_reconhecido, transporte};

mod confirmacao;
mod derivacao;
pub(super) mod filtro;
mod recibo;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroConclusao {
    Leitura(#[from] FalhaLeitura),
    OrigemNaoSintetica,
    EstadoNaoGerado,
    OfertaDeConclusaoAusenteOuAmbigua,
}

#[derive(serde::Serialize)]
struct Previa {
    unidade: String,
    bloco: BlocoLido,
    alterado: bool,
}

fn projetar(
    html: &HtmlServido,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> Result<(BlocoLido, String), ErroConclusao> {
    let lido = bloco::ler_lista(html, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    let item = lido
        .lista
        .itens
        .iter()
        .find(|item| item.numero == numero)
        .ok_or(FalhaLeitura::from(
            bloco::ErroBloco::BlocoNaoEncontradoNaPagina,
        ))?;
    if !matches!(
        item.estado,
        EstadoDoBloco::Gerado | EstadoDoBloco::Retornado
    ) {
        return Err(ErroConclusao::EstadoNaoGerado);
    }
    let href = lido.href_do_bloco(numero).map_err(FalhaLeitura::from)?;
    bloco::resolver_link(
        instalacao,
        url,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )
    .map_err(FalhaLeitura::from)?;
    let dom = arvore(html);
    let tabela = dom
        .com_id("tblBlocos")
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(href))
    });
    let linha = linhas
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    if linhas.next().is_some() {
        return Err(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua);
    }
    let esperado = format!("acaoConcluir('{numero}');");
    let mut ofertas = linha.elementos("a").filter(|a| {
        a.atributo("onclick")
            .is_some_and(|v| v.contains("acaoConcluir"))
    });
    let oferta = ofertas
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    if oferta.atributo("onclick") != Some(esperado.as_str()) || ofertas.next().is_some() {
        return Err(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua);
    }
    let action = oferta
        .atributo("href")
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    bloco::resolver_link(
        instalacao,
        url,
        action,
        AcaoDoSei::BlocoAssinaturaConcluirSintetico,
        None,
    )
    .map_err(FalhaLeitura::from)?;
    Ok((item.clone(), action.to_owned()))
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Previa> {
    if sessao.origem() != "https://sei.test/sei" {
        return Err(ErroConclusao::OrigemNaoSintetica.into());
    }
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )
    .map_err(FalhaLeitura::from)?;
    let unidade =
        controle_reconhecido::unidade_do_controle(&controle.html).map_err(FalhaLeitura::from)?;
    if unidade_esperada
        .is_some_and(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") != unidade)
    {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let url = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )
    .map_err(FalhaLeitura::from)?;
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let html = transporte::decodificar_resposta(resposta)?;
    let (mut bloco, action) = projetar(&html, &controle.instalacao, &url, numero)?;
    let submissao = derivacao::derivar(
        &controle.instalacao,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        &unidade,
        numero,
        &action,
    )?;
    if confirmar {
        confirmacao::executar(sessao, &unidade, &bloco, submissao, envio)?;
        bloco.estado = EstadoDoBloco::Concluido;
    }
    Ok(Previa {
        unidade,
        bloco,
        alterado: confirmar,
    })
}

pub(super) fn executar(cli: &Cli, numero: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let previa = executar_via(
        &sessao,
        cli.unidade.as_deref(),
        numero,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if previa.alterado {
        println!(
            "IES: bloco {} concluído na unidade {} (bancada sintética).",
            previa.bloco.numero, previa.unidade
        );
    } else {
        println!(
            "IES: prévia de conclusão do bloco {} na unidade {}. Nada alterado.",
            previa.bloco.numero, previa.unidade
        );
    }
    Ok(())
}
