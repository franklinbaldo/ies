use super::{FORMULARIO, Lista, PAGINA_OCULTA, Sobrestado, ler_pagina, paginar};
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::legenda::Faixa;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::relogin_cli::{self, FalhaDaLeitura, NotaDoRelogin};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get, enviar_post};
use crate::transporte::sessao::ReferenciasDaSessao;
use anyhow::{Context as _, bail, ensure};
use std::collections::HashSet;

struct SobrestadosTodas {
    unidade: String,
    lista: Lista,
    requisicoes: u8,
}

fn indice_da_pagina(html: &HtmlServido) -> anyhow::Result<usize> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO)?;
    let mut campos = form.com_id(PAGINA_OCULTA);
    let campo = campos
        .next()
        .context("Campo de página atual dos sobrestados ausente")?;
    ensure!(
        campos.next().is_none(),
        "Campo de página atual dos sobrestados repetido"
    );
    let val = campo.atributo("value").unwrap_or_default();
    val.parse::<usize>()
        .context("Valor da página atual dos sobrestados inválido")
}

fn avancar_pagina(
    instalacao: &Instalacao,
    tela: &TelaDoControle,
    unidade: &str,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    destino: usize,
    requisicoes: &mut usize,
) -> anyhow::Result<(HtmlServido, Lista)> {
    let codificacao =
        codificacao_da_tela(&tela.mime).context("Charset da tela de sobrestados não suportado")?;
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let submissao = paginar(instalacao, &servida, unidade, destino)?;
    *requisicoes += 1;
    let html_novo = match enviar_submissao_via(submissao, cookie, enviar_post)? {
        RespostaDoEnvio::Html(html) => html,
        RespostaDoEnvio::Redirecionamento(_) => {
            bail!("Paginação de sobrestados retornou redirecionamento inesperado")
        }
    };
    let lista = ler_pagina(&html_novo, unidade, destino)?;
    Ok((html_novo, lista))
}

