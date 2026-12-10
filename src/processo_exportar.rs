//! Geração nativa de PDF/ZIP (#889). Não executa JavaScript,
//! não fabrica links e não repete a geração.
use crate::acao_do_sei::AcaoDoSei;
use crate::anexo_documento::LimiteDoAnexo;
use crate::arquivo_privado::{Parcial, Politica, conferir_diretorios};
use crate::arvore_processo::{conferir_endereco_relativo, documento_inacessivel};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
    localizar_formulario, valor_da_lupa,
};
use crate::indice_local::{ChaveDoLink, IndiceLocal, UrlAssinada, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso, abrir_para_escrever};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::resposta_binaria::RespostaBinaria;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context as _, bail, ensure};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

mod selecao_zip;

struct OfertaIntegral {
    instalacao: Instalacao,
    geracao: String,
    unidade: String,
    id: String,
    acao: AcaoDoSei,
    url: UrlAssinada,
}

impl OfertaIntegral {
    fn esquecer(&self, indice: &IndiceLocal) {
        indice.esquecer_link_lido(
            &self.instalacao,
            ChaveDoLink {
                geracao_sessao: &self.geracao,
                unidade: &self.unidade,
                acao: self.acao,
                alvo: &self.id,
            },
            self.url.url(),
        );
    }
}

fn oferta_integral_guardada(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    formato: Formato,
    indice: &IndiceLocal,
) -> Option<OfertaIntegral> {
    let instalacao = Instalacao::interpretar(sessao.origem).ok()?;
    let cookie = sessao.cookie.lido().ok()?;
    let unidade = unidade_dos_links(sessao.url_do_controle).ok()?;
    let sistema =
        crate::consulta_do_controlador::id_decimal(sessao.url_do_controle, "infra_sistema").ok()?;
    if sistema.parse::<u64>().ok().filter(|id| *id > 0).is_none() {
        return None;
    }
    let id = indice.id_por_nup(&instalacao, numero.as_str())?;
    let acao = match formato {
        Formato::Pdf => AcaoDoSei::ProcedimentoGerarPdf,
        Formato::Zip => AcaoDoSei::ProcedimentoGerarZip,
    };
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let chave = ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: &unidade,
        acao,
        alvo: &id,
    };
    let link = indice.link(&instalacao, chave)?;
    if crate::consulta_do_controlador::id_decimal(link.url(), "id_procedimento").ok()
        != Some(id.as_str())
        || crate::consulta_do_controlador::id_decimal(link.url(), "infra_sistema").ok()
            != Some(sistema)
        || crate::consulta_do_controlador::id_decimal(link.url(), "infra_unidade_atual").ok()
            != Some(unidade.as_str())
    {
        indice.esquecer_link_lido(&instalacao, chave, link.url());
        return None;
    }
    Some(OfertaIntegral {
        instalacao,
        geracao,
        unidade,
        id,
        acao,
        url: link,
    })
}

#[derive(Clone, Copy, Debug, clap::ValueEnum, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Formato {
    Pdf,
    Zip,
}

impl Formato {
    fn operacao(self, seletiva: bool) -> OperacaoDeFormulario {
        let (acao, formulario) = match self {
            Self::Pdf => (AcaoDoSei::ProcedimentoGerarPdf, "frmProcedimentoPdf"),
            Self::Zip => (AcaoDoSei::ProcedimentoGerarZip, "frmProcedimentoZip"),
        };
        OperacaoDeFormulario {
            acao,
            formulario,
            envio: EnvioDoFormulario::SubmitPorScript,
            campos_ocultos_exigidos: if seletiva {
                &["hdnFlagGerar", "hdnDocumentosApenas"]
            } else {
                &["hdnFlagGerar"]
            },
            campos_ocultos_reescritos: if seletiva {
                &["hdnFlagGerar", "hdnDocumentosApenas"]
            } else {
                &["hdnFlagGerar"]
            },
            campos_usuario: &["rdoTipo"],
            resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
            unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
            efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
                evidencia: "UnB: Todos caabe699, gerar_arquivo; sem escrita cadastral observada",
            },
        }
    }

    fn mime(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Zip => "application/zip",
        }
    }

    fn assinatura(self, bytes: &[u8]) -> bool {
        match self {
            Self::Pdf => bytes.starts_with(b"%PDF-"),
            Self::Zip => bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06"),
        }
    }
}

