//! Inclusão em lote pela caixa do SEI.
#[cfg(test)]
mod acervo;
mod caixa;
mod formulario;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ArvoreLida;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::consulta_do_controlador;
use crate::processo::NumeroProcesso;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

pub(super) fn conferir_pedido(nups: &[NumeroProcesso]) -> Result<()> {
    let distintos: BTreeSet<_> = nups.iter().map(NumeroProcesso::as_str).collect();
    ensure!(
        nups.len() >= 2 && distintos.len() == nups.len(),
        "Informe ao menos dois processos distintos"
    );
    Ok(())
}

pub(crate) fn aceito(location: Option<&str>, post: &str) -> bool {
    location
        .and_then(|url| consulta_do_controlador(url, post))
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|q| {
            q.sem_chaves_repetidas()
                && q.acao() == Ok(AcaoDoSei::ProcedimentoControlar.como_na_url())
        })
}

#[derive(Debug, serde::Serialize)]
struct Incluido {
    processo: String,
    id_procedimento: String,
    documento: String,
    id_documento: String,
}

fn recibo_humano(
    unidade: &str,
    tipo: &str,
    modelo: &str,
    processos: &[NumeroProcesso],
    incluidos: &[Incluido],
    confirmar: bool,
) -> String {
    let estado = if confirmar { "confirmado" } else { "previa" };
    let mut linhas = vec![
        format!(
            "Inclusão de {tipo:?} em {} processos ({estado})",
            processos.len()
        ),
        format!("Unidade: {unidade:?}; modelo SEI: {modelo:?}; acesso: público"),
    ];
    if confirmar {
        for item in incluidos {
            linhas.push(format!("{} {}", item.processo, item.documento));
        }
        linhas.push("Documentos novos conferidos nas árvores dos destinos.".into());
    } else {
        for processo in processos {
            linhas.push(format!("Destino: {}", processo.as_str()));
        }
        linhas.push("Nenhum documento criado. Confirmação somente em treinamento.".into());
    }
    linhas.join("\n")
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
            && arvore.documentos_incluidos
            && !arvore.pastas_nao_carregadas,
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
    use crate::formulario_web::{RespostaDoEnvio, enviar_submissao_via};
    use crate::processo_concluir::escrita::{Contador, leitura};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::{
        abrir_arvore_pelo_trabalho_com_html, abrir_para_escrever,
        reler_arvore_publicada_com_unidade,
    };
    use crate::transporte::envio_post::ler_tela_via;
    use crate::visao_do_controle::{EnvioDoControle as _, EnvioHttps};
    use crate::{Documento, DocumentoAcao, Domain};
    const INCERTO: &str =
        "InclusaoMultiplaIncerta: confira as árvores de todos os processos antes de repetir";

    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Incluir {
                processos,
                tipo,
                modelo,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(conferir_pedido(processos).and_then(|()| {
        com_sessao(cli, |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
            }
            let mut transporte = EnvioHttps;
            let mut rede = Contador::novo(&mut transporte);
            let controle = ler_tela_via(
                sessao.url_do_controle,
                sessao.cookie,
                sessao.origem,
                |url, cookie| rede.get(url, cookie),
            )?;
            let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
            ensure!(
                cli.unidade.as_ref().is_none_or(|u| u == &unidade),
                "Unidade ativa diferente da solicitada"
            );
            let (alvos, selecao) = caixa::selecionar(
                &controle.instalacao,
                &tela_com_mime(&controle.url, &controle.html, &controle.mime)?,
                &unidade,
                processos,
            )?;
            let colheita = Colheita::do_cookie(
                indice,
                &controle.instalacao,
                sessao.cookie.valor()?,
                &controle.url,
            );
            colheita.colher(&controle.html, Some(&controle.mime));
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
            if *confirmar {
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
            let post = formulario::gerar(
                &controle.instalacao,
                &tela_com_mime(&url_selecao, &html, &mime)?,
                &unidade,
                &alvos,
                tipo,
                modelo,
            )?;
            let mut incluidos = Vec::new();
            if *confirmar {
                let retorno =
                    enviar_submissao_via(post, sessao.cookie, |p, cookie| rede.post(p, cookie));
                // Consulta todos os destinos após o único POST, mesmo se a resposta se perder.
                let efeitos: Vec<_> = alvos
                    .iter()
                    .zip(&originais)
                    .map(|(alvo, (antes, endereco))| {
                        let pedido = leitura(&alvo.nup, Some(&unidade), false);
                        let arvore = if let Some(endereco) = endereco
                            && let Some(atual) = reler_arvore_publicada_com_unidade(
                                sessao, &pedido, indice, &mut rede, endereco, &alvo.id,
                            )? {
                            atual
                        } else {
                            ler_arvore(alvo, &mut rede)?.0
                        };
                        ocorrido(alvo, antes, &arvore, tipo)
                    })
                    .collect();
                let RespostaDoEnvio::Redirecionamento(r) = retorno.context(INCERTO)? else {
                    anyhow::bail!(INCERTO);
                };
                ensure!(aceito(r.localizacao(), r.url_do_envio()), INCERTO);
                incluidos = efeitos
                    .into_iter()
                    .collect::<Result<_>>()
                    .context(INCERTO)?;
                ensure!(conferir_identidades_do_lote(&incluidos), INCERTO);
            }
            let estado = if *confirmar { "confirmado" } else { "previa" };
            if cli.json {
                let mut valor = serde_json::json!({
                    "estado": estado,
                    "unidade": unidade,
                    "processos": processos,
                    "tipo": tipo,
                    "modelo": modelo.as_str(),
                    "documentos": incluidos,
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!(
                    "{}",
                    recibo_humano(
                        &unidade,
                        tipo,
                        modelo.as_str(),
                        processos,
                        &incluidos,
                        *confirmar,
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
    fn recibo_humano_exibe_destinos_modelo_e_efeito() {
        let processos = [
            NumeroProcesso::novo("00001.000001/2026-01").unwrap(),
            NumeroProcesso::novo("00001.000002/2026-02").unwrap(),
        ];
        let previa = recibo_humano("TESTE", "Despacho", "007", &processos, &[], false);
        assert!(previa.contains("Unidade: \"TESTE\"; modelo SEI: \"007\"; acesso: público"));
        assert!(previa.contains("Destino: 00001.000001/2026-01"));
        assert!(previa.contains("Destino: 00001.000002/2026-02"));
        assert!(previa.contains("Nenhum documento criado"));
        let incluidos = [
            Incluido {
                processo: processos[0].as_str().into(),
                id_procedimento: "7".into(),
                documento: "001".into(),
                id_documento: "91".into(),
            },
            Incluido {
                processo: processos[1].as_str().into(),
                id_procedimento: "8".into(),
                documento: "002".into(),
                id_documento: "92".into(),
            },
        ];
        let recibo = recibo_humano("TESTE", "Despacho", "007", &processos, &incluidos, true);
        assert!(recibo.contains("00001.000001/2026-01 001"));
        assert!(recibo.contains("00001.000002/2026-02 002"));
        assert!(recibo.contains("conferidos nas árvores"));
        assert!(!recibo.contains("Nenhum documento criado"));
    }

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
