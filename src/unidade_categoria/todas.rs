use super::{CategoriaLista, FalhaCategoria};
use crate::colheita_do_controle::Colheita;
use crate::dominio::{Processo, Tabela};
use crate::formulario_web::TelaServida;
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::{
    ErroPaginaDoControle, codificacao_da_tela, obter_pagina_via, planejar,
};
use crate::paginas::{Cobertura, FaixaObservada, juntar};
use crate::relogin_cli::{self, FalhaDaLeitura, NotaDoRelogin};
use crate::saida::{ListaObservada, categoria_json};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{
    EnvioContado, EnvioDoControle, EnvioHttps, TelaAtual, obter_na_visao_resumida,
};
use crate::{arquivo_caixa, configuracao};
use anyhow::{Context as _, ensure};
use std::collections::HashSet;
use std::path::Path;

struct LeituraTodas {
    unidade: String,
    total_declarado: usize,
    faixa_observada: FaixaObservada,
    processos: Vec<Processo>,
    requisicoes: u8,
}

fn tabela_e_cobertura(
    leitura: &crate::paginas::Leitura,
    categoria: crate::dominio::Categoria,
) -> Result<(&Tabela<Processo>, &Cobertura), FalhaCategoria> {
    match categoria {
        crate::dominio::Categoria::Recebidos => Ok((&leitura.caixa.recebidos, &leitura.recebidos)),
        crate::dominio::Categoria::Gerados => Ok((&leitura.caixa.gerados, &leitura.gerados)),
    }
}

fn ler_todas_da_tela<V: EnvioDoControle>(
    instalacao: &Instalacao,
    inicial: TelaAtual,
    unidade_solicitada: Option<&str>,
    categoria: crate::dominio::Categoria,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    colheita: &Colheita<'_>,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<LeituraTodas> {
    let url_base = inicial.url.clone();
    let mime = inicial.mime.clone();
    let codificacao =
        codificacao_da_tela(&mime).ok_or(ErroPaginaDoControle::CharsetDaTelaNaoSuportado)?;
    let contexto = crate::controle_contexto::contexto_da_pagina(&inicial.html)?;
    let mut html_atual = if contexto.eh_detalhada() {
        obter_na_visao_resumida(
            instalacao,
            &inicial,
            unidade_solicitada,
            categoria,
            Some(1),
            cookie,
            envio,
        )?
    } else if planejar(&inicial.html, categoria, 1)?
        == crate::pagina_do_controle::PlanoDaPagina::JaExibida
    {
        inicial.html
    } else {
        let unidade_inicial = match (contexto.unidade.as_deref(), unidade_solicitada) {
            (Some(u), Some(s)) if u != s => {
                anyhow::bail!("Unidade exibida ({u}) diverge da solicitada ({s})")
            }
            (Some(u), _) => u.to_owned(),
            (None, _) => anyhow::bail!("Unidade não identificada no Controle de Processos"),
        };
        let servida = TelaServida {
            url: &url_base,
            html: &inicial.html,
            codificacao,
        };
        obter_pagina_via(
            instalacao,
            &servida,
            &unidade_inicial,
            categoria,
            1,
            cookie,
            |s, c| envio.post(s, c),
        )?
        .context("Paginação não retornou a página 1")?
    };
    colheita.colher(&html_atual, Some(&mime));
    let primeira_leitura = juntar(std::slice::from_ref(&html_atual), unidade_solicitada)?;
    let unidade = primeira_leitura
        .unidade
        .clone()
        .context("Unidade não identificada no Controle de Processos")?;
    let (tab1, cob1) = tabela_e_cobertura(&primeira_leitura, categoria)?;
    let total = tab1.total_declarado;
    let faixa1 = cob1.faixa_observada()?;
    let FaixaObservada::Lidas {
        inicio: inicio1,
        fim: fim1,
    } = faixa1
    else {
        return Ok(LeituraTodas {
            unidade,
            total_declarado: total,
            faixa_observada: FaixaObservada::SemLinhas,
            processos: Vec::new(),
            requisicoes: u8::try_from(envio.pedidos.total()).unwrap_or(u8::MAX),
        });
    };
    if inicio1 == 1 && fim1 == total {
        return Ok(LeituraTodas {
            unidade,
            total_declarado: total,
            faixa_observada: FaixaObservada::Lidas {
                inicio: 1,
                fim: total,
            },
            processos: tab1.processos.clone(),
            requisicoes: u8::try_from(envio.pedidos.total()).unwrap_or(u8::MAX),
        });
    }

    ensure!(
        inicio1 == 1 && fim1 > 0,
        "Primeira página começou em faixa inesperada ({inicio1}..={fim1})"
    );
    let tamanho = fim1;
    let paginas = total.div_ceil(tamanho);

    let mut todos = Vec::with_capacity(total);
    let mut ids = HashSet::with_capacity(total);
    let mut nups = HashSet::with_capacity(total);
    for proc_item in &tab1.processos {
        ensure!(
            ids.insert(proc_item.id.as_str().to_owned()),
            "Processo repetido na lista: {}",
            proc_item.id.as_str()
        );
        ensure!(
            nups.insert(proc_item.numero.clone()),
            "NUP repetido na lista: {}",
            proc_item.numero
        );
        todos.push(proc_item.clone());
    }

    let codificacao =
        codificacao_da_tela(&mime).ok_or(ErroPaginaDoControle::CharsetDaTelaNaoSuportado)?;
    for pagina in 2..=paginas {
        let servida = TelaServida {
            url: &url_base,
            html: &html_atual,
            codificacao,
        };
        let _ = planejar(&html_atual, categoria, pagina)?;
        let html_p = obter_pagina_via(
            instalacao,
            &servida,
            &unidade,
            categoria,
            pagina,
            cookie,
            |s, c| envio.post(s, c),
        )?
        .with_context(|| format!("Paginação não retornou a página {pagina}"))?;
        colheita.colher(&html_p, Some(&mime));
        let leitura_p = juntar(std::slice::from_ref(&html_p), Some(&unidade))?;
        let (tab_p, cob_p) = tabela_e_cobertura(&leitura_p, categoria)?;
        ensure!(
            tab_p.total_declarado == total,
            "Total declarado mudou durante a paginação"
        );
        let esperado_inicio = (pagina - 1) * tamanho + 1;
        let esperado_fim = total.min(pagina * tamanho);
        ensure!(
            cob_p.faixa_observada()?
                == FaixaObservada::Lidas {
                    inicio: esperado_inicio,
                    fim: esperado_fim,
                },
            "Faixa inesperada na página {pagina}"
        );
        for proc_item in &tab_p.processos {
            ensure!(
                ids.insert(proc_item.id.as_str().to_owned()),
                "Processo repetido entre páginas: {}",
                proc_item.id.as_str()
            );
            ensure!(
                nups.insert(proc_item.numero.clone()),
                "NUP repetido entre páginas: {}",
                proc_item.numero
            );
            todos.push(proc_item.clone());
        }
        html_atual = html_p;
    }

    ensure!(
        todos.len() == total,
        "Quantidade coletada ({}) difere do total declarado ({total})",
        todos.len()
    );
    Ok(LeituraTodas {
        unidade,
        total_declarado: total,
        faixa_observada: FaixaObservada::Lidas {
            inicio: 1,
            fim: total,
        },
        processos: todos,
        requisicoes: u8::try_from(envio.pedidos.total()).unwrap_or(u8::MAX),
    })
}

