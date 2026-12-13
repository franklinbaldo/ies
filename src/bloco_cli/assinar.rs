//! `ies bloco assinar BLOCO [--documento NUMERO ...] [--cargo TEXTO] [--confirmar]`
//! Assina documentos de um bloco de assinatura a partir de `rel_bloco_protocolo_listar`:
//! prévia sem POST mutador; com `--confirmar`, um único POST de assinatura
//! (`frmAssinaturas`, `hdnFormaAutenticacao=S`) e releitura independente da tabela do bloco.
mod tela;
#[cfg(test)]
mod tests;

use super::documentos::{observar_assinatura, reler_assinatura};
use super::{EnvioDoControle, EnvioHttps, ReferenciasDaSessao, abertura::Abertura};
use crate::colheita_do_controle::Colheita;
use crate::documento::NumeroDocumento;
use crate::documento_assinar::tela::{assinatura_realizada, conferir_tela_de_assinatura};
use crate::formulario_web::{FalhaNaTentativa, RespostaDoEnvio, tentar_submissao_via};
use crate::indice_local::IndiceLocal;
use crate::{Cli, configuracao};
use anyhow::{Context as _, bail, ensure};
use serde::Serialize;
use tela::{
    LinhaAssinatura, assinatura_do_usuario, decimal, derivar_post_assinatura, extrair_action_modal,
    extrair_linhas, extrair_links_individuais, ler_tela_por_get, obter_tela_assinatura_modal,
    selecionar_alvos,
};

#[derive(Debug, Serialize)]
struct Recibo {
    unidade: String,
    bloco: String,
    assinante: String,
    cargo: Option<String>,
    cargo_da_tela: Option<String>,
    cargos: Vec<String>,
    pendentes: Vec<LinhaAssinatura>,
    ja_assinados: Vec<LinhaAssinatura>,
    assinaturas_depois: Option<Vec<LinhaAssinatura>>,
    confirmado: bool,
    alterado: bool,
    ja_assinado_pela_sessao: bool,
    requisicoes: usize,
}

