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
    // A sigla pode repetir entre órgãos; quando publicado no link do
    // Controle, o ID da unidade ativa distingue essas linhas.
    let id_ativa = match crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual") {
        Ok(id) => Some(id),
        Err(crate::consulta_do_controlador::ErroIdDaUrl::ParametroAusente(_)) => None,
        Err(_) => return Err(ErroTroca::LinkDeTrocaDeUnidadeForaDaFormaObservada),
    };
    if tela.marcada.sigla != ativa
        || id_ativa.is_some_and(|id| id != tela.marcada.id_unidade)
    {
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
