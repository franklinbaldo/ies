use super::tela::TelaDeTroca;
use super::{ErroTroca, UnidadeOferecida, ler_tela_de_troca, link_da_troca};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ErroIdDaUrl, id_decimal};
use crate::controle_reconhecido::unidade_do_controle;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, ler_tela_via};
use crate::transporte::{self, FalhaTransporte, RespostaWeb, sessao::ReferenciasDaSessao};
use std::io::Read;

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
    ler_lista(&html, &ativa, &url).map(|tela| resultado(tela, 2))
}

pub(super) fn ler_lista(
    html: &HtmlServido,
    ativa: &str,
    url: &str,
) -> Result<TelaDeTroca, ErroTroca> {
    let tela = ler_tela_de_troca(html)?;
    if tela.filtros.iter().any(|(_, valor)| !valor.is_empty()) {
        return Err(ErroTroca::ListaDeUnidadesIncompleta);
    }
    // A sigla pode repetir entre órgãos; quando publicado no link do
    // Controle, o ID da unidade ativa distingue essas linhas.
    let id_ativa = match id_decimal(url, "infra_unidade_atual") {
        Ok(id) => Some(id),
        Err(ErroIdDaUrl::ParametroAusente(_)) => None,
        Err(_) => return Err(ErroTroca::LinkDeTrocaDeUnidadeForaDaFormaObservada),
    };
    if tela.marcada.sigla != ativa || id_ativa.is_some_and(|id| id != tela.marcada.id_unidade) {
        return Err(ErroTroca::UnidadeMarcadaDiferenteDaAtiva);
    }
    Ok(tela)
}

fn resultado(tela: TelaDeTroca, requisicoes: u8) -> Unidades {
    Unidades {
        ativa: tela.marcada,
        unidades: tela.unidades,
        requisicoes,
    }
}

fn ler_via<R: Read>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<Unidades, ErroTroca> {
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let cookie = sessao.cookie().valor()?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut requisitar = |url: &str, cookie: &str| {
        requisicoes.registrar();
        get(url, cookie)
    };
    if let Some((_, tela)) = colheita.tentar_lista(
        AcaoDoSei::InfraTrocarUnidade,
        unidade,
        |url| {
            decodificar_tela_get(&instalacao, url, requisitar(url, cookie)?)
                .map(|(html, _)| (html, url.to_owned()))
        },
        |(html, url), ativa| ler_lista(&html, ativa, &url).ok(),
    )? {
        return Ok(resultado(tela, requisicoes.total_u8()));
    }
    let controle = ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        &mut requisitar,
    )?;
    colheita.colher(&controle.html, Some(&controle.mime));
    let mut lista = listar(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        unidade,
        |url| {
            decodificar_tela_get(&instalacao, url, requisitar(url, cookie)?).map(|(html, _)| html)
        },
    )?;
    lista.requisicoes = requisicoes.total_u8();
    Ok(lista)
}

pub(crate) fn executar(cli: &crate::Cli) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let unidades = ler_via(
        &sessao,
        cli.unidade.as_deref(),
        &colheita,
        transporte::get_https,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unidade_trocar::tests_apoio::{
        ORIGEM, SCRIPT, controle, linha, tela_com, url_controle,
    };

    #[test]
    fn siglas_iguais_preservam_id_lexical_da_unidade_ativa() {
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let controle = HtmlServido::de_teste(&controle("TESTE", "007"));
        let url = url_controle("007");
        for marcada in ["007", "7"] {
            let linhas = format!(
                "{}{}",
                linha("TESTE", "007", marcada == "007"),
                linha("TESTE", "7", marcada == "7")
            );
            let html = tela_com(("TESTE", marcada), 2, &linhas, SCRIPT);
            let resultado = listar(&instalacao, &url, &controle, None, |_| {
                Ok(HtmlServido::de_teste(&html))
            });
            if marcada == "007" {
                let lista = resultado.unwrap();
                assert_eq!(lista.ativa.id_unidade, "007");
                assert_eq!(lista.unidades[1].id_unidade, "7");
                assert_eq!(lista.requisicoes, 2);
            } else {
                assert!(matches!(
                    resultado,
                    Err(ErroTroca::UnidadeMarcadaDiferenteDaAtiva)
                ));
            }
        }
    }
}