#[allow(clippy::too_many_arguments)]
fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    unidade: Option<&str>,
    bloco: &str,
    documentos: &[NumeroDocumento],
    cargo: Option<&str>,
    confirmar: bool,
    credenciais: Option<&crate::sessao_login::Credenciais>,
    envio: &mut V,
) -> anyhow::Result<Recibo> {
    let foto = observar_assinatura(Abertura::nova(sessao, colheita, envio), unidade, bloco)?;
    let mut requisicoes = foto.requisicoes;
    ensure!(!foto.detalhe.itens.is_empty(), "BlocoVazioParaAssinar");
    ensure!(
        foto.detalhe.itens.len() == foto.detalhe.total_declarado,
        "DetalheDoBlocoParcial"
    );
    let linhas = extrair_linhas(&foto, bloco)?;
    let alvos_idx = selecionar_alvos(&linhas, documentos)?;
    let links = extrair_links_individuais(&foto.html, &foto.instalacao, &foto.url, bloco, &linhas)?;
    let action_modal = extrair_action_modal(&foto.html, &foto.instalacao, &foto.url, bloco)?;
    let cookie = sessao.cookie().valor()?;

    let primeira_idx = alvos_idx[0];
    let (tela_inicial, cache_single) = if let Some(url_get) = &links[primeira_idx] {
        let (html, mime, tela) =
            ler_tela_por_get(url_get, &linhas[primeira_idx].id_documento, cookie, envio)?;
        requisicoes += 1;
        (tela, Some((primeira_idx, url_get.clone(), html, mime)))
    } else if let Some(action) = action_modal.as_deref() {
        let id_unico = linhas[primeira_idx].id_documento.as_str();
        let (url_modal, html, mime) =
            obter_tela_assinatura_modal(&foto, bloco, action, &[id_unico], cookie, envio)?;
        requisicoes += 1;
        let tela = conferir_tela_de_assinatura(&html, id_unico)?;
        (tela, Some((primeira_idx, url_modal, html, mime)))
    } else {
        bail!("OfertaDeAssinaturaAusenteNoBloco");
    };

    if let Some(cargo_pedido) = cargo {
        ensure!(
            tela_inicial.cargos.iter().any(|c| c == cargo_pedido),
            "CargoNaoOferecidoPelaTela"
        );
    }

    let mut pendentes = Vec::new();
    let mut pendentes_idx = Vec::new();
    let mut ja_assinados = Vec::new();
    for idx in alvos_idx {
        let linha = &linhas[idx];
        if linha
            .assinaturas
            .iter()
            .any(|s| assinatura_do_usuario(s, &tela_inicial.assinante))
        {
            ja_assinados.push(linha.clone());
        } else {
            pendentes.push(linha.clone());
            pendentes_idx.push(idx);
        }
    }

    if pendentes.is_empty() {
        return Ok(Recibo {
            unidade: foto.unidade,
            bloco: bloco.to_owned(),
            assinante: tela_inicial.assinante,
            cargo: cargo.map(str::to_owned),
            cargo_da_tela: tela_inicial.cargo_da_tela,
            cargos: tela_inicial.cargos,
            pendentes,
            ja_assinados,
            assinaturas_depois: None,
            confirmado: confirmar,
            alterado: false,
            ja_assinado_pela_sessao: true,
            requisicoes,
        });
    }

    let mut assinaturas_depois = None;
    let mut alterado = false;
    if confirmar {
        let cargo_pedido = cargo.context("CargoObrigatorioParaConfirmar")?;
        let credenciais = credenciais.context("CredenciaisAusentes")?;
        let (url_form, html_form, mime_form, tela_form) = if let [unico_idx] =
            pendentes_idx.as_slice()
        {
            match cache_single {
                Some((cached_idx, u, h, m)) if cached_idx == *unico_idx => {
                    (u, h, m, tela_inicial.clone())
                }
                _ => {
                    let id_doc = linhas[*unico_idx].id_documento.as_str();
                    if let Some(url_get) = &links[*unico_idx] {
                        let (h, m, t) = ler_tela_por_get(url_get, id_doc, cookie, envio)?;
                        requisicoes += 1;
                        (url_get.clone(), h, m, t)
                    } else {
                        let action = action_modal
                            .as_deref()
                            .context("OfertaDeAssinaturaAusenteNoBloco")?;
                        let (u, h, m) = obter_tela_assinatura_modal(
                            &foto,
                            bloco,
                            action,
                            &[id_doc],
                            cookie,
                            envio,
                        )?;
                        requisicoes += 1;
                        let t = conferir_tela_de_assinatura(&h, id_doc)?;
                        (u, h, m, t)
                    }
                }
            }
        } else {
            let action = action_modal
                .as_deref()
                .context("OfertaDeAssinaturaMultiplaAusenteNoBloco")?;
            let ids: Vec<&str> = pendentes.iter().map(|l| l.id_documento.as_str()).collect();
            let esperado = ids.join(",");
            let (u, h, m) = obter_tela_assinatura_modal(&foto, bloco, action, &ids, cookie, envio)?;
            requisicoes += 1;
            let t = conferir_tela_de_assinatura(&h, &esperado)?;
            (u, h, m, t)
        };

        ensure!(
            tela_form.cargos.iter().any(|c| c == cargo_pedido),
            "CargoNaoOferecidoPelaTela"
        );
        let submissao = derivar_post_assinatura(
            &foto.instalacao,
            &url_form,
            &html_form,
            &mime_form,
            &foto.unidade,
            &tela_form,
            cargo_pedido,
            credenciais.senha(),
        )?;
        let envio_res = tentar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        requisicoes += 1;
        let recusa_explicita = match envio_res {
            Ok(RespostaDoEnvio::Html(resp_html)) => {
                let _ = assinatura_realizada(&resp_html);
                None
            }
            Ok(RespostaDoEnvio::Redirecionamento(_)) => None,
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(msg)) => Some(msg),
            Err(FalhaNaTentativa::AposChamarTransporte(_)) => None,
            Err(FalhaNaTentativa::AntesDoTransporte(e)) => return Err(e.into()),
        };
        if let Some(msg) = recusa_explicita {
            bail!("AssinaturaRecusadaPeloSei: {msg}");
        }
        let limite = "Assinatura no bloco com efeito incerto. Consulte o bloco antes de repetir";
        let releitura = reler_assinatura(Abertura::nova(sessao, colheita, envio), &foto, bloco)
            .context(limite)?;
        requisicoes += releitura.requisicoes;
        let depois_linhas = extrair_linhas(&releitura, bloco).context(limite)?;
        let assinatura_esperada =
            format!("{} / {}", tela_form.assinante.trim(), cargo_pedido.trim());
        let mut verificadas = Vec::with_capacity(pendentes.len());
        for antes in &pendentes {
            let depois = depois_linhas
                .iter()
                .find(|l| l.id_documento == antes.id_documento && l.documento == antes.documento)
                .context(limite)?;
            let tem_assinatura = depois.assinaturas.iter().any(|s| s == &assinatura_esperada);
            ensure!(
                tem_assinatura && depois.assinaturas.len() > antes.assinaturas.len(),
                limite
            );
            verificadas.push(depois.clone());
        }
        assinaturas_depois = Some(verificadas);
        alterado = true;
    }

    Ok(Recibo {
        unidade: foto.unidade,
        bloco: bloco.to_owned(),
        assinante: tela_inicial.assinante,
        cargo: cargo.map(str::to_owned),
        cargo_da_tela: tela_inicial.cargo_da_tela,
        cargos: tela_inicial.cargos,
        pendentes,
        ja_assinados,
        assinaturas_depois,
        confirmado: confirmar,
        alterado,
        ja_assinado_pela_sessao: false,
        requisicoes,
    })
}

pub(super) fn executar(
    cli: &Cli,
    bloco: &str,
    documentos: &[NumeroDocumento],
    cargo: Option<&str>,
    confirmar: bool,
) -> anyhow::Result<()> {
    ensure!(decimal(bloco), "IdentidadeDoBlocoInvalida");
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let credenciais = if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoAssinar,
            sessao.origem(),
        )?;
        Some(crate::documento_assinar_cli::credenciais(sessao.origem())?)
    } else {
        None
    };
    let mut envio = EnvioHttps;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        &sessao,
        &colheita,
        cli.unidade.as_deref(),
        bloco,
        documentos,
        cargo,
        confirmar,
        credenciais.as_ref(),
        &mut envio,
    )?;
    imprimir(&recibo, cli.json)?;
    Ok(())
}

fn imprimir(recibo: &Recibo, json_out: bool) -> anyhow::Result<()> {
    if json_out {
        println!("{}", serde_json::to_string_pretty(recibo)?);
    } else if recibo.ja_assinado_pela_sessao {
        println!(
            "IES: todos os documentos alvo do bloco {} já estão assinados por {}.",
            recibo.bloco, recibo.assinante
        );
    } else if recibo.alterado {
        println!(
            "IES: {} documento(s) do bloco {} assinados e conferidos na unidade {}.",
            recibo.pendentes.len(),
            recibo.bloco,
            recibo.unidade
        );
    } else {
        println!(
            "IES: prévia de assinatura no bloco {} ({} pendente(s), {} já assinado(s) por {}).",
            recibo.bloco,
            recibo.pendentes.len(),
            recibo.ja_assinados.len(),
            recibo.assinante
        );
    }
    Ok(())
}
