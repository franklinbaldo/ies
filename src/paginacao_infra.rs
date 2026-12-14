//! Paginação Infra compartilhada (`hdnInfraPaginaAtual`, `selInfraPaginacao*`,
//! `lnkInfraProximaPagina*` e `lnkInfraPaginaAnterior*`).
use crate::controle_contexto::unidade_publicada_compativel;
use crate::formulario_web::{
    OperacaoDeFormulario, RespostaDoEnvio, RespostaDoPost, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::paginacao_controle::controles_de_paginacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::CookieDaSessao;
use anyhow::{Context, ensure};
use std::collections::HashSet;
use std::io::Read;

pub(crate) const PAGINA_ATUAL: &str = "hdnInfraPaginaAtual";
const SELETORES: [&str; 2] = ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AlcanceDaLista {
    Padrao,
    Pagina(u32),
    Todas,
}

impl AlcanceDaLista {
    pub(crate) fn de_opcoes(pagina: Option<u32>, todas: bool) -> Self {
        if todas {
            Self::Todas
        } else if let Some(pagina) = pagina {
            Self::Pagina(pagina)
        } else {
            Self::Padrao
        }
    }
}

#[derive(Clone)]
pub(crate) struct TelaPaginavel {
    pub(crate) url: String,
    pub(crate) mime: String,
    pub(crate) html: HtmlServido,
}

pub(crate) struct ResultadoPaginado<T> {
    pub(crate) total_declarado: usize,
    pub(crate) faixa_observada: Option<Faixa>,
    pub(crate) pagina_atual: Option<usize>,
    pub(crate) itens: Vec<T>,
}

struct PaginaAberta<T> {
    tela: TelaPaginavel,
    indice: usize,
    legenda: Legenda,
    faixa: Faixa,
    itens: Vec<T>,
}

pub(crate) fn indice_atual(form: Elemento<'_>) -> anyhow::Result<Option<usize>> {
    let mut campos = form.com_id(PAGINA_ATUAL);
    let Some(campo) = campos.next() else {
        return Ok(None);
    };
    ensure!(
        campo.nome() == "input"
            && campo.atributo("name") == Some(PAGINA_ATUAL)
            && campo.atributo("type") == Some("hidden")
            && campos.next().is_none(),
        "Índice de página ambíguo ou inesperado"
    );
    let valor = campo
        .atributo("value")
        .context("Valor de hdnInfraPaginaAtual ausente")?
        .parse::<usize>()
        .context("Valor de hdnInfraPaginaAtual inválido")?;
    Ok(Some(valor))
}

pub(crate) fn script_corresponde(no: Elemento<'_>, atributo: &str, esperado: &str) -> bool {
    no.atributo(atributo).is_some_and(|valor| {
        valor
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .eq(esperado.chars())
    })
}

pub(crate) fn destino_direto(form: Elemento<'_>, destino: usize) -> bool {
    let valor = destino.to_string();
    SELETORES.iter().any(|id| {
        form.com_id(id).any(|no| {
            no.nome() == "select"
                && script_corresponde(
                    no,
                    "onchange",
                    "infraAcaoPaginar('=',this.value,'Infra',null);",
                )
                && no
                    .elementos("option")
                    .filter(|opcao| {
                        opcao.atributo("value") == Some(valor.as_str())
                            && !opcao.presente("disabled")
                    })
                    .count()
                    == 1
        })
    })
}

pub(crate) fn seta_adjacente(form: Elemento<'_>, voltando: bool) -> bool {
    let (id, esperado) = if voltando {
        (
            "lnkInfraPaginaAnterior",
            "infraAcaoPaginar('-',0,'Infra',null);",
        )
    } else {
        (
            "lnkInfraProximaPagina",
            "infraAcaoPaginar('+',0,'Infra',null);",
        )
    };
    ["Superior", "Inferior"].into_iter().any(|sufixo| {
        form.com_id(&format!("{id}{sufixo}"))
            .any(|no| no.nome() == "a" && script_corresponde(no, "onclick", esperado))
    })
}

fn pagina_unica_sem_paginador<T>(
    operacao: &OperacaoDeFormulario,
    tela: &TelaPaginavel,
    legenda: Legenda,
    faixa: Faixa,
    itens: Vec<T>,
    destino: Option<usize>,
) -> anyhow::Result<ResultadoPaginado<T>> {
    let dom = arvore(&tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, operacao.formulario)?;
    ensure!(
        indice_atual(form)?.is_none_or(|i| i == 0),
        "Paginador ausente com índice de página diferente de zero"
    );
    ensure!(
        destino.is_none_or(|indice| indice == 0),
        "Página solicitada não oferecida pela lista"
    );
    ensure!(
        faixa.inicio == 1
            && faixa.fim == legenda.total
            && (faixa.fim - faixa.inicio + 1) == itens.len(),
        "Faixa incompatível com a lista sem paginação"
    );
    Ok(ResultadoPaginado {
        total_declarado: legenda.total,
        faixa_observada: Some(faixa),
        pagina_atual: destino.map(|_| 1),
        itens,
    })
}

fn validar_forma_paginada<T>(
    operacao: &OperacaoDeFormulario,
    tela: TelaPaginavel,
    legenda: Legenda,
    itens: Vec<T>,
) -> anyhow::Result<PaginaAberta<T>> {
    let dom = arvore(&tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, operacao.formulario)?;
    let indice = indice_atual(form)?.context("Paginação sem hdnInfraPaginaAtual")?;
    let faixa = legenda.faixa.context("Paginação sem faixa")?;
    ensure!(
        faixa.inicio > 0
            && faixa.fim >= faixa.inicio
            && faixa.fim <= legenda.total
            && (faixa.fim - faixa.inicio + 1) == itens.len(),
        "Faixa incompatível com a página publicada"
    );
    let tamanho = (faixa.inicio - 1).checked_div(indice).unwrap_or(faixa.fim);
    ensure!(
        tamanho > 0
            && indice.checked_mul(tamanho) == Some(faixa.inicio - 1)
            && faixa.fim == faixa.inicio.saturating_add(tamanho - 1).min(legenda.total),
        "Faixa incompatível com o índice da página publicada"
    );
    Ok(PaginaAberta {
        tela,
        indice,
        legenda,
        faixa,
        itens,
    })
}

struct Contexto<'a> {
    operacao: &'a OperacaoDeFormulario,
    instalacao: &'a Instalacao,
    cookie: &'a CookieDaSessao,
    unidade: &'a str,
    total: usize,
}

