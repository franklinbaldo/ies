//! Paginação Infra: formulário observado, sem executar JavaScript.
//! Hipótese para grupos: o mesmo protocolo visto em blocos GO e no Todos.
//! Sem pedido explícito, não há POST; não há varredura nem restauração.
use super::{ErroGrupo, Item, Linha, conferir_unidade_publicada, ler_pagina};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::Legenda;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};

const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoUnidadeListar,
    formulario: "frmGrupoUnidadeLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraPaginaAtual"],
    campos_ocultos_reescritos: &["hdnInfraPaginaAtual"],
    campos_usuario: &["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

fn campos_da_pagina<'a>(
    html: &HtmlServido,
    indice: &'a str,
) -> anyhow::Result<Vec<(&'static str, &'a str)>> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
    let mut campos = vec![("hdnInfraPaginaAtual", indice)];
    for nome in PAGINAR.campos_usuario {
        let seletores: Vec<_> = form
            .elementos("select")
            .filter(|n| n.atributo("name") == Some(*nome))
            .collect();
        match seletores.as_slice() {
            [] => {}
            [select]
                if select
                    .elementos("option")
                    .filter(|n| n.atributo("value") == Some(indice))
                    .count()
                    == 1 =>
            {
                campos.push((*nome, indice));
            }
            _ => return Err(ErroGrupo::ListaIncompleta.into()),
        }
    }
    if campos.len() == 1 {
        return Err(ErroGrupo::ListaIncompleta.into());
    }
    Ok(campos)
}

// Índice publicado é zero-based. Na última página, a quantidade de
// linhas pode ser menor que o tamanho nominal.
fn geometria(html: &HtmlServido, legenda: &Legenda) -> anyhow::Result<(usize, usize)> {
    let Some(faixa) = &legenda.faixa else {
        return Ok((0, legenda.total));
    };
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
    let indices: Vec<_> = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some("hdnInfraPaginaAtual"))
        .collect();
    let [campo] = indices.as_slice() else {
        return Err(ErroGrupo::ListaIncompleta.into());
    };
    let indice: usize = campo
        .atributo("value")
        .ok_or(ErroGrupo::ListaIncompleta)?
        .parse()?;
    let tamanho = (faixa.inicio - 1).checked_div(indice).unwrap_or(faixa.fim);
    if tamanho == 0
        || indice.checked_mul(tamanho) != Some(faixa.inicio - 1)
        || faixa.fim != faixa.inicio.saturating_add(tamanho - 1).min(legenda.total)
    {
        return Err(ErroGrupo::ListaIncompleta.into());
    }
    Ok((indice, tamanho))
}

struct AlvoPaginacao {
    destino: usize,
    total_esperado: usize,
    tamanho: usize,
}

fn navegar<V: EnvioDoControle>(
    atual: &TelaAtual,
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    alvo: AlvoPaginacao,
    envio: &mut V,
) -> anyhow::Result<(TelaAtual, Legenda, Vec<Linha>)> {
    let AlvoPaginacao {
        destino,
        total_esperado,
        tamanho,
    } = alvo;
    let inicio = destino
        .checked_mul(tamanho)
        .and_then(|n| n.checked_add(1))
        .filter(|n| *n <= total_esperado && tamanho > 0)
        .ok_or(ErroGrupo::PaginaNaoOferecida)?;
    let indice = destino.to_string();
    let campos = campos_da_pagina(&atual.html, &indice)?;
    let tela = TelaServida {
        url: &atual.url,
        html: &atual.html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&atual.mime)
            .ok_or(ErroGrupo::ListaIncompleta)?,
    };
    let post = derivar_submissao(&PAGINAR, instalacao, &tela, Some(unidade), &campos)?;
    let url_post = post.url().to_owned();
    let mut mime_post = String::new();
    let RespostaDoEnvio::Html(proxima) =
        enviar_submissao_via(post, sessao.cookie(), |post, cookie| {
            let resposta = envio.post(post, cookie)?;
            mime_post.clone_from(&resposta.resposta.mime);
            Ok(resposta)
        })?
    else {
        return Err(ErroGrupo::ListaIncompleta.into());
    };
    conferir_unidade_publicada(&proxima, unidade)?;
    let (nova, linhas) = ler_pagina(&proxima)?;
    let fim = inicio.saturating_add(tamanho - 1).min(total_esperado);
    if nova.total != total_esperado
        || nova.faixa.as_ref().map(|f| (f.inicio, f.fim)) != Some((inicio, fim))
        || geometria(&proxima, &nova)? != (destino, tamanho)
    {
        return Err(ErroGrupo::ListaIncompleta.into());
    }
    Ok((
        TelaAtual {
            url: url_post,
            html: proxima,
            mime: mime_post,
        },
        nova,
        linhas,
    ))
}

