//! Paginação Infra compartilhada para catálogos de unidade (`hdnInfraPaginaAtual`).
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};
use anyhow::{Context, ensure};
use std::collections::HashSet;

const PAGINA: &str = "hdnInfraPaginaAtual";
const SELETORES: [&str; 2] = ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"];

#[derive(Clone, Copy)]
pub(crate) struct PedidoPaginacao {
    pub(crate) acao: AcaoDoSei,
    pub(crate) formulario: &'static str,
}

impl PedidoPaginacao {
    fn operacao(self) -> OperacaoDeFormulario {
        OperacaoDeFormulario {
            acao: self.acao,
            formulario: self.formulario,
            envio: EnvioDoFormulario::SubmitPorScript,
            campos_ocultos_exigidos: &[PAGINA],
            campos_ocultos_reescritos: &[PAGINA],
            campos_usuario: &SELETORES,
            resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
            unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
            efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
                o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
            },
        }
    }
}

pub(crate) struct PaginacaoCompleta<T> {
    pub(crate) itens: Vec<T>,
    pub(crate) faixa_observada: Option<Faixa>,
    pub(crate) paginas: Vec<TelaAtual>,
    pub(crate) pagina_do_item: Vec<usize>,
    pub(crate) requisicoes: u8,
}

pub(crate) struct PaginacaoAlcance<T> {
    pub(crate) itens: Vec<T>,
    pub(crate) faixa_observada: Option<Faixa>,
    pub(crate) pagina_atual: Option<usize>,
    pub(crate) requisicoes: u8,
}

struct Pagina<T> {
    tela: TelaAtual,
    indice: usize,
    faixa: Faixa,
    itens: Vec<T>,
}

struct Contexto<'a, F> {
    pedido: PedidoPaginacao,
    instalacao: &'a Instalacao,
    cookie: &'a CookieDaSessao,
    unidade: &'a str,
    total: usize,
    ler_pagina: F,
}

fn conferir_forma<T>(
    formulario: &str,
    tela: TelaAtual,
    legenda: Legenda,
    itens: Vec<T>,
) -> anyhow::Result<Pagina<T>> {
    let dom = arvore(&tela.html);
    let form = localizar_formulario(&dom, formulario)?;
    let mut campos = form.com_id(PAGINA);
    let indice = campos
        .next()
        .filter(|n| {
            n.nome() == "input"
                && n.atributo("name") == Some(PAGINA)
                && n.atributo("type") == Some("hidden")
        })
        .and_then(|campo| campo.atributo("value"))
        .and_then(|v| v.parse::<usize>().ok())
        .context("Índice de paginação ausente ou inválido")?;
    ensure!(campos.next().is_none(), "Índice de paginação ambíguo");
    let faixa = legenda.faixa.context("Página do catálogo sem faixa")?;
    let tamanho = (faixa.inicio - 1).checked_div(indice).unwrap_or(faixa.fim);
    ensure!(
        tamanho > 0
            && indice.checked_mul(tamanho) == Some(faixa.inicio - 1)
            && faixa.fim == faixa.inicio.saturating_add(tamanho - 1).min(legenda.total),
        "Faixa incompatível com a página publicada"
    );
    Ok(Pagina {
        tela,
        indice,
        faixa,
        itens,
    })
}

fn opcao_ativa(seletor: Elemento<'_>) -> anyhow::Result<&str> {
    ensure!(
        !seletor.presente("multiple") && !seletor.presente("disabled"),
        "Seletor de paginação inesperado"
    );
    let mut opcoes = seletor.elementos("option");
    let primeira = opcoes.next().context("Opções de paginação ausentes")?;
    let mut selecionadas = std::iter::once(primeira)
        .chain(opcoes)
        .filter(|n| n.presente("selected"));
    let opcao = selecionadas.next().unwrap_or(primeira);
    ensure!(
        selecionadas.next().is_none() && !opcao.presente("disabled"),
        "Opção de paginação ambígua"
    );
    opcao
        .atributo("value")
        .context("Valor do seletor de paginação ausente")
}

fn script(no: Elemento<'_>, atributo: &str, esperado: &str) -> bool {
    no.atributo(atributo).is_some_and(|valor| {
        valor
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .eq(esperado.chars())
    })
}

