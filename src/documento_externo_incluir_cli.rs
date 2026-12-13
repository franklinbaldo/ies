//! #332 — inspeção do arquivo local antes de abrir sessão/rede.
//! Não apresentar este resultado como prévia do formulário do SEI.
use crate::documento_externo_incluir::{
    cadastro_envio::{FormatoExterno, OpcoesCadastro},
    contem_controle_de_apresentacao,
    fluxo::{ErroIncluirExterno, executar_previa_com_opcoes, validar_opcoes_externas},
    inspecionar_arquivo,
};
#[path = "documento_externo_incluir_cli/confirmar.rs"]
mod confirmar_remoto;

use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain, Processo, ProcessoAcao};
use serde_json::json;
use std::path::{Path, PathBuf};

/// Tipo externo vazio ou com caractere de controle: erro de uso (saída 2),
/// antes de qualquer arquivo ou requisição.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum FalhaTipoExterno {
    Vazio,
    Controle,
}

pub(crate) fn tipo_externo(tipo: &str) -> Result<String, FalhaTipoExterno> {
    if contem_controle_de_apresentacao(tipo) {
        return Err(FalhaTipoExterno::Controle);
    }
    if tipo.trim().is_empty() {
        return Err(FalhaTipoExterno::Vazio);
    }
    Ok(tipo.to_owned())
}

/// Apresentação da inspeção local: não sugere que o SEI foi consultado.
fn apresentar_inspecao_local(
    cli: &Cli,
    processo: &crate::processo::NumeroProcesso,
    tipo: &str,
    pdf: &crate::documento_externo_incluir::PdfLocal,
) {
    if cli.json {
        println!(
            "{}",
            json!({
                "escopo": "inspecao_local",
                "processo": processo.as_str(),
                "tipo_solicitado": tipo,
                "arquivo": arquivo_json(pdf),
                "cadastro_sei_observado": false,
                "previa_remota": false,
                "confirmado": false,
                "requisicoes": 0,
                "escrita_remota": false
            })
        );
    } else {
        println!(
            "IES: arquivo local {} ({} bytes, SHA-256 {}) inspecionado para {}. Tipo solicitado: {}. Nenhuma tela do SEI foi consultada; não é prévia remota e nenhuma escrita está habilitada.",
            pdf.nome,
            pdf.tamanho_bytes,
            pdf.sha256,
            processo.as_str(),
            tipo
        );
    }
}

#[derive(Debug, clap::Args)]
pub(crate) struct JuntarArgs {
    #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
    pub(crate) numero: crate::processo::NumeroProcesso,
    #[arg(long, required = true, value_name = "ARQUIVO")]
    pub(crate) arquivo: Vec<std::path::PathBuf>,
    #[arg(long, required = true, value_parser = tipo_externo)]
    pub(crate) tipo: String,
    #[arg(long, value_enum, default_value = "nato-digital")]
    pub(crate) formato: FormatoExterno,
    /// Tipo de conferência para `--formato digitalizado` (ID ou nome exato servido pelo SEI).
    #[arg(long, value_name = "CONFERENCIA", value_parser = tipo_externo)]
    pub(crate) tipo_conferencia: Option<String>,
    /// Data do documento (DD/MM/AAAA); sem ela usa a data do recibo de upload.
    #[arg(long, value_name = "DATA", value_parser = crate::processo_prazo::data_do_prazo)]
    pub(crate) data: Option<crate::unidade_retornos::DataCivil>,
    #[arg(long, value_name = "NUMERO", value_parser = tipo_externo)]
    pub(crate) numero_documento: Option<String>,
    #[arg(long, value_name = "TEXTO", value_parser = tipo_externo)]
    pub(crate) nome_na_arvore: Option<String>,
    #[arg(long, value_name = "TEXTO", value_parser = tipo_externo)]
    pub(crate) observacao: Option<String>,
    #[arg(long, value_enum, default_value = "publico")]
    pub(crate) acesso: crate::dominio::NivelDeCriacao,
    /// Hipótese legal exatamente como publicada pelo SEI (`ID#NOME`), apenas com `--acesso restrito`.
    #[arg(long, value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
    pub(crate) hipotese_legal: Option<String>,
    /// Envia os arquivos depois de conferir a oferta do cadastro.
    #[arg(long)]
    pub(crate) confirmar: bool,
}

