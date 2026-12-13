//! Inclusão em lote pela caixa do SEI.
#[cfg(test)]
mod acervo;
mod caixa;
mod cli;
mod formulario;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ArvoreLida;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::consulta_do_controlador;
use crate::processo::NumeroProcesso;
use anyhow::{Context, Result, ensure};
pub(crate) use cli::ArgsIncluirDocumento;
use cli::{EvidenciaDoLote, Incluido, recibo_humano_com_opcoes};
use std::collections::BTreeSet;

pub(super) fn conferir_pedido(nups: &[NumeroProcesso]) -> Result<()> {
    let distintos: BTreeSet<_> = nups.iter().map(NumeroProcesso::as_str).collect();
    ensure!(
        nups.len() >= 2 && distintos.len() == nups.len(),
        "Informe ao menos dois processos distintos"
    );
    Ok(())
}

#[cfg(test)]
pub(crate) fn aceito(location: Option<&str>, post: &str) -> bool {
    aceito_com_bloco(location, post, false)
}

pub(crate) fn aceito_com_bloco(location: Option<&str>, post: &str, com_bloco: bool) -> bool {
    location
        .and_then(|url| consulta_do_controlador(url, post))
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| {
            q.sem_chaves_repetidas()
                && (q.acao() == Ok(AcaoDoSei::ProcedimentoControlar.como_na_url())
                    || (com_bloco
                        && q.acao() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())))
        })
}

fn conferir_identidades_do_lote(incluidos: &[Incluido]) -> bool {
    let ids: BTreeSet<_> = incluidos.iter().map(|item| &item.id_documento).collect();
    let numeros: BTreeSet<_> = incluidos.iter().map(|item| &item.documento).collect();
    incluidos.len() == ids.len() && incluidos.len() == numeros.len()
}

fn conferir_arvore(alvo: &caixa::Alvo, arvore: &ArvoreLida) -> Result<()> {
    ensure!(
        arvore.processo.id == alvo.id
            && arvore.processo.nup == alvo.nup.as_str()
            && arvore.documentos_completos(),
        "Árvore incompleta ou de outro processo"
    );
    Ok(())
}

fn ocorrido(
    alvo: &caixa::Alvo,
    antes: &ArvoreLida,
    apos: &ArvoreLida,
    tipo: &str,
) -> Result<Incluido> {
    conferir_arvore(alvo, antes)?;
    conferir_arvore(alvo, apos)?;
    ensure!(
        antes.documentos.iter().all(|d| apos.documentos.contains(d)),
        "A releitura mudou um documento que já existia"
    );
    let mut novos = apos
        .documentos
        .iter()
        .filter(|d| !antes.documentos.iter().any(|a| a.id == d.id));
    let novo = novos
        .next()
        .context("Documento novo ausente na releitura")?;
    ensure!(
        novos.next().is_none(),
        "A releitura contém mais de um documento novo"
    );
    let numero = novo
        .numero_sei
        .as_deref()
        .context("Documento novo sem número SEI")?;
    let sufixo = format!("({numero})");
    let com_parenteses = novo.rotulo.strip_suffix(&sufixo).map(str::trim_end);
    let rotulo = com_parenteses
        .or_else(|| novo.rotulo.strip_suffix(numero).map(str::trim_end))
        .unwrap_or(&novo.rotulo);
    // Goiás insere o número próprio entre o tipo e o número SEI.
    let tipo_confere = rotulo == tipo
        || com_parenteses.is_some_and(|r| {
            r.strip_prefix(tipo)
                .and_then(|s| s.strip_prefix(' '))
                .is_some_and(|proprio| {
                    !proprio.is_empty() && proprio.bytes().all(|b| b.is_ascii_digit())
                })
        });
    ensure!(
        tipo_confere
            && novo.natureza.icone == "documento_interno"
            && !novo.natureza.cancelamento.cancelado(),
        "Documento novo diverge do tipo ou da natureza solicitada"
    );
    Ok(Incluido {
        processo: alvo.nup.as_str().to_owned(),
        id_procedimento: alvo.id.clone(),
        documento: novo
            .numero_sei
            .clone()
            .context("Documento novo sem número SEI")?,
        id_documento: novo.id.clone(),
    })
}