fn destino_direto(form: Elemento<'_>, destino: usize) -> bool {
    let valor = destino.to_string();
    SELETORES.iter().any(|id| {
        form.com_id(id).any(|no| {
            no.nome() == "select"
                && script(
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

fn seta_publicada(form: Elemento<'_>, voltando: bool) -> bool {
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
            .any(|no| no.nome() == "a" && script(no, "onclick", esperado))
    })
}

fn campos<'a>(form: Elemento<'a>, indice: &'a str) -> anyhow::Result<Vec<(&'static str, &'a str)>> {
    let mut campos = vec![(PAGINA, indice)];
    for nome in SELETORES {
        let mut nos = form
            .descendentes()
            .filter(|no| no.atributo("name") == Some(nome));
        let Some(no) = nos.next() else {
            continue;
        };
        ensure!(nos.next().is_none(), "Controle de paginação repetido");
        if no.presente("disabled") {
            continue;
        }
        ensure!(no.nome() == "select", "Controle de paginação inesperado");
        campos.push((nome, opcao_ativa(no)?));
    }
    Ok(campos)
}

fn mover<T, V, F>(
    ctx: &Contexto<'_, F>,
    de: &Pagina<T>,
    destino: usize,
    envio: &mut V,
    requisicoes: &mut u8,
) -> anyhow::Result<Pagina<T>>
where
    V: EnvioDoControle,
    F: Fn(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
{
    let dom = arvore(&de.tela.html);
    let form = localizar_formulario(&dom, ctx.pedido.formulario)?;
    ensure!(
        destino_direto(form, destino)
            || (de.indice.abs_diff(destino) == 1 && seta_publicada(form, destino < de.indice)),
        "Destino do paginador ausente"
    );
    let indice = destino.to_string();
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&de.tela.mime)
        .context("Codificação da página do catálogo não reconhecida")?;
    let tela = TelaServida {
        url: &de.tela.url,
        html: &de.tela.html,
        codificacao,
    };
    let operacao = ctx.pedido.operacao();
    let submissao: SubmissaoDerivada = derivar_submissao(
        &operacao,
        ctx.instalacao,
        &tela,
        Some(ctx.unidade),
        &campos(form, &indice)?,
    )?;
    let url = submissao.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(submissao, ctx.cookie, |sub, ck| {
        *requisicoes = requisicoes.saturating_add(1);
        let resp = envio.post(sub, ck)?;
        mime.clone_from(&resp.resposta.mime);
        Ok(resp)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        anyhow::bail!("Paginação do catálogo redirecionada");
    };
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), ctx.unidade)?,
        "Unidade inesperada na paginação do catálogo"
    );
    let (legenda, itens) = (ctx.ler_pagina)(&html)?;
    ensure!(
        legenda.total == ctx.total,
        "Total do catálogo mudou durante a paginação"
    );
    let retornada = conferir_forma(
        ctx.pedido.formulario,
        TelaAtual { url, mime, html },
        legenda,
        itens,
    )?;
    ensure!(
        retornada.indice == destino,
        "O SEI não devolveu a página do catálogo pedida"
    );
    Ok(retornada)
}

fn regressar<T, V, F>(
    ctx: &Contexto<'_, F>,
    mut atual: Pagina<T>,
    destino: usize,
    envio: &mut V,
    requisicoes: &mut u8,
) -> anyhow::Result<Pagina<T>>
where
    V: EnvioDoControle,
    F: Fn(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
{
    while atual.indice > destino {
        let proxima = {
            let dom = arvore(&atual.tela.html);
            let form = localizar_formulario(&dom, ctx.pedido.formulario)?;
            if destino_direto(form, destino) {
                destino
            } else {
                atual.indice - 1
            }
        };
        let anterior = mover(ctx, &atual, proxima, envio, requisicoes)?;
        if atual.indice - proxima == 1 {
            ensure!(
                anterior.faixa.fim.checked_add(1) == Some(atual.faixa.inicio),
                "Faixa descontínua ao voltar página do catálogo"
            );
        }
        atual = anterior;
    }
    Ok(atual)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ler_todas<T, V, F, K>(
    pedido: PedidoPaginacao,
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    primeira_tela: TelaAtual,
    primeira_legenda: Legenda,
    primeiros_itens: Vec<T>,
    ler_pagina: F,
    id_do_item: K,
    envio: &mut V,
) -> anyhow::Result<PaginacaoCompleta<T>>
where
    V: EnvioDoControle,
    F: Fn(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
    K: Fn(&T) -> &str,
{
    let total = primeira_legenda.total;
    let Some(faixa) = primeira_legenda.faixa else {
        ensure!(
            !crate::paginacao_controle::controles_de_paginacao(&primeira_tela.html),
            "Catálogo paginado sem faixa declarada"
        );
        let n = primeiros_itens.len();
        return Ok(PaginacaoCompleta {
            itens: primeiros_itens,
            faixa_observada: None,
            paginas: vec![primeira_tela],
            pagina_do_item: vec![0; n],
            requisicoes: 0,
        });
    };
    if faixa.inicio == 1 && faixa.fim == total {
        let n = primeiros_itens.len();
        return Ok(PaginacaoCompleta {
            itens: primeiros_itens,
            faixa_observada: Some(faixa),
            paginas: vec![primeira_tela],
            pagina_do_item: vec![0; n],
            requisicoes: 0,
        });
    }
    let ctx = Contexto {
        pedido,
        instalacao,
        cookie,
        unidade,
        total,
        ler_pagina,
    };
    let primeira_aberta = conferir_forma(
        pedido.formulario,
        primeira_tela,
        Legenda {
            total,
            faixa: Some(faixa),
        },
        primeiros_itens,
    )?;
    let inicial = primeira_aberta.indice;
    let faixa_inicial = (primeira_aberta.faixa.inicio, primeira_aberta.faixa.fim);
    let mut requisicoes = 0u8;
    let mut atual = regressar(&ctx, primeira_aberta, 0, envio, &mut requisicoes)?;
    let mut itens = Vec::with_capacity(total);
    let mut paginas = Vec::new();
    let mut pagina_do_item = Vec::with_capacity(total);
    let mut ids = HashSet::new();
    loop {
        let pagina_idx = paginas.len();
        for item in std::mem::take(&mut atual.itens) {
            let id = id_do_item(&item).to_owned();
            ensure!(ids.insert(id), "Item repetido entre páginas do catálogo");
            itens.push(item);
            pagina_do_item.push(pagina_idx);
        }
        paginas.push(TelaAtual {
            url: atual.tela.url.clone(),
            mime: atual.tela.mime.clone(),
            html: atual.tela.html.clone(),
        });
        if atual.faixa.fim == total {
            break;
        }
        let seguinte = mover(&ctx, &atual, atual.indice + 1, envio, &mut requisicoes)?;
        ensure!(
            atual.faixa.fim.checked_add(1) == Some(seguinte.faixa.inicio),
            "Faixa descontínua ao avançar página do catálogo"
        );
        atual = seguinte;
    }
    ensure!(itens.len() == total, "Lista do catálogo incompleta");
    let restaurada = regressar(&ctx, atual, inicial, envio, &mut requisicoes)?;
    ensure!(
        (restaurada.faixa.inicio, restaurada.faixa.fim) == faixa_inicial,
        "A página inicial do catálogo não foi restaurada"
    );
    Ok(PaginacaoCompleta {
        itens,
        faixa_observada: Some(Faixa {
            inicio: 1,
            fim: total,
        }),
        paginas,
        pagina_do_item,
        requisicoes,
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ler_alcance<T, V, F, K>(
    pedido: PedidoPaginacao,
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    primeira_tela: TelaAtual,
    primeira_legenda: Legenda,
    primeiros_itens: Vec<T>,
    pagina: Option<u32>,
    _todas: bool,
    ler_pagina: F,
    id_do_item: K,
    envio: &mut V,
) -> anyhow::Result<PaginacaoAlcance<T>>
where
    V: EnvioDoControle,
    F: Fn(&HtmlServido) -> anyhow::Result<(Legenda, Vec<T>)>,
    K: Fn(&T) -> &str,
{
    let Some(pagina) = pagina else {
        let completa = ler_todas(
            pedido,
            instalacao,
            cookie,
            unidade,
            primeira_tela,
            primeira_legenda,
            primeiros_itens,
            ler_pagina,
            id_do_item,
            envio,
        )?;
        return Ok(PaginacaoAlcance {
            itens: completa.itens,
            faixa_observada: completa.faixa_observada,
            pagina_atual: None,
            requisicoes: completa.requisicoes,
        });
    };
    let destino = usize::try_from(pagina.saturating_sub(1))?;
    let total = primeira_legenda.total;
    let Some(faixa) = primeira_legenda.faixa else {
        ensure!(
            !crate::paginacao_controle::controles_de_paginacao(&primeira_tela.html),
            "Catálogo paginado sem faixa declarada"
        );
        ensure!(
            pagina == 1,
            "Página {pagina} solicitada não existe no catálogo"
        );
        return Ok(PaginacaoAlcance {
            itens: primeiros_itens,
            faixa_observada: None,
            pagina_atual: Some(1),
            requisicoes: 0,
        });
    };
    let ctx = Contexto {
        pedido,
        instalacao,
        cookie,
        unidade,
        total,
        ler_pagina,
    };
    let mut atual = conferir_forma(
        pedido.formulario,
        primeira_tela,
        Legenda {
            total,
            faixa: Some(faixa),
        },
        primeiros_itens,
    )?;
    if atual.faixa.inicio == 1 && atual.faixa.fim > 0 {
        let ultima = total.div_ceil(atual.faixa.fim);
        ensure!(
            usize::try_from(pagina)? <= ultima,
            "Página {pagina} solicitada não existe no catálogo"
        );
    }
    let mut requisicoes = 0u8;
    if destino > atual.indice {
        while atual.indice < destino {
            ensure!(
                atual.faixa.fim < total,
                "Página {pagina} solicitada não existe no catálogo"
            );
            let proximo = {
                let dom = arvore(&atual.tela.html);
                let form = crate::formulario_web::localizar_formulario(&dom, pedido.formulario)?;
                if destino_direto(form, destino) {
                    destino
                } else {
                    atual.indice + 1
                }
            };
            atual = mover(&ctx, &atual, proximo, envio, &mut requisicoes)?;
        }
    } else if destino < atual.indice {
        atual = regressar(&ctx, atual, destino, envio, &mut requisicoes)?;
    }
    Ok(PaginacaoAlcance {
        itens: atual.itens,
        faixa_observada: Some(atual.faixa),
        pagina_atual: Some(atual.indice + 1),
        requisicoes,
    })
}