#[allow(dead_code)]
pub(super) fn ler_observada<V: EnvioDoControle>(
    tela: TelaAtual,
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    pagina: Option<u32>,
    envio: &mut V,
) -> anyhow::Result<(String, Legenda, Vec<Linha>)> {
    ler_observada_com_alcance(tela, sessao, instalacao, unidade, pagina, false, envio)
}

pub(super) fn ler_observada_com_alcance<V: EnvioDoControle>(
    tela: TelaAtual,
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    pagina: Option<u32>,
    todas: bool,
    envio: &mut V,
) -> anyhow::Result<(String, Legenda, Vec<Linha>)> {
    conferir_unidade_publicada(&tela.html, unidade)?;
    let (legenda, linhas) = ler_pagina(&tela.html)?;
    if todas {
        if legenda.faixa.is_none() {
            return Ok((tela.url, legenda, linhas));
        }
        let total = legenda.total;
        let (inicial, tamanho) = geometria(&tela.html, &legenda)?;
        if tamanho == 0 || total == 0 {
            return Ok((tela.url, legenda, linhas));
        }
        let total_paginas = total.div_ceil(tamanho);
        let (mut atual, mut primeira) = if inicial == 0 {
            (tela, linhas)
        } else {
            let (prox, _, prim) = navegar(
                &tela,
                sessao,
                instalacao,
                unidade,
                AlvoPaginacao {
                    destino: 0,
                    total_esperado: total,
                    tamanho,
                },
                envio,
            )?;
            (prox, prim)
        };
        let mut acumuladas = Vec::new();
        let mut ids = std::collections::HashSet::new();
        let mut cur_idx = 0usize;
        for linha in std::mem::take(&mut primeira) {
            if !ids.insert(linha.item.id.clone()) {
                return Err(ErroGrupo::ListaIncompleta.into());
            }
            acumuladas.push(linha);
        }
        for idx in 1..total_paginas {
            let (prox, _, page_linhas) = navegar(
                &atual,
                sessao,
                instalacao,
                unidade,
                AlvoPaginacao {
                    destino: idx,
                    total_esperado: total,
                    tamanho,
                },
                envio,
            )?;
            atual = prox;
            cur_idx = idx;
            for linha in page_linhas {
                if !ids.insert(linha.item.id.clone()) {
                    return Err(ErroGrupo::ListaIncompleta.into());
                }
                acumuladas.push(linha);
            }
        }
        if acumuladas.len() != total {
            return Err(ErroGrupo::ListaIncompleta.into());
        }
        if cur_idx != inicial {
            let _ = navegar(
                &atual,
                sessao,
                instalacao,
                unidade,
                AlvoPaginacao {
                    destino: inicial,
                    total_esperado: total,
                    tamanho,
                },
                envio,
            )?;
        }
        return Ok((
            atual.url,
            Legenda {
                total,
                faixa: Some(crate::legenda::Faixa {
                    inicio: 1,
                    fim: total,
                }),
            },
            acumuladas,
        ));
    }
    let Some(pagina) = pagina else {
        return Ok((tela.url, legenda, linhas));
    };
    let destino = usize::try_from(pagina.checked_sub(1).ok_or(ErroGrupo::PaginaNaoOferecida)?)?;
    let (atual, tamanho) = geometria(&tela.html, &legenda)?;
    if destino == atual {
        return Ok((tela.url, legenda, linhas));
    }
    let (prox, nova, linhas) = navegar(
        &tela,
        sessao,
        instalacao,
        unidade,
        AlvoPaginacao {
            destino,
            total_esperado: legenda.total,
            tamanho,
        },
        envio,
    )?;
    Ok((prox.url, nova, linhas))
}