fn submissao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    id: &str,
    formato: Formato,
    unidade: Option<&str>,
    selecao: Option<&str>,
) -> anyhow::Result<SubmissaoDerivada> {
    let operacao = formato.operacao(selecao.is_some());
    let modo = if selecao.is_some() { "A" } else { "T" };
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, operacao.formulario)?;
    let action = form
        .atributo("action")
        .context("ActionDeExportacaoAusente")?;
    conferir_endereco_relativo(instalacao, action, operacao.acao, id)?;
    let oferecidos = form
        .descendentes()
        .filter(|e| {
            e.nome() == "input"
                && e.atributo("type") == Some("radio")
                && e.atributo("name") == Some("rdoTipo")
                && e.atributo("value") == Some(modo)
                && !e.presente("disabled")
        })
        .count();
    ensure!(oferecidos == 1, "OpcaoDeExportacaoNaoPublicadaUmaVez");
    let mut campos = vec![("rdoTipo", modo), ("hdnFlagGerar", "1")];
    if let Some(valor) = selecao {
        campos.push(("hdnDocumentosApenas", valor));
    }
    Ok(derivar_submissao(
        &operacao, instalacao, tela, unidade, &campos,
    )?)
}

/// Forma literal observada em `gerar_pdf_resposta.html`; nunca executa script.
fn endereco_download(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    ensure!(
        dom.elementos("iframe")
            .filter(|e| e.atributo("id") == Some("ifrDownload"))
            .count()
            == 1,
        "IframeDownloadAusenteOuRepetido"
    );
    let mut urls = Vec::new();
    for script in dom.elementos("script").filter(|e| !e.presente("src")) {
        let texto = script.texto();
        for linha in texto.lines() {
            if let Some(url) = linha
                .trim()
                .strip_prefix("document.getElementById('ifrDownload').src = '")
                .and_then(|linha| linha.strip_suffix("';"))
            {
                urls.push(url.to_owned());
            }
        }
    }
    let [url] = urls.as_slice() else {
        bail!("DownloadNaoPublicadoUmaVez");
    };
    Ok(conferir_endereco_relativo(
        instalacao,
        url,
        AcaoDoSei::ExibirArquivo,
        id,
    )?)
}

#[derive(serde::Serialize)]
struct Arquivo {
    tamanho_bytes: u64,
    sha256: String,
}