fn eh_sessao_encerrada(erro: &anyhow::Error) -> bool {
    erro.chain().any(|causa| {
        causa
            .downcast_ref::<FalhaTransporte>()
            .is_some_and(|f| f.sessao_encerrada())
            || causa
                .downcast_ref::<crate::formulario_web::ErroSubmissaoFormulario>()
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

pub(crate) fn listar_todas(unidade_pedida: Option<&str>, json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);

    let consultar = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let sessao =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
        let instalacao =
            Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
        let colheita = Colheita::das_referencias(&indice, &sessao);
        let mut requisicoes = 0usize;

        let tela_controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
            requisicoes += 1;
            crate::transporte::envio_post::ler_tela_do_controle(&sessao)
        })?;
        colheita.colher(&tela_controle.html, Some(&tela_controle.mime));

        let unidade = crate::controle_reconhecido::unidade_do_controle(&tela_controle.html)?;
        if let Some(esperada) = unidade_pedida {
            ensure!(
                esperada == unidade,
                "Unidade solicitada ({esperada}) difere da ativa ({unidade})"
            );
        }

        let mut tela_lista: Option<TelaDoControle> = None;
        let lista_inicial = super::web::ler_com(
            &instalacao,
            &tela_controle.url,
            &tela_controle.html,
            None,
            |url| {
                requisicoes += 1;
                let resp = crate::transporte::get_https(url, sessao.cookie().valor()?)?;
                let (html, mime) = decodificar_tela_get(&instalacao, url, resp)?;
                tela_lista = Some(TelaDoControle {
                    url: url.to_owned(),
                    html: html.clone(),
                    mime,
                    instalacao: instalacao.clone(),
                });
                Ok(html)
            },
        )?;

        let (_, mut lista) = lista_inicial;
        let mut tela = tela_lista.context("Tela da lista de sobrestados ausente")?;
        let total = lista.total_declarado;
        if total == 0
            || lista
                .faixa_observada
                .as_ref()
                .is_some_and(|f| f.inicio == 1 && f.fim == total)
        {
            return Ok(SobrestadosTodas {
                unidade,
                lista,
                requisicoes: u8::try_from(requisicoes).unwrap_or(u8::MAX),
            });
        }

        let faixa_ini_inicio = lista
            .faixa_observada
            .as_ref()
            .context("Lista de sobrestados sem faixa observada")?
            .inicio;
        if faixa_ini_inicio != 1 {
            let (html_p1, lista_p1) = avancar_pagina(
                &instalacao,
                &tela,
                &unidade,
                sessao.cookie(),
                1,
                &mut requisicoes,
            )?;
            tela.html = html_p1;
            lista = lista_p1;
        }

        let faixa1 = lista
            .faixa_observada
            .as_ref()
            .context("Primeira página de sobrestados sem faixa")?;
        ensure!(
            faixa1.inicio == 1 && faixa1.fim > 0,
            "Primeira página de sobrestados fora da faixa esperada"
        );
        let tamanho = faixa1.fim;
        let paginas = total.div_ceil(tamanho);
        let idx0 = indice_da_pagina(&tela.html)?;
        ensure!(
            idx0 == 0,
            "Página inicial de sobrestados retornou índice inesperado ({idx0})"
        );

        let mut todos: Vec<Sobrestado> = Vec::with_capacity(total);
        let mut ids = HashSet::with_capacity(total);
        let mut nups = HashSet::with_capacity(total);
        for item in lista.sobrestados {
            ensure!(
                ids.insert(item.processo.id.as_str().to_owned()),
                "Sobrestado repetido: {}",
                item.processo.id.as_str()
            );
            ensure!(
                nups.insert(item.processo.numero.as_str().to_owned()),
                "NUP repetido nos sobrestados: {}",
                item.processo.numero.as_str()
            );
            todos.push(item);
        }

        for pagina in 2..=paginas {
            let (html_p, lista_p) = avancar_pagina(
                &instalacao,
                &tela,
                &unidade,
                sessao.cookie(),
                pagina,
                &mut requisicoes,
            )?;
            ensure!(
                lista_p.total_declarado == total,
                "Total de sobrestados mudou durante a paginação"
            );
            let esp_ini = (pagina - 1) * tamanho + 1;
            let esp_fim = total.min(pagina * tamanho);
            ensure!(
                lista_p.faixa_observada
                    == Some(Faixa {
                        inicio: esp_ini,
                        fim: esp_fim,
                    }),
                "Faixa de sobrestados divergente na página {pagina}"
            );
            for item in lista_p.sobrestados {
                ensure!(
                    ids.insert(item.processo.id.as_str().to_owned()),
                    "Sobrestado repetido entre páginas: {}",
                    item.processo.id.as_str()
                );
                ensure!(
                    nups.insert(item.processo.numero.as_str().to_owned()),
                    "NUP repetido entre páginas nos sobrestados: {}",
                    item.processo.numero.as_str()
                );
                todos.push(item);
            }
            tela.html = html_p;
        }

        ensure!(
            todos.len() == total,
            "Quantidade de sobrestados ({}) difere do total declarado ({total})",
            todos.len()
        );
        let combinada = Lista {
            total_declarado: total,
            total_observado: todos.len(),
            faixa_observada: Some(Faixa {
                inicio: 1,
                fim: total,
            }),
            sobrestados: todos,
        };
        Ok(SobrestadosTodas {
            unidade,
            lista: combinada,
            requisicoes: u8::try_from(requisicoes).unwrap_or(u8::MAX),
        })
    };

    let (res, nota): (SobrestadosTodas, Option<NotaDoRelogin>) =
        relogin_cli::ler_reusando_controle(
            &arquivos,
            &indice,
            unidade_pedida,
            eh_sessao_encerrada,
            || consultar(None),
            |relogado| match relogado {
                crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                    Some(consultar(Some(&controle)))
                }
                crate::sessao_login::Relogado::GeracaoJaTrocada => None,
            },
        )
        .map_err(desembrulhar)?;

    let mut valor = serde_json::to_value(&res.lista)?;
    if let Some(obj) = valor.as_object_mut() {
        obj.insert("unidade".to_owned(), serde_json::json!(res.unidade));
        obj.insert(
            "requisicoes".to_owned(),
            serde_json::json!(relogin_cli::somar(res.requisicoes, nota.as_ref())),
        );
    }
    relogin_cli::anotar(&mut valor, nota.as_ref());
    indice_local::anexar_avisos(&mut valor, &indice);
    if json_mode {
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "Sobrestados em {}: {} de {} ({} requisições).",
            res.unidade,
            res.lista.sobrestados.len(),
            res.lista.total_declarado,
            relogin_cli::somar(res.requisicoes, nota.as_ref())
        );
        for item in &res.lista.sobrestados {
            println!(
                "{} | {}",
                item.processo.id.as_str(),
                item.processo.numero.as_str()
            );
        }
    }
    Ok(())
}