fn eh_sessao_encerrada(erro: &anyhow::Error) -> bool {
    erro.chain().any(|causa| {
        causa
            .downcast_ref::<crate::transporte::FalhaTransporte>()
            .is_some_and(|f| f.sessao_encerrada())
            || causa
                .downcast_ref::<crate::visao_do_controle::ErroVisaoDoControle>()
                .is_some_and(|e| e.sessao_encerrada())
            || causa
                .downcast_ref::<ErroPaginaDoControle>()
                .is_some_and(|e| e.sessao_encerrada())
    })
}

fn desembrulhar(falha: FalhaDaLeitura<anyhow::Error>) -> anyhow::Error {
    match falha {
        FalhaDaLeitura::Relogin(erro) => erro.into(),
        FalhaDaLeitura::Leitura { erro, nota: None } => erro,
        FalhaDaLeitura::Leitura {
            erro,
            nota: Some(nota),
        } => erro.context(relogin_cli::LeituraRefeitaAposRelogin(nota)),
    }
}

pub(crate) fn listar_todas(
    unidade: Option<&str>,
    json_mode: bool,
    saida: Option<&Path>,
    categoria: CategoriaLista,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let dom_categoria = categoria.categoria();

    let controlar = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let sessao =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
        let instalacao = Instalacao::interpretar(sessao.origem())
            .ok_or(crate::transporte::FalhaTransporte::OrigemNaoAutorizada)?;
        let mut envio = EnvioContado::novo(EnvioHttps);
        let tela_controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
            envio.pedidos.registrar();
            crate::transporte::envio_post::ler_tela_do_controle(&sessao)
        })?;
        let inicial = TelaAtual {
            url: tela_controle.url,
            html: tela_controle.html,
            mime: tela_controle.mime,
        };
        let colheita = Colheita::das_referencias(&indice, &sessao);
        ler_todas_da_tela(
            &instalacao,
            inicial,
            unidade,
            dom_categoria,
            sessao.cookie(),
            &colheita,
            &mut envio,
        )
    };

    let (resultado, nota): (LeituraTodas, Option<NotaDoRelogin>) =
        relogin_cli::ler_reusando_controle(
            &arquivos,
            &indice,
            unidade,
            eh_sessao_encerrada,
            || controlar(None),
            |relogado| match relogado {
                crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                    Some(controlar(Some(&controle)))
                }
                crate::sessao_login::Relogado::GeracaoJaTrocada => None,
            },
        )
        .map_err(desembrulhar)?;

    let observada = ListaObservada {
        unidade: Some(&resultado.unidade),
        origem: "web",
        total_declarado: resultado.total_declarado,
        faixa_observada: resultado.faixa_observada,
        processos: &resultado.processos,
    };
    let mut valor = categoria_json(&observada, dom_categoria);
    if let Some(destino) = saida {
        arquivo_caixa::gravar(destino, &valor)?;
    }
    relogin_cli::anotar(&mut valor, nota.as_ref());
    if let Some(nota) = &nota {
        let total_req = relogin_cli::somar(resultado.requisicoes, Some(nota));
        if let Some(obj) = valor.as_object_mut() {
            obj.insert("requisicoes".to_owned(), serde_json::json!(total_req));
        }
    }
    indice_local::anexar_avisos(&mut valor, &indice);
    if json_mode {
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "{} em {}: {} processo(s) ({}).",
            dom_categoria.rotulo(),
            resultado.unidade,
            resultado.processos.len(),
            resultado.total_declarado
        );
        for proc_item in &resultado.processos {
            println!("{} | {}", proc_item.id.as_str(), proc_item.numero);
        }
    }
    Ok(())
}