fn gravar<R: Read>(
    mut resposta: RespostaBinaria<R>,
    formato: Formato,
    saida: &Path,
    limite: LimiteDoAnexo,
    documentos: &[String],
) -> anyhow::Result<Arquivo> {
    ensure!(resposta.status == 200, "DownloadNaoRetornou200");
    let tipos = resposta.valores("content-type");
    ensure!(
        matches!(tipos.as_slice(), [tipo] if tipo.split(';').next().is_some_and(|t| t.trim().eq_ignore_ascii_case(formato.mime()))),
        "TipoDoDownloadDivergente"
    );
    let politica = Politica::exclusiva()
        .diretorio_do_usuario()
        .com_limite(limite.bytes());
    let mut pdf = [0u8; 5];
    let mut zip = [0u8; 4];
    let prefixo: &mut [u8] = match formato {
        Formato::Pdf => &mut pdf,
        Formato::Zip => &mut zip,
    };
    resposta.corpo.read_exact(prefixo)?;
    ensure!(
        formato.assinatura(prefixo),
        "AssinaturaDoDownloadDivergente"
    );
    let mut parcial = Parcial::abrir(saida, politica)?;
    let mut hash = Sha256::new();
    parcial.escrever(prefixo)?;
    let mut tamanho = u64::try_from(prefixo.len())?;
    hash.update(prefixo);
    let mut bloco = [0u8; 16 * 1024];
    loop {
        let lido = resposta.corpo.read(&mut bloco)?;
        if lido == 0 {
            break;
        }
        let bytes = bloco.get(..lido).context("LeituraAcimaDoBloco")?;
        parcial.escrever(bytes)?;
        hash.update(bytes);
        tamanho += u64::try_from(lido)?;
    }
    let comprimentos = resposta.valores("content-length");
    ensure!(
        comprimentos.is_empty()
            || matches!(comprimentos.as_slice(), [c] if c.parse::<u64>().ok() == Some(tamanho)),
        "ComprimentoDoDownloadDivergente"
    );
    if matches!(formato, Formato::Zip) && !documentos.is_empty() {
        selecao_zip::conferir(parcial.leitor()?, documentos, limite.bytes())?;
    }
    parcial.confirmar()?;
    Ok(Arquivo {
        tamanho_bytes: tamanho,
        sha256: hex::encode(hash.finalize()),
    })
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroSelecao {
    DocumentoSelecionadoForaDaArvore,
    IdentidadeDocumentalAmbigua,
    DocumentoSelecionadoRepetido,
    DocumentoSelecionadoInacessivel,
}

/// Nº SEI é opaco; resolve univocamente o ID interno da árvore.
fn selecao_da_arvore(
    documentos: &[crate::arvore_processo::DocumentoNaArvore],
    pedidos: &[String],
    html: &str,
    instalacao: &Instalacao,
) -> Result<String, ErroSelecao> {
    let mut selecionados = Vec::new();
    for pedido in pedidos {
        let mut candidatos = documentos
            .iter()
            .filter(|doc| doc.numero_sei.as_deref() == Some(pedido.as_str()));
        let doc = candidatos
            .next()
            .ok_or(ErroSelecao::DocumentoSelecionadoForaDaArvore)?;
        if candidatos.next().is_some() {
            return Err(ErroSelecao::IdentidadeDocumentalAmbigua);
        }
        if selecionados.iter().any(|(id, _)| *id == doc.id.as_str()) {
            return Err(ErroSelecao::DocumentoSelecionadoRepetido);
        }
        if !doc.natureza.cancelamento.cancelado()
            && documento_inacessivel(instalacao, html, &doc.id)
        {
            return Err(ErroSelecao::DocumentoSelecionadoInacessivel);
        }
        let numero = pedido.as_str();
        // Hipótese de título da lupa baseada no oráculo Todos; não é POST capturado.
        let sufixo = format!(" ({numero})");
        let tipo = doc.rotulo.strip_suffix(&sufixo).unwrap_or(&doc.rotulo);
        selecionados.push((doc.id.as_str(), format!("{numero} - {tipo} ")));
    }
    Ok(valor_da_lupa(
        selecionados
            .iter()
            .map(|(id, titulo)| (*id, titulo.as_str())),
    ))
}

struct Pedido<'a> {
    numero: &'a NumeroProcesso,
    unidade: Option<&'a str>,
    formato: Formato,
    saida: &'a Path,
    limite: LimiteDoAnexo,
    documentos: &'a [String],
}