#[derive(serde::Serialize)]
struct Listagem {
    unidade: String,
    origem: &'static str,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<crate::legenda::Faixa>,
    itens: Vec<Item>,
}

pub(super) fn saida(unidade: String, legenda: Legenda, itens: Vec<Item>) -> serde_json::Value {
    let faixa = legenda.faixa.or_else(|| {
        (legenda.total > 0).then_some(crate::legenda::Faixa {
            inicio: 1,
            fim: legenda.total,
        })
    });
    serde_json::json!(Listagem {
        unidade,
        origem: "web",
        total_declarado: legenda.total,
        faixa_observada: faixa,
        itens,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometria_aceita_pagina_lembrada_inclusive_ultima_curta() {
        for (indice, inicio, fim) in [(0, 1, 50), (1, 51, 100), (2, 101, 103)] {
            let html = HtmlServido::de_teste(&format!(
                "<form id='frmGrupoUnidadeLista'><input name='hdnInfraPaginaAtual' value='{indice}'></form>"
            ));
            let legenda = Legenda {
                total: 103,
                faixa: Some(crate::legenda::Faixa { inicio, fim }),
            };
            assert_eq!(geometria(&html, &legenda).unwrap(), (indice, 50));
        }
    }

    #[test]
    fn geometria_recusa_indice_incoerente() {
        let html = HtmlServido::de_teste(
            "<form id='frmGrupoUnidadeLista'><input name='hdnInfraPaginaAtual' value='1'></form>",
        );
        let legenda = Legenda {
            total: 103,
            faixa: Some(crate::legenda::Faixa { inicio: 1, fim: 50 }),
        };
        assert!(geometria(&html, &legenda).is_err());
    }

    #[test]
    fn saida_distingue_faixa_observada_de_total() {
        let valor = saida(
            "PPI".to_owned(),
            Legenda {
                total: 103,
                faixa: Some(crate::legenda::Faixa {
                    inicio: 101,
                    fim: 103,
                }),
            },
            Vec::new(),
        );
        assert_eq!(valor.get("total_declarado").unwrap(), 103);
        assert_eq!(
            valor.get("faixa_observada").unwrap(),
            &serde_json::json!({"inicio":101,"fim":103})
        );
        assert!(valor.get("total").is_none());
        let vazio = saida(
            "PPI".to_owned(),
            Legenda {
                total: 0,
                faixa: None,
            },
            Vec::new(),
        );
        assert!(vazio.get("faixa_observada").is_none());
    }

    #[test]
    fn cli_pagina_explicita_deve_ser_positiva() {
        use crate::Cli;
        use clap::Parser;
        assert!(Cli::try_parse_from(["ies", "grupo-envio", "listar"]).is_ok());
        assert!(Cli::try_parse_from(["ies", "grupo-envio", "listar", "--pagina", "2"]).is_ok());
        assert!(Cli::try_parse_from(["ies", "grupo-envio", "listar", "--pagina", "0"]).is_err());
    }

    #[test]
    fn destino_de_paginacao_deve_ser_oferecido() {
        let html = HtmlServido::de_teste(
            "<form id='frmGrupoUnidadeLista'><select name='selInfraPaginacaoSuperior'><option value='0'>1</option><option value='1'>2</option></select></form>",
        );
        assert_eq!(
            campos_da_pagina(&html, "1").unwrap(),
            [
                ("hdnInfraPaginaAtual", "1"),
                ("selInfraPaginacaoSuperior", "1")
            ]
        );
        assert!(campos_da_pagina(&html, "2").is_err());
    }
}