fn mover_pagina<R: Read, T>(
    ctx: &Contexto<'_>,
    de: &PaginaAberta<T>,
    destino: usize,
    ler_pagina: &mut impl FnMut(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
    post: &mut impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<PaginaAberta<T>> {
    let dom = arvore(&de.tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, ctx.operacao.formulario)?;
    ensure!(
        destino_direto(form, destino)
            || (de.indice.abs_diff(destino) == 1 && seta_adjacente(form, destino < de.indice)),
        "Destino do paginador não oferecido para a página solicitada"
    );
    let indice = destino.to_string();
    let codificacao =
        codificacao_da_tela(&de.tela.mime).context("Codificação da tela não reconhecida")?;
    let servida = TelaServida {
        url: &de.tela.url,
        html: &de.tela.html,
        codificacao,
    };
    let envio = derivar_submissao(
        ctx.operacao,
        ctx.instalacao,
        &servida,
        Some(ctx.unidade),
        &[(PAGINA_ATUAL, &indice)],
    )?;
    let url = envio.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(envio, ctx.cookie, |envio, cookie| {
        let resposta = post(envio, cookie)?;
        mime.clone_from(&resposta.resposta.mime);
        Ok(resposta)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        anyhow::bail!("Paginação redirecionada inesperadamente");
    };
    ensure!(
        unidade_publicada_compativel(&arvore(&html), ctx.unidade)?,
        "Unidade inesperada na página recebida"
    );
    let (legenda, itens) = ler_pagina(&html)?;
    ensure!(
        legenda.total == ctx.total,
        "Total declarado mudou durante a paginação"
    );
    let retornada = validar_forma_paginada(
        ctx.operacao,
        TelaPaginavel { url, mime, html },
        legenda,
        itens,
    )?;
    ensure!(
        retornada.indice == destino,
        "O SEI não devolveu a página solicitada"
    );
    Ok(retornada)
}

fn ir_para_indice<R: Read, T>(
    ctx: &Contexto<'_>,
    mut atual: PaginaAberta<T>,
    destino: usize,
    ler_pagina: &mut impl FnMut(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
    post: &mut impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<PaginaAberta<T>> {
    let tamanho_pagina = if let Some(tam) = (atual.faixa.inicio - 1).checked_div(atual.indice) {
        Some(tam)
    } else {
        (atual.faixa.fim < ctx.total).then_some(atual.faixa.fim)
    };
    let ultima_indice = if atual.indice == 0 && atual.faixa.fim == ctx.total {
        0
    } else if let Some(tam) = tamanho_pagina.filter(|&t| t > 0) {
        (ctx.total - 1) / tam
    } else {
        usize::MAX
    };
    ensure!(
        destino <= ultima_indice,
        "Página solicitada não oferecida pela lista"
    );
    while atual.indice != destino {
        let dom = arvore(&atual.tela.html);
        let form = crate::formulario_web::localizar_formulario(&dom, ctx.operacao.formulario)?;
        let proximo = if destino_direto(form, destino) {
            destino
        } else if destino > atual.indice {
            atual.indice + 1
        } else {
            atual.indice - 1
        };
        let anterior_faixa = atual.faixa;
        let indice_antes = atual.indice;
        let seguinte = mover_pagina(ctx, &atual, proximo, ler_pagina, post)?;
        if proximo == indice_antes + 1 {
            ensure!(
                anterior_faixa.fim.checked_add(1) == Some(seguinte.faixa.inicio),
                "Faixa descontínua ao avançar página"
            );
        } else if indice_antes == proximo + 1 {
            ensure!(
                seguinte.faixa.fim.checked_add(1) == Some(anterior_faixa.inicio),
                "Faixa descontínua ao voltar página"
            );
        }
        atual = seguinte;
    }
    Ok(atual)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn coletar_alcance<R: Read, T>(
    operacao: &OperacaoDeFormulario,
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    alcance: AlcanceDaLista,
    tela: TelaPaginavel,
    legenda: Legenda,
    itens: Vec<T>,
    mut ler_pagina: impl FnMut(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
    mut post: impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
    id_item: Option<fn(&T) -> &str>,
) -> anyhow::Result<ResultadoPaginado<T>> {
    match alcance {
        AlcanceDaLista::Padrao => {
            if let Some(faixa) = &legenda.faixa {
                ensure!(
                    faixa.inicio > 0
                        && faixa.fim >= faixa.inicio
                        && faixa.fim <= legenda.total
                        && (faixa.fim - faixa.inicio + 1) == itens.len(),
                    "Faixa incompatível com a lista"
                );
            } else {
                ensure!(
                    itens.len() == legenda.total,
                    "Total incompatível com a lista"
                );
            }
            Ok(ResultadoPaginado {
                total_declarado: legenda.total,
                faixa_observada: legenda.faixa,
                pagina_atual: None,
                itens,
            })
        }
        AlcanceDaLista::Pagina(pagina) => {
            let destino = usize::try_from(pagina)
                .ok()
                .and_then(|p| p.checked_sub(1))
                .context("Número de página inválido")?;
            let Some(faixa) = legenda.faixa else {
                ensure!(
                    destino == 0 && !controles_de_paginacao(&tela.html),
                    "Página solicitada não oferecida pela lista"
                );
                ensure!(
                    itens.len() == legenda.total,
                    "Total incompatível com a lista"
                );
                return Ok(ResultadoPaginado {
                    total_declarado: legenda.total,
                    faixa_observada: None,
                    pagina_atual: Some(1),
                    itens,
                });
            };
            if !controles_de_paginacao(&tela.html) {
                return pagina_unica_sem_paginador(
                    operacao,
                    &tela,
                    legenda,
                    faixa,
                    itens,
                    Some(destino),
                );
            }
            let ctx = Contexto {
                operacao,
                instalacao,
                cookie,
                unidade,
                total: legenda.total,
            };
            let inicial = validar_forma_paginada(operacao, tela, legenda, itens)?;
            let escolhida = ir_para_indice(&ctx, inicial, destino, &mut ler_pagina, &mut post)?;
            Ok(ResultadoPaginado {
                total_declarado: escolhida.legenda.total,
                faixa_observada: Some(escolhida.faixa),
                pagina_atual: Some(escolhida.indice + 1),
                itens: escolhida.itens,
            })
        }
        AlcanceDaLista::Todas => {
            let Some(faixa) = legenda.faixa else {
                ensure!(
                    !controles_de_paginacao(&tela.html),
                    "Paginador presente sem faixa na legenda"
                );
                ensure!(
                    itens.len() == legenda.total,
                    "Total incompatível com a lista"
                );
                return Ok(ResultadoPaginado {
                    total_declarado: legenda.total,
                    faixa_observada: None,
                    pagina_atual: None,
                    itens,
                });
            };
            if !controles_de_paginacao(&tela.html) {
                return pagina_unica_sem_paginador(operacao, &tela, legenda, faixa, itens, None);
            }
            let total = legenda.total;
            let ctx = Contexto {
                operacao,
                instalacao,
                cookie,
                unidade,
                total,
            };
            let inicial = validar_forma_paginada(operacao, tela, legenda, itens)?;
            let indice_inicial = inicial.indice;
            let faixa_inicial = (inicial.faixa.inicio, inicial.faixa.fim);
            let mut atual = ir_para_indice(&ctx, inicial, 0, &mut ler_pagina, &mut post)?;
            let mut todos = Vec::with_capacity(total);
            let mut ids = HashSet::new();
            loop {
                for item in std::mem::take(&mut atual.itens) {
                    if let Some(id_fn) = id_item {
                        ensure!(
                            ids.insert(id_fn(&item).to_owned()),
                            "Item repetido entre páginas"
                        );
                    }
                    todos.push(item);
                }
                if atual.faixa.fim == total {
                    break;
                }
                let proximo = atual.indice + 1;
                let faixa_antes = atual.faixa;
                let seguinte = mover_pagina(&ctx, &atual, proximo, &mut ler_pagina, &mut post)?;
                ensure!(
                    faixa_antes.fim.checked_add(1) == Some(seguinte.faixa.inicio),
                    "Faixa descontínua ao avançar todas as páginas"
                );
                atual = seguinte;
            }
            ensure!(todos.len() == total, "Lista paginada incompleta");
            let restaurada =
                ir_para_indice(&ctx, atual, indice_inicial, &mut ler_pagina, &mut post)?;
            ensure!(
                (restaurada.faixa.inicio, restaurada.faixa.fim) == faixa_inicial,
                "Página inicial da sessão não restaurada"
            );
            Ok(ResultadoPaginado {
                total_declarado: total,
                faixa_observada: Some(Faixa {
                    inicio: 1,
                    fim: total,
                }),
                pagina_atual: None,
                itens: todos,
            })
        }
    }
}

#[cfg(test)]
#[path = "paginacao_infra/tests.rs"]
mod tests;
