//! Derivação Infra da sessão, revalidada a cada resposta antes de seguir.
use super::{Item, Lista, ler_pagina};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, RespostaDoPost, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda};
use crate::tela_html::{Elemento, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::TelaAtual;
use anyhow::{Context, ensure};
use std::collections::HashSet;
use std::io::Read;

const PAGINA: &str = "hdnInfraPaginaAtual";
const SELETORES: [&str; 2] = ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"];
const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::AcompanhamentoListar,
    formulario: "frmAcompanhamentoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA],
    campos_ocultos_reescritos: &[PAGINA],
    campos_usuario: &[
        "selGrupoAcompanhamento",
        "txtPalavrasPesquisaAcompanhamento",
        SELETORES[0],
        SELETORES[1],
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

struct Contexto<'a> {
    instalacao: &'a Instalacao,
    cookie: &'a CookieDaSessao,
    unidade: &'a str,
    total: usize,
}

struct Pagina {
    tela: TelaAtual,
    indice: usize,
    faixa: Faixa,
    itens: Vec<Item>,
}

fn conferir_forma(tela: TelaAtual, legenda: Legenda, itens: Vec<Item>) -> anyhow::Result<Pagina> {
    let dom = arvore(&tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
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
        .context("Índice de acompanhamentos ausente ou inválido")?;
    ensure!(campos.next().is_none(), "Índice de acompanhamentos ambíguo");
    let faixa = legenda
        .faixa
        .context("Página de acompanhamentos sem faixa")?;
    let tamanho = (faixa.inicio - 1).checked_div(indice).unwrap_or(faixa.fim);
    ensure!(
        tamanho > 0
            && indice.checked_mul(tamanho) == Some(faixa.inicio - 1)
            && faixa.fim == faixa.inicio.saturating_add(tamanho - 1).min(legenda.total),
        "Faixa de acompanhamentos incompatível com a página publicada"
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
        "Seletor de acompanhamentos inesperado"
    );
    let mut opcoes = seletor.elementos("option");
    let primeira = opcoes
        .next()
        .context("Opções de acompanhamentos ausentes")?;
    let mut selecionadas = std::iter::once(primeira)
        .chain(opcoes)
        .filter(|n| n.presente("selected"));
    let opcao = selecionadas.next().unwrap_or(primeira);
    ensure!(
        selecionadas.next().is_none() && !opcao.presente("disabled"),
        "Opção do acompanhamento ambígua"
    );
    opcao
        .atributo("value")
        .context("Valor do seletor de acompanhamentos ausente")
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
    for nome in PAGINAR.campos_usuario {
        let mut nos = form
            .descendentes()
            .filter(|no| no.atributo("name") == Some(*nome));
        let Some(no) = nos.next() else {
            ensure!(
                SELETORES.contains(nome),
                "Filtro da página de acompanhamentos ausente"
            );
            continue;
        };
        ensure!(nos.next().is_none(), "Controle de acompanhamentos repetido");
        if no.presente("disabled") {
            continue;
        }
        let valor = match (no.nome(), *nome) {
            ("select", _) => opcao_ativa(no)?,
            ("input", "txtPalavrasPesquisaAcompanhamento")
                if no.atributo("type") == Some("text") =>
            {
                no.atributo("value").unwrap_or_default()
            }
            _ => anyhow::bail!("Controle de acompanhamentos inesperado"),
        };
        campos.push((*nome, valor));
    }
    Ok(campos)
}

fn mover<R: Read>(
    ctx: &Contexto<'_>,
    de: &Pagina,
    destino: usize,
    post: &mut impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<Pagina> {
    let dom = arvore(&de.tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
    ensure!(
        destino_direto(form, destino)
            || (de.indice.abs_diff(destino) == 1 && seta_publicada(form, destino < de.indice)),
        "Destino do paginador de acompanhamentos ausente"
    );
    let indice = destino.to_string();
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&de.tela.mime)
        .context("Codificação da página de acompanhamentos não reconhecida")?;
    let tela = TelaServida {
        url: &de.tela.url,
        html: &de.tela.html,
        codificacao,
    };
    let envio = derivar_submissao(
        &PAGINAR,
        ctx.instalacao,
        &tela,
        Some(ctx.unidade),
        &campos(form, &indice)?,
    )?;
    let url = envio.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(envio, ctx.cookie, |envio, cookie| {
        let resposta = post(envio, cookie)?;
        mime.clone_from(&resposta.resposta.mime);
        Ok(resposta)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        anyhow::bail!("Paginação de acompanhamentos redirecionada");
    };
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), ctx.unidade)?,
        "Unidade inesperada na paginação de acompanhamentos"
    );
    let (legenda, itens) = ler_pagina(&html)?;
    ensure!(
        legenda.total == ctx.total,
        "Total de acompanhamentos mudou durante a paginação"
    );
    let retornada = conferir_forma(TelaAtual { url, mime, html }, legenda, itens)?;
    ensure!(
        retornada.indice == destino,
        "O SEI não devolveu a página de acompanhamentos pedida"
    );
    Ok(retornada)
}

fn regressar<R: Read>(
    ctx: &Contexto<'_>,
    mut atual: Pagina,
    destino: usize,
    post: &mut impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<Pagina> {
    while atual.indice > destino {
        let proxima = {
            let dom = arvore(&atual.tela.html);
            let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
            if destino_direto(form, destino) {
                destino
            } else {
                atual.indice - 1
            }
        };
        let anterior = mover(ctx, &atual, proxima, post)?;
        if atual.indice - proxima == 1 {
            ensure!(
                anterior.faixa.fim.checked_add(1) == Some(atual.faixa.inicio),
                "Faixa de acompanhamentos descontínua ao voltar"
            );
        }
        atual = anterior;
    }
    Ok(atual)
}

pub(super) fn ler_todas<R: Read>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    mut lista: Lista,
    tela: TelaAtual,
    mut post: impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let Some(faixa) = lista.faixa_observada.take() else {
        ensure!(
            !crate::paginacao_controle::controles_de_paginacao(&tela.html),
            "Paginação de acompanhamentos sem faixa"
        );
        return Ok(lista);
    };
    let total = lista.total_declarado;
    let ctx = Contexto {
        instalacao,
        cookie,
        unidade: &lista.unidade,
        total,
    };
    let primeira_aberta = conferir_forma(
        tela,
        Legenda {
            total,
            faixa: Some(faixa),
        },
        std::mem::take(&mut lista.itens),
    )?;
    let inicial = primeira_aberta.indice;
    let faixa_inicial = (primeira_aberta.faixa.inicio, primeira_aberta.faixa.fim);
    let mut atual = regressar(&ctx, primeira_aberta, 0, &mut post)?;
    let mut ids = HashSet::new();
    loop {
        for item in std::mem::take(&mut atual.itens) {
            ensure!(
                ids.insert(item.id.clone()),
                "Acompanhamento repetido entre páginas"
            );
            lista.itens.push(item);
        }
        if atual.faixa.fim == total {
            break;
        }
        let seguinte = mover(&ctx, &atual, atual.indice + 1, &mut post)?;
        ensure!(
            atual.faixa.fim.checked_add(1) == Some(seguinte.faixa.inicio),
            "Faixa de acompanhamentos descontínua ao avançar"
        );
        atual = seguinte;
    }
    ensure!(
        lista.itens.len() == total,
        "Lista de acompanhamentos incompleta"
    );
    let restaurada = regressar(&ctx, atual, inicial, &mut post)?;
    ensure!(
        (restaurada.faixa.inicio, restaurada.faixa.fim) == faixa_inicial,
        "A página inicial dos acompanhamentos não foi restaurada"
    );
    lista.faixa_observada = Some(Faixa {
        inicio: 1,
        fim: total,
    });
    Ok(lista)
}

fn escolher_grupo(form: Elemento<'_>, nome: &str) -> anyhow::Result<(String, bool)> {
    let mut seletores = form.descendentes().filter(|no| {
        no.nome() == "select" && no.atributo("name") == Some("selGrupoAcompanhamento")
    });
    let seletor = seletores
        .next()
        .context("Seletor de grupo de acompanhamentos ausente")?;
    ensure!(
        seletores.next().is_none(),
        "Seletor de grupo de acompanhamentos repetido"
    );
    let ativa = opcao_ativa(seletor)?;
    let mut correspondentes = seletor
        .elementos("option")
        .filter(|opt| !opt.presente("disabled") && super::texto(*opt) == nome);
    let escolhida = correspondentes
        .next()
        .with_context(|| format!("Grupo de acompanhamento '{nome}' não oferecido na lista"))?;
    ensure!(
        correspondentes.next().is_none(),
        "Grupo de acompanhamento '{nome}' ambíguo na lista"
    );
    let valor = escolhida
        .atributo("value")
        .context("Opção do grupo de acompanhamentos sem valor")?;
    Ok((valor.to_owned(), valor == ativa))
}

pub(super) fn filtrar_grupo<R: Read>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    mut lista: Lista,
    tela: TelaAtual,
    grupo: Option<&str>,
    mut post: impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<(Lista, TelaAtual)> {
    let Some(nome_grupo) = grupo else {
        return Ok((lista, tela));
    };
    let (valor_alvo, ja_ativo) = {
        let dom = arvore(&tela.html);
        let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
        escolher_grupo(form, nome_grupo)?
    };
    if ja_ativo {
        lista.grupo = Some(nome_grupo.to_owned());
        return Ok((lista, tela));
    }
    let dom = arvore(&tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
    let mut campos_envio = campos(form, "0")?;
    for (chave, valor) in &mut campos_envio {
        if *chave == "selGrupoAcompanhamento" {
            *valor = &valor_alvo;
        }
    }
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .context("Codificação da página de acompanhamentos não reconhecida")?;
    let tela_servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let envio = derivar_submissao(
        &PAGINAR,
        instalacao,
        &tela_servida,
        Some(&lista.unidade),
        &campos_envio,
    )?;
    let url = envio.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(envio, cookie, |envio, cookie| {
        let resposta = post(envio, cookie)?;
        mime.clone_from(&resposta.resposta.mime);
        Ok(resposta)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        anyhow::bail!("Filtro de grupo em acompanhamentos redirecionado");
    };
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), &lista.unidade)?,
        "Unidade inesperada ao filtrar acompanhamentos por grupo"
    );
    let (legenda, itens) = ler_pagina(&html)?;
    Ok((
        Lista {
            unidade: lista.unidade,
            total_declarado: legenda.total,
            faixa_observada: legenda.faixa,
            pagina_atual: None,
            grupo: Some(nome_grupo.to_owned()),
            itens,
        },
        TelaAtual { url, mime, html },
    ))
}