pub(crate) fn tentar_incluir(cli: &Cli) -> Option<anyhow::Result<()>> {
    let (processo, arquivo, tipo, nivel, hipotese_legal, opcoes, confirmar, consultar_sei) =
        match &cli.command {
            Domain::Documento(Documento {
                acao:
                    Some(DocumentoAcao::IncluirExterno {
                        processo,
                        arquivo,
                        tipo,
                        formato,
                        tipo_conferencia,
                        data,
                        numero_documento,
                        nome_na_arvore,
                        observacao,
                        nivel,
                        hipotese_legal,
                        confirmar,
                        consultar_sei,
                    }),
                ..
            }) => (
                processo,
                arquivo,
                tipo,
                *nivel,
                hipotese_legal.as_deref(),
                OpcoesCadastro {
                    formato: *formato,
                    tipo_conferencia: tipo_conferencia.as_deref(),
                    data: *data,
                    numero: numero_documento.as_deref(),
                    nome_arvore: nome_na_arvore.as_deref(),
                    observacao: observacao.as_deref(),
                },
                *confirmar,
                *consultar_sei,
            ),
            Domain::Processo(Processo {
                acao: Some(ProcessoAcao::Juntar(juntar)),
                ..
            }) => (
                &juntar.numero,
                &juntar.arquivo,
                &juntar.tipo,
                juntar.acesso,
                juntar.hipotese_legal.as_deref(),
                OpcoesCadastro {
                    formato: juntar.formato,
                    tipo_conferencia: juntar.tipo_conferencia.as_deref(),
                    data: juntar.data,
                    numero: juntar.numero_documento.as_deref(),
                    nome_arvore: juntar.nome_na_arvore.as_deref(),
                    observacao: juntar.observacao.as_deref(),
                },
                juntar.confirmar,
                true,
            ),
            _ => return None,
        };
    if let Err(erro) = validar_opcoes_externas(opcoes) {
        return Some(Err(erro.into()));
    }
    if hipotese_legal.is_some() && nivel != crate::dominio::NivelDeCriacao::Restrito {
        return Some(Err(ErroIncluirExterno::HipoteseExigeNivelRestrito.into()));
    }
    if confirmar && nivel == crate::dominio::NivelDeCriacao::Restrito && hipotese_legal.is_none() {
        return Some(Err(ErroIncluirExterno::NivelRestritoSemHipotese.into()));
    }
    let acesso = crate::documento_externo_incluir::fluxo::NivelAcessoExterno {
        nivel,
        hipotese_legal,
    };
    let processo = processo.clone();
    let [arquivo] = arquivo.as_slice() else {
        return Some(incluir_lote(
            cli,
            &processo,
            tipo,
            arquivo,
            acesso,
            opcoes,
            consultar_sei,
            confirmar,
        ));
    };
    // Inspeção local antes de qualquer sessão: nenhuma requisição na recusa.
    let pdf = match inspecionar_arquivo(Path::new(arquivo), None) {
        Ok(pdf) => pdf,
        Err(falha) => return Some(Err(falha.into())),
    };
    if confirmar {
        return Some(confirmar_remoto::executar(
            cli,
            &processo,
            tipo,
            &pdf,
            Path::new(arquivo),
            acesso,
            opcoes,
        ));
    }
    if consultar_sei {
        return Some(com_sessao(cli, |sessao, indice| {
            let mut envio = EnvioHttps;
            let mut contagem = Contador::novo(&mut envio);
            let previa = executar_previa_com_opcoes(
                sessao,
                &processo,
                cli.unidade.as_deref(),
                tipo,
                &pdf,
                acesso,
                opcoes,
                indice,
                &mut contagem,
            )?;
            if cli.json {
                let mut valor = json!({
                    "escopo": "previa_web",
                    "processo": processo.as_str(),
                    "tipo_solicitado": tipo,
                    "id_tipo": previa.id_tipo,
                    "unidade": previa.unidade,
                    "formato": previa.formato,
                    "tipo_conferencia": previa.tipo_conferencia,
                    "nivel": previa.nivel,
                    "hipotese_legal": previa.hipotese_legal,
                    "arquivo": arquivo_json(&pdf),
                    "limite_pdf_bytes": previa.limite_pdf_bytes,
                    "campos_oferecidos": previa.campos_oferecidos,
                    "tipos_conferencia": previa.tipos_conferencia.iter().map(|(_, rotulo)| rotulo).collect::<Vec<_>>(),
                    "cadastro_sei_observado": true,
                    "previa_remota": true,
                    "confirmado": false,
                    "requisicoes": contagem.feitas(),
                    "escrita_remota": false
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!(
                    "Prévia Web: incluir {} {} ({} bytes, SHA-256 {}) como {} (nível {}) no processo {} (unidade {}). Limite do SEI: {} bytes. Nenhum arquivo foi enviado e nenhum documento foi cadastrado.",
                    pdf.extensao().to_ascii_uppercase(),
                    pdf.nome,
                    pdf.tamanho_bytes,
                    pdf.sha256,
                    tipo,
                    previa.nivel.como_texto(),
                    processo.as_str(),
                    previa.unidade,
                    previa.limite_pdf_bytes,
                );
                if let Some(conf) = &previa.tipo_conferencia {
                    println!("Formato digitalizado · conferência: {conf}");
                }
                if let Some(hipotese) = &previa.hipotese_legal {
                    println!("Hipótese legal (ID): {hipotese}");
                }
                println!(
                    "Campos oferecidos no cadastro: {}",
                    if previa.campos_oferecidos.is_empty() {
                        "(nenhum)".to_owned()
                    } else {
                        previa.campos_oferecidos.join(", ")
                    }
                );
                println!("Requisições: {}", contagem.feitas());
            }
            Ok(())
        }));
    }
    apresentar_inspecao_local(cli, &processo, tipo, &pdf);
    Some(Ok(()))
}

#[allow(clippy::too_many_arguments)]
fn incluir_lote(
    cli: &Cli,
    processo: &crate::processo::NumeroProcesso,
    tipo: &str,
    caminhos: &[PathBuf],
    acesso: crate::documento_externo_incluir::fluxo::NivelAcessoExterno<'_>,
    opcoes: OpcoesCadastro<'_>,
    consultar_sei: bool,
    confirmar: bool,
) -> anyhow::Result<()> {
    let pdfs = caminhos
        .iter()
        .map(|caminho| inspecionar_arquivo(caminho, None))
        .collect::<Result<Vec<_>, _>>()?;
    if confirmar {
        return confirmar_remoto::executar_lote(
            cli, processo, tipo, &pdfs, caminhos, acesso, opcoes,
        );
    }
    if consultar_sei {
        return com_sessao(cli, |sessao, indice| {
            let mut itens = Vec::new();
            for pdf in &pdfs {
                let mut envio = EnvioHttps;
                let mut contagem = Contador::novo(&mut envio);
                let previa = executar_previa_com_opcoes(
                    sessao,
                    processo,
                    cli.unidade.as_deref(),
                    tipo,
                    pdf,
                    acesso,
                    opcoes,
                    indice,
                    &mut contagem,
                )?;
                itens.push(json!({
                    "arquivo": arquivo_json(pdf),
                    "id_tipo": previa.id_tipo,
                    "unidade": previa.unidade,
                    "formato": previa.formato,
                    "tipo_conferencia": previa.tipo_conferencia,
                    "nivel": previa.nivel,
                    "hipotese_legal": previa.hipotese_legal,
                    "limite_pdf_bytes": previa.limite_pdf_bytes,
                    "campos_oferecidos": previa.campos_oferecidos,
                    "requisicoes": contagem.feitas()
                }));
            }
            if cli.json {
                let mut valor = json!({
                    "escopo": "previa_web_lote",
                    "processo": processo.as_str(),
                    "tipo_solicitado": tipo,
                    "itens": itens,
                    "confirmado": false,
                    "escrita_remota": false
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!(
                    "Prévia Web de {} arquivos como {} no processo {}.",
                    pdfs.len(),
                    tipo,
                    processo.as_str()
                );
                for (pdf, item) in pdfs.iter().zip(&itens) {
                    println!(
                        "{} ({} bytes, SHA-256 {}); unidade: {}, limite: {} bytes.",
                        pdf.nome,
                        pdf.tamanho_bytes,
                        pdf.sha256,
                        item["unidade"],
                        item["limite_pdf_bytes"]
                    );
                }
                println!("Nenhum arquivo enviado; nenhum documento cadastrado.");
            }
            Ok(())
        });
    }
    if cli.json {
        println!(
            "{}",
            json!({
                "escopo": "inspecao_local_lote",
                "processo": processo.as_str(),
                "tipo_solicitado": tipo,
                "itens": pdfs.iter().map(arquivo_json).collect::<Vec<_>>(),
                "confirmado": false,
                "escrita_remota": false,
                "requisicoes": 0
            })
        );
    } else {
        for pdf in &pdfs {
            apresentar_inspecao_local(cli, processo, tipo, pdf);
        }
    }
    Ok(())
}

fn arquivo_json(pdf: &crate::documento_externo_incluir::PdfLocal) -> serde_json::Value {
    json!({
        "nome": pdf.nome,
        "extensao": pdf.extensao(),
        "tamanho_bytes": pdf.tamanho_bytes,
        "sha256": pdf.sha256
    })
}
