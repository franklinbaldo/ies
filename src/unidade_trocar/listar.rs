use super::{ErroTroca, UnidadeOferecida, ler_tela_de_troca, link_da_troca};
use crate::controle_reconhecido::unidade_do_controle;
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use crate::transporte::{self, sessao::ReferenciasDaSessao};

#[cfg(test)]
mod acervo;

#[derive(serde::Serialize)]
struct Unidades {
    ativa: UnidadeOferecida,
    unidades: Vec<UnidadeOferecida>,
    requisicoes: u8,
}

fn listar(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    esperada: Option<&str>,
    consultar: impl FnOnce(&str) -> Result<HtmlServido, transporte::FalhaTransporte>,
) -> Result<Unidades, ErroTroca> {
    let ativa = unidade_do_controle(controle)?;
    if esperada.is_some_and(|unidade| unidade != ativa) {
        return Err(ErroTroca::UnidadeExibidaDiferenteDaSolicitada);
    }
    let url = link_da_troca(instalacao, url_controle, controle)?;
    let html = consultar(&url)?;
    let tela = ler_tela_de_troca(&html)?;
    if tela.filtros.iter().any(|(_, valor)| !valor.is_empty()) {
        return Err(ErroTroca::ListaDeUnidadesIncompleta);
    }
    if tela.marcada.sigla != ativa {
        return Err(ErroTroca::UnidadeMarcadaDiferenteDaAtiva);
    }
    Ok(Unidades {
        ativa: tela.marcada,
        unidades: tela.unidades,
        requisicoes: 2,
    })
}

pub(crate) fn executar(cli: &crate::Cli) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let controle = transporte::envio_post::ler_tela_do_controle(&sessao)?;
    let unidades = listar(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        cli.unidade.as_deref(),
        |url| {
            transporte::decodificar_resposta(transporte::get_https(url, sessao.cookie().valor()?)?)
        },
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&unidades)?);
    } else {
        for item in unidades.unidades {
            let estado = if item == unidades.ativa {
                " (ativa)"
            } else {
                ""
            };
            println!(
                "{}\t{}\t{}{estado}",
                item.id_unidade, item.sigla, item.descricao
            );
        }
    }
    Ok(())
}
