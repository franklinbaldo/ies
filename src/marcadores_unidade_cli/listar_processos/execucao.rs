//! Consulta por marcador, paginação e restauração do filtro da sessão.
use super::*;
use crate::formulario_web::{SubmissaoDerivada, localizar_formulario};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::{campos_do_usuario, obter_pagina_via_com_retorno};

#[derive(Debug, thiserror::Error)]
#[error("Falha na leitura com filtro anterior restaurado e confirmado")]
struct FiltroAnteriorRestaurado;

pub(super) fn derivar_filtro(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    f: &Filtro,
    valor: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let formulario = localizar_formulario(&dom, OPERACAO.formulario)?;
    let usuario = campos_do_usuario(formulario, OPERACAO.campos_usuario)?;
    let mut campos: Vec<_> = usuario
        .iter()
        .map(|(nome, valor)| (nome.as_str(), valor.as_str()))
        .collect();
    campos.push((f.campo.as_str(), valor));
    let acao = if valor.is_empty() {
        &f.limpar
    } else {
        &f.filtrar
    };
    Ok(derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &campos,
        Some(acao),
    )?)
}

pub(crate) fn executar(
    pedida: Option<&str>,
    json: bool,
    id: &str,
    pagina: Option<(Categoria, usize)>,
    todas: Option<Option<Categoria>>,
) -> anyhow::Result<()> {
    ensure!(decimal(id), "ID de marcador invalido");
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let trava = crate::sessao_login::proteger_mudanca_do_controle(&arquivos.url_controle)?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let controle = envio_post::ler_tela_do_controle(&sessao)?;
    let atual = unidade(&controle.html, pedida)?;
    let inicial = filtro(&controle.html)?;
    let dom = arvore(&controle.html);
    let mut links = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|href| {
            href.strip_prefix("controlador.php?").is_some_and(|q| {
                crate::consulta_do_controlador::ConsultaDoControlador::ler(q).is_ok_and(|c| {
                    c.acao() == Ok("procedimento_controlar") && c.unico("tipo_filtro") == Ok("M")
                })
            })
        });
    let href = links.next().context("Link por marcadores ausente")?;
    ensure!(links.next().is_none(), "Link por marcadores ambiguo");
    let url = url_publicada(
        href,
        &controle.url,
        &controle.instalacao,
        AcaoDoSei::ProcedimentoControlar,
    )?;
    let cookie = sessao.cookie().valor()?;
    let resposta = transporte::get_https(&url, cookie)?;
    let mime = resposta.mime.clone();
    let visao = transporte::decodificar_resposta(resposta)?;
    unidade(&visao, Some(&atual))?;
    let f = filtro(&visao)?;
    ensure!(
        f.campo == inicial.campo && f.anterior == inicial.anterior,
        "Visao por marcadores alterou o filtro inicial; confira o filtro na interface"
    );
    let m = marcador(&visao, id)?;
    if pagina.is_none()
        && f.anterior == id
        && let Ok(leitura) = ler_filtrada(&controle.html, &atual, &f.campo, &m)
        && [leitura.recebidos.faixa, leitura.gerados.faixa]
            .into_iter()
            .flatten()
            .all(|(inicio, _)| inicio == 1)
        && (todas.is_none() || leitura.completa)
    {
        drop(trava);
        apresentar(json, &atual, &m, &leitura, pagina, todas);
        return Ok(());
    }
    let tela = TelaServida {
        url: &url,
        html: &visao,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Charset nao comprovado")?,
    };
    let aplicar = derivar_filtro(&controle.instalacao, &tela, &atual, &f, id)?;
    let fallback = derivar_filtro(&controle.instalacao, &tela, &atual, &f, &f.anterior)?;
    let mut url_filtrada = aplicar.url().to_owned();
    let mut retorno = None;
    let mut anterior_paginacao = None;
    let mut filtro_temporario_comprovado = false;
    let leitura = (|| -> anyhow::Result<Leitura> {
        let html = html_da_resposta(enviar_submissao_via(
            aplicar,
            sessao.cookie(),
            envio_post::enviar_post,
        )?)?;
        let prova_do_filtro = conferir_filtro_aplicado(&html, &atual, &f.campo, id);
        filtro_temporario_comprovado = prova_do_filtro.is_ok();
        let primeira = match prova_do_filtro.and_then(|()| ler_conteudo_filtrado(&html, &m)) {
            Ok(lida) => lida,
            Err(erro) => {
                retorno = Some(html);
                return Err(erro);
            }
        };
        if let Some(categoria_pedida) = todas {
            let mut nav = super::todas::EstadoNavegacao {
                html_atual: html,
                url_atual: url_filtrada.clone(),
                anterior_paginacao: None,
            };
            let resultado = super::todas::ler_todas_filtradas(
                &controle.instalacao,
                tela.codificacao,
                &atual,
                &f.campo,
                &m,
                categoria_pedida,
                sessao.cookie(),
                &mut nav,
            );
            url_filtrada = nav.url_atual;
            anterior_paginacao = nav.anterior_paginacao;
            retorno = Some(nav.html_atual);
            return resultado;
        }
        let mut url_paginada = None;
        let seguinte = match pagina {
            Some((categoria, numero)) => obter_pagina_via_com_retorno(
                &controle.instalacao,
                &TelaServida {
                    url: &url_filtrada,
                    html: &html,
                    codificacao: tela.codificacao,
                },
                &atual,
                categoria,
                numero,
                sessao.cookie(),
                |pedido, cookie| {
                    url_paginada = Some(pedido.url().to_owned());
                    envio_post::enviar_post(pedido, cookie)
                },
            ),
            None => Ok(None),
        };
        let html = match seguinte {
            Ok(Some(paginada)) => {
                anterior_paginacao = Some((html, url_filtrada.clone()));
                url_filtrada = url_paginada.context("URL da paginação ausente")?;
                if let Err(erro) = paginada.conferencia {
                    retorno = Some(paginada.html);
                    return Err(erro.into());
                }
                paginada.html
            }
            Ok(None) => {
                retorno = Some(html);
                return Ok(primeira);
            }
            Err(erro) => {
                retorno = Some(html);
                return Err(erro.into());
            }
        };
        let lida = ler_filtrada(&html, &atual, &f.campo, &m);
        retorno = Some(html);
        lida
    })();
    let voltar = retorno
        .as_ref()
        .map(|html| (html, url_filtrada.as_str()))
        .into_iter()
        .chain(
            anterior_paginacao
                .as_ref()
                .map(|(html, url)| (html, url.as_str())),
        )
        .find_map(|(html, url)| {
            let servida = TelaServida {
                url,
                html,
                codificacao: tela.codificacao,
            };
            let recente = filtro(html).ok()?;
            if recente.campo != f.campo || recente.anterior != id {
                return None;
            }
            derivar_filtro(
                &controle.instalacao,
                &servida,
                &atual,
                &recente,
                &f.anterior,
            )
            .ok()
        })
        .unwrap_or(fallback);
    let restaurada = (|| -> anyhow::Result<()> {
        let html = html_da_resposta(enviar_submissao_via(
            voltar,
            sessao.cookie(),
            envio_post::enviar_post,
        )?)?;
        conferir_valor_restaurado(&html, &atual, &f)?;
        if f.anterior.is_empty() {
            confirmar_visao_por_marcadores(&html)?;
        }
        let releitura = transporte::decodificar_resposta(transporte::get_https(&url, cookie)?)?;
        confirmar_visao_por_marcadores(&releitura)?;
        conferir_valor_restaurado(&releitura, &atual, &f)
    })();
    restaurada
        .context("Restauracao do filtro nao confirmada; confira na interface antes de repetir")?;
    let leitura = match leitura {
        Ok(leitura) => leitura,
        Err(erro) if f.anterior != id && filtro_temporario_comprovado => {
            return Err(erro.context(FiltroAnteriorRestaurado));
        }
        Err(erro) => return Err(erro),
    };
    drop(trava);
    apresentar(json, &atual, &m, &leitura, pagina, todas);
    Ok(())
}