pub(super) fn ler_alcance<R: Read>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    mut lista: Lista,
    tela: TelaAtual,
    pagina: Option<u32>,
    _todas: bool,
    mut post: impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let Some(pagina) = pagina else {
        return ler_todas(instalacao, cookie, lista, tela, post);
    };
    let destino = usize::try_from(pagina.saturating_sub(1))?;
    let Some(faixa) = lista.faixa_observada.take() else {
        ensure!(
            !crate::paginacao_controle::controles_de_paginacao(&tela.html),
            "Paginação de acompanhamentos sem faixa"
        );
        ensure!(
            pagina == 1,
            "Página {pagina} solicitada não existe na lista de acompanhamentos"
        );
        lista.pagina_atual = Some(1);
        return Ok(lista);
    };
    let total = lista.total_declarado;
    let ctx = Contexto {
        instalacao,
        cookie,
        unidade: &lista.unidade,
        total,
    };
    let mut atual = conferir_forma(
        tela,
        Legenda {
            total,
            faixa: Some(faixa),
        },
        std::mem::take(&mut lista.itens),
    )?;
    if destino > atual.indice {
        while atual.indice < destino {
            ensure!(
                atual.faixa.fim < total,
                "Página {pagina} solicitada não existe na lista de acompanhamentos"
            );
            let proximo = {
                let dom = arvore(&atual.tela.html);
                let form = crate::formulario_web::localizar_formulario(&dom, PAGINAR.formulario)?;
                if destino_direto(form, destino) {
                    destino
                } else {
                    atual.indice + 1
                }
            };
            atual = mover(&ctx, &atual, proximo, &mut post)?;
        }
    } else if destino < atual.indice {
        atual = regressar(&ctx, atual, destino, &mut post)?;
    }
    lista.itens = atual.itens;
    lista.faixa_observada = Some(atual.faixa);
    lista.pagina_atual = Some(atual.indice + 1);
    Ok(lista)
}