fn tela_com_mime<'a>(
    url: &'a str,
    html: &'a crate::tela_html::HtmlServido,
    mime: &str,
) -> Result<crate::formulario_web::TelaServida<'a>> {
    Ok(crate::formulario_web::TelaServida {
        url,
        html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(mime)
            .context("Charset da tela não suportado")?,
    })
}

pub(crate) fn tentar_incluir(cli: &crate::Cli) -> Option<Result<()>> {
    use crate::colheita_do_controle::Colheita;
    use crate::formulario_web::{
        FalhaNaTentativa, RespostaDoEnvio, enviar_submissao_via, tentar_submissao_via,
    };
    use crate::processo_concluir::escrita::{Contador, leitura};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::{
        abrir_arvore_pelo_trabalho_com_html, abrir_para_escrever,
        reler_arvore_publicada_com_unidade,
    };
    use crate::transporte::envio_post::ler_tela_via;
    use crate::visao_do_controle::{EnvioDoControle as _, EnvioHttps};
    use crate::{Documento, DocumentoAcao, Domain};

    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::Incluir(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    if args.hipotese_legal.is_some() && args.nivel != crate::dominio::NivelDeCriacao::Restrito {
        use clap::CommandFactory as _;
        crate::Cli::command()
            .error(
                clap::error::ErrorKind::ArgumentConflict,
                "--hipotese-legal exige --nivel restrito",
            )
            .exit();
    }
    Some(conferir_pedido(&args.processos).and_then(|()| {
        com_sessao(cli, |sessao, indice| {
            if args.confirmar {
                crate::origem_de_treinamento::exigir(
                    crate::origem_de_treinamento::Escrita::DocumentoIncluir,
                    sessao.origem,
                )?;
            }
            let mut transporte = EnvioHttps;
            let mut rede = Contador::novo(&mut transporte);
            let controle = ler_tela_via(
                sessao.url_do_controle,
                sessao.cookie,
                sessao.origem,
                |url, cookie| rede.get(url, cookie),
            )?;
            let controle_html = if crate::controle_contexto::contexto_da_pagina(&controle.html)
                .is_ok_and(|contexto| contexto.eh_detalhada())
            {
                let atual = crate::visao_do_controle::TelaAtual {
                    url: controle.url.clone(),
                    html: controle.html,
                    mime: controle.mime.clone(),
                };
                crate::visao_do_controle::obter_na_visao_resumida(
                    &controle.instalacao,
                    &atual,
                    cli.unidade.as_deref(),
                    crate::dominio::Categoria::Recebidos,
                    None,
                    sessao.cookie,
                    &mut rede,
                )?
            } else {
                controle.html
            };
            let unidade = crate::controle_reconhecido::unidade_do_controle(&controle_html)?;
            ensure!(
                cli.unidade.as_ref().is_none_or(|u| u == &unidade),
                "Unidade ativa diferente da solicitada"
            );
            let (alvos, selecao) = caixa::selecionar(
                &controle.instalacao,
                &tela_com_mime(&controle.url, &controle_html, &controle.mime)?,
                &unidade,
                &args.processos,
            )?;
            let colheita = Colheita::do_cookie(
                indice,
                &controle.instalacao,
                sessao.cookie.valor()?,
                &controle.url,
            );
            colheita.colher(&controle_html, Some(&controle.mime));
            let ler_arvore = |alvo: &caixa::Alvo, rede: &mut Contador<'_, EnvioHttps>| {
                let pedido = leitura(&alvo.nup, Some(&unidade), true);
                if !indice.ligado()
                    && let Some(trabalho) = &alvo.trabalho
                    && let Some(lida) = abrir_arvore_pelo_trabalho_com_html(
                        sessao,
                        &pedido,
                        indice,
                        rede,
                        trabalho.as_str(),
                        &alvo.id,
                    )?
                {
                    return Ok((lida.arvore, lida.endereco));
                }
                abrir_para_escrever(sessao, &pedido, indice, rede)
                    .map(|(aberto, acoes)| (aberto.arvore, acoes.endereco_da_arvore))
            };
            let mut originais = Vec::new();
            if args.confirmar {
                for alvo in &alvos {
                    let (arvore, endereco) = ler_arvore(alvo, &mut rede)?;
                    conferir_arvore(alvo, &arvore)?;
                    originais.push((arvore, endereco));
                }
            }
            let url_selecao = selecao.url().to_owned();
            let mut mime = String::new();
            let resposta = enviar_submissao_via(selecao, sessao.cookie, |p, cookie| {
                let r = rede.post(p, cookie)?;
                mime.clone_from(&r.resposta.mime);
                Ok(r)
            })?;
            let RespostaDoEnvio::Html(html) = resposta else {
                anyhow::bail!("Seleção não abriu o formulário da inclusão");
            };
            let tela_form = tela_com_mime(&url_selecao, &html, &mime)?;
            let tp_resolvido = if let Some(nome) = args.texto_padrao.as_deref() {
                Some(
                    crate::documento_criar::texto_padrao::resolver_no_formulario(
                        &mut rede,
                        &controle.instalacao,
                        &tela_form,
                        sessao.cookie.valor()?,
                        nome,
                        "frmDocumentoGeracaoMultiplo",
                    )?,
                )
            } else {
                None
            };
            let hipotese_id = if args.nivel == crate::dominio::NivelDeCriacao::Restrito {
                let mut requisicoes_ajax = 0u32;
                Some(crate::processo_criar_hipotese::resolver(
                    &mut rede,
                    &controle.instalacao,
                    &tela_form,
                    sessao.cookie.valor()?,
                    &mut requisicoes_ajax,
                    args.hipotese_legal.as_deref(),
                )?)
            } else {
                None
            };
            let conteudo = match (args.modelo.as_ref(), tp_resolvido.as_ref()) {
                (Some(modelo), None) => formulario::ConteudoInicial::Modelo(modelo),
                (None, Some(tp)) => formulario::ConteudoInicial::TextoPadrao(tp),
                _ => anyhow::bail!("Informe --modelo ou --texto-padrao"),
            };
            let post = formulario::gerar_com_opcoes(
                &controle.instalacao,
                &tela_form,
                &unidade,
                &alvos,
                &args.tipo,
                conteudo,
                args.nivel,
                hipotese_id.as_deref(),
                args.bloco.as_deref(),
            )?;
            let mut incluidos = Vec::new();
            if args.confirmar {
                let retorno =
                    tentar_submissao_via(post, sessao.cookie, |p, cookie| rede.post(p, cookie));
                let mut falha = match retorno {
                    Ok(RespostaDoEnvio::Redirecionamento(r))
                        if aceito_com_bloco(
                            r.localizacao(),
                            r.url_do_envio(),
                            args.bloco.is_some(),
                        ) =>
                    {
                        None
                    }
                    Ok(RespostaDoEnvio::Redirecionamento(r)) => {
                        let detalhe = r
                            .localizacao()
                            .and_then(|u| consulta_do_controlador(u, r.url_do_envio()))
                            .and_then(|q| ConsultaDoControlador::ler(q).ok())
                            .map(|c| {
                                format!(
                                    "302 acao={:?} sem_rep={}",
                                    c.acao().ok(),
                                    c.sem_chaves_repetidas()
                                )
                            })
                            .unwrap_or_else(|| "302 fora do controlador".to_owned());
                        Some(anyhow::anyhow!(
                            "Resposta da geração não reconhecida ({detalhe})"
                        ))
                    }
                    Ok(RespostaDoEnvio::Html(html)) => {
                        let dom = crate::tela_html::arvore(&html);
                        let titulo = dom
                            .elementos("title")
                            .next()
                            .map(|n| n.texto().trim().to_owned())
                            .unwrap_or_default();
                        let forms: Vec<_> = dom
                            .elementos("form")
                            .filter_map(|f| f.atributo("id"))
                            .collect();
                        let msgs: Vec<_> = dom
                            .elementos("div")
                            .filter(|d| {
                                d.atributo("id").is_some_and(|i| i.contains("infraMensagens"))
                                    || d.atributo("class")
                                        .is_some_and(|c| c.contains("infraMensagens"))
                            })
                            .map(|d| d.texto().split_whitespace().collect::<Vec<_>>().join(" "))
                            .collect();
                        Some(anyhow::anyhow!(
                            "Resposta da geração não reconhecida (200 title={titulo:?} forms={forms:?} msgs={msgs:?})"
                        ))
                    }
                    Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro.into()),
                    Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Some(
                        crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
                            mensagem,
                        )
                        .into(),
                    ),
                    Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Some(erro.into()),
                };
                let resposta_post_reconhecida = falha.is_none();
                let mut processos_sem_prova = Vec::new();
                // Consulta todos os destinos após o único POST, mesmo se a resposta se perder.
                for (alvo, (antes, endereco)) in alvos.iter().zip(&originais) {
                    let efeito = (|| {
                        let pedido = leitura(&alvo.nup, Some(&unidade), false);
                        let arvore = if let Some(endereco) = endereco
                            && let Some(atual) = reler_arvore_publicada_com_unidade(
                                sessao, &pedido, indice, &mut rede, endereco, &alvo.id,
                            )? {
                            atual
                        } else {
                            ler_arvore(alvo, &mut rede)?.0
                        };
                        ocorrido(alvo, antes, &arvore, &args.tipo)
                    })();
                    match efeito {
                        Ok(incluido) => incluidos.push(incluido),
                        Err(erro) => {
                            processos_sem_prova.push(alvo.nup.as_str().to_owned());
                            falha.get_or_insert(erro);
                        }
                    }
                }
                let identidades_distintas = conferir_identidades_do_lote(&incluidos);
                if !identidades_distintas {
                    falha.get_or_insert_with(|| anyhow::anyhow!("Identidades repetidas no lote"));
                }
                if let Some(causa) = falha {
                    return Err(EvidenciaDoLote {
                        documentos_observados: incluidos,
                        processos_sem_prova,
                        resposta_post_reconhecida,
                        identidades_distintas,
                        requisicoes: rede.feitas(),
                    }
                    .erro(causa, cli.json));
                }
            }
            let estado = if args.confirmar {
                "confirmado"
            } else {
                "previa"
            };
            if cli.json {
                let mut valor = serde_json::json!({
                    "estado": estado,
                    "unidade": unidade,
                    "processos": args.processos,
                    "tipo": args.tipo,
                    "modelo": args.modelo.as_ref().map(|m| m.as_str()),
                    "texto_padrao": tp_resolvido.as_ref().map(|t| &t.nome),
                    "nivel": args.nivel,
                    "hipotese_legal": hipotese_id,
                    "bloco": args.bloco,
                    "documentos": incluidos,
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!(
                    "{}",
                    recibo_humano_com_opcoes(
                        &unidade,
                        &args.tipo,
                        args.modelo.as_ref().map(|m| m.as_str()),
                        tp_resolvido.as_ref().map(|t| t.nome.as_str()),
                        args.nivel,
                        hipotese_id.as_deref(),
                        args.bloco.as_deref(),
                        &args.processos,
                        &incluidos,
                        args.confirmar,
                    )
                );
            }
            Ok(())
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lote_exige_ids_e_numeros_sei_distintos_em_todas_as_arvores() {
        let casos: &[(&[(&str, &str)], bool)] = &[
            (&[("7", "001"), ("8", "002")], true),
            (&[("7", "001"), ("7", "002")], false),
            (&[("7", "001"), ("8", "001")], false),
            (&[("7", "001"), ("7", "001")], false),
            (&[("007", "001"), ("7", "1")], true),
            (&[("7", "001"), ("8", "002"), ("9", "001")], false),
            (&[("7", "001"), ("8", "002"), ("7", "003")], false),
            (&[("7", "001"), ("8", "002"), ("9", "003")], true),
        ];
        for (pares, esperado) in casos {
            let incluidos: Vec<_> = pares
                .iter()
                .enumerate()
                .map(|(i, (id, numero))| Incluido {
                    processo: format!("processo-{i}"),
                    id_procedimento: i.to_string(),
                    documento: (*numero).to_owned(),
                    id_documento: (*id).to_owned(),
                })
                .collect();
            assert_eq!(conferir_identidades_do_lote(&incluidos), *esperado);
        }
    }
}