fn exportar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &Pedido<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> anyhow::Result<(Arquivo, u8)> {
    let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
    let mut rede = Contador::novo(envio);
    let cookie = sessao.cookie.lido()?;
    let direto = if pedido.documentos.is_empty() {
        oferta_integral_guardada(sessao, pedido.numero, pedido.formato, indice)
    } else {
        None
    };
    let post_direto = if let Some(oferta) = direto {
        match obter_tela(&mut rede, &cookie, oferta.url.url()) {
            Ok((html, mime)) => {
                let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
                    .context("CharsetNaoReconhecido")?;
                let tela = TelaServida {
                    url: oferta.url.url(),
                    html: &html,
                    codificacao,
                };
                match submissao(
                    &instalacao,
                    &tela,
                    &oferta.id,
                    pedido.formato,
                    pedido.unidade,
                    None,
                ) {
                    Ok(post) => Some((oferta.id, post)),
                    Err(_) => {
                        oferta.esquecer(indice);
                        None
                    }
                }
            }
            Err(FalhaDaTela::Transporte(falha))
                if falha
                    .status_http()
                    .is_some_and(|status| matches!(status.status, 404 | 410)) =>
            {
                oferta.esquecer(indice);
                None
            }
            Err(falha) => return Err(falha.into()),
        }
    } else {
        None
    };
    let (id, post) = if let Some(post) = post_direto {
        post
    } else {
        let (aberto, acoes) = abrir_para_escrever(
            sessao,
            &leitura(pedido.numero, pedido.unidade, pedido.unidade.is_some()),
            indice,
            &mut rede,
        )?;
        let selecao = if pedido.documentos.is_empty() {
            None
        } else {
            Some(selecao_da_arvore(
                &aberto.arvore.documentos,
                pedido.documentos,
                &acoes.html_da_arvore,
                &instalacao,
            )?)
        };
        let id = aberto.arvore.processo.id;
        let link = match pedido.formato {
            Formato::Pdf => acoes.exportacao.pdf,
            Formato::Zip => acoes.exportacao.zip,
        }?
        .context("ExportacaoNaoOferecida")?;
        let (html, mime) = obter_tela(&mut rede, &cookie, link.as_str())?;
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("CharsetNaoReconhecido")?;
        let tela = TelaServida {
            url: link.as_str(),
            html: &html,
            codificacao,
        };
        let post = submissao(
            &instalacao,
            &tela,
            &id,
            pedido.formato,
            pedido.unidade,
            selecao.as_deref(),
        )?;
        (id, post)
    };
    let RespostaDoEnvio::Html(resposta) =
        enviar_submissao_via(post, sessao.cookie, |submissao, cookie| {
            rede.post_exportacao(submissao, cookie)
        })?
    else {
        bail!("GeracaoRedirecionada");
    };
    let url = endereco_download(&instalacao, &resposta, &id)?;
    let binario = rede.get_binario_exportacao(&url, &cookie, pedido.limite.para_o_transporte())?;
    let arquivo = gravar(
        binario,
        pedido.formato,
        pedido.saida,
        pedido.limite,
        pedido.documentos,
    )?;
    Ok((arquivo, rede.feitas()))
}

fn recibo_humano(pedido: &Pedido<'_>, arquivo: &Arquivo) -> String {
    let formato = match pedido.formato {
        Formato::Pdf => "PDF",
        Formato::Zip => "ZIP",
    };
    let escopo = if pedido.documentos.is_empty() {
        "integral solicitado".to_string()
    } else {
        format!("seletivo solicitado: {}", pedido.documentos.join(", "))
    };
    let verificacao = if matches!(pedido.formato, Formato::Zip) && !pedido.documentos.is_empty() {
        "Membros nominais do ZIP seletivo conferidos; conteúdo documental não autenticado."
    } else {
        "Completude e conteúdo documental não verificados."
    };
    format!(
        "Exportado {}: {} bytes.\nFormato: {formato}; escopo: {escopo}.\nArquivo: {:?}\nSHA-256: {}\n{verificacao}",
        pedido.numero.as_str(),
        arquivo.tamanho_bytes,
        pedido.saida,
        arquivo.sha256
    )
}

pub(crate) fn tentar_exportar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Exportar {
                numero,
                formato,
                saida,
                documentos,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let limite = LimiteDoAnexo::do_ambiente().context("LimiteDeDownloadInvalido")?;
            conferir_diretorios(saida, Politica::exclusiva().diretorio_do_usuario())?;
            let pedido = Pedido {
                numero,
                unidade: cli.unidade.as_deref(),
                formato: *formato,
                saida,
                limite,
                documentos,
            };
            let (arquivo, requisicoes) = exportar(sessao, &pedido, indice, &mut EnvioHttps)?;
            if cli.json {
                let mut valor = serde_json::json!({
                    "numero": numero.as_str(),
                    "formato": formato,
                    "arquivo": saida,
                    "tamanho_bytes": arquivo.tamanho_bytes,
                    "sha256": arquivo.sha256,
                    "requisicoes": requisicoes,
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!("{}", recibo_humano(&pedido, &arquivo));
            }
            Ok(())
        },
    ))
}

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod tests;