fn apresentar(
    json: bool,
    atual: &str,
    m: &Marcador,
    leitura: &Leitura,
    pagina: Option<(Categoria, usize)>,
    todas: Option<Option<Categoria>>,
) {
    if json {
        let mut resultado = serde_json::json!({
            "unidade": atual, "marcador": m, "filtro_restaurado": true,
            "recebidos": leitura.recebidos, "gerados": leitura.gerados, "completa": leitura.completa,
        });
        if let Some((categoria, numero)) = pagina {
            resultado["paginacao"] =
                serde_json::json!({ "categoria": categoria, "pagina": numero });
        } else if let Some(categoria) = todas {
            resultado["paginacao"] = serde_json::json!({ "todas": true, "categoria": categoria });
        }
        println!("{resultado}");
    } else {
        println!(
            "Marcador {}#{} na unidade {atual}; filtro anterior restaurado.",
            m.id, m.nome
        );
        if let Some((categoria, numero)) = pagina {
            println!("Página {numero} de {} conferida.", categoria.rotulo());
        } else if let Some(categoria) = todas {
            match categoria {
                Some(cat) => println!("Todas as páginas de {} conferidas.", cat.rotulo()),
                None => println!("Todas as páginas de Recebidos e Gerados conferidas."),
            }
        }
        println!(
            "Cobertura: {}",
            if leitura.completa {
                "completa"
            } else {
                "parcial"
            }
        );
        for (rotulo, g) in [
            ("Recebidos", &leitura.recebidos),
            ("Gerados", &leitura.gerados),
        ] {
            println!(
                "{rotulo}: {} de {} | faixa {:?}",
                g.processos.len(),
                g.total_declarado,
                g.faixa
            );
            for p in &g.processos {
                println!("{}", p.numero);
            }
        }
    }
}
