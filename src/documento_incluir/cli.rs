//! Argumentos e apresentação da inclusão múltipla (`ies documento incluir`).
use crate::processo::NumeroProcesso;

#[derive(Debug, clap::Args)]
#[command(group(
    clap::ArgGroup::new("texto_inicial")
        .required(true)
        .args(["modelo", "texto_padrao"])
))]
pub(crate) struct ArgsIncluirDocumento {
    /// NUP de cada processo visível na caixa.
    #[arg(long = "processo", required = true, value_parser = NumeroProcesso::novo)]
    pub(super) processos: Vec<NumeroProcesso>,
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(super) tipo: String,
    #[arg(long, value_parser = crate::documento::NumeroDocumento::novo)]
    pub(super) modelo: Option<crate::documento::NumeroDocumento>,
    /// Resolve o nome exato de um texto padrão publicado pelo SEI.
    #[arg(
        long,
        value_name = "NOME",
        value_parser = clap::builder::NonEmptyStringValueParser::new()
    )]
    pub(super) texto_padrao: Option<String>,
    #[arg(long, value_enum, default_value_t)]
    pub(super) nivel: crate::dominio::NivelDeCriacao,
    /// ID#NOME exatos da hipótese legal observada, apenas com `--nivel restrito`.
    #[arg(long, value_name = "ID#NOME", value_parser = crate::processo_criar_cli::hipotese_legal)]
    pub(super) hipotese_legal: Option<String>,
    /// Número do bloco de assinatura oferecido em `selBloco` para incluir os documentos gerados.
    #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub(super) bloco: Option<String>,
    #[arg(long)]
    pub(super) confirmar: bool,
}

#[derive(Debug, serde::Serialize)]
pub(super) struct Incluido {
    pub(super) processo: String,
    pub(super) id_procedimento: String,
    pub(super) documento: String,
    pub(super) id_documento: String,
}

#[derive(Debug, serde::Serialize)]
pub(super) struct EvidenciaDoLote {
    pub(super) documentos_observados: Vec<Incluido>,
    pub(super) processos_sem_prova: Vec<String>,
    pub(super) resposta_post_reconhecida: bool,
    pub(super) identidades_distintas: bool,
    pub(super) requisicoes: u8,
}

impl EvidenciaDoLote {
    pub(super) fn erro(&self, causa: anyhow::Error, json: bool) -> anyhow::Error {
        if json {
            let resultado = serde_json::json!(self);
            return causa.context(format!("InclusaoMultiplaIncerta: {resultado}"));
        }
        let mut linhas =
            vec!["InclusaoMultiplaIncerta: confira as árvores antes de repetir.".into()];
        for item in &self.documentos_observados {
            linhas.push(format!(
                "Documento observado em {}: {}",
                item.processo, item.documento
            ));
        }
        if !self.processos_sem_prova.is_empty() {
            linhas.push(format!(
                "Sem prova: {}",
                self.processos_sem_prova.join(", ")
            ));
        }
        causa.context(linhas.join("\n"))
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "apresentação explícita do recibo do lote"
)]
pub(super) fn recibo_humano_com_opcoes(
    unidade: &str,
    tipo: &str,
    modelo: Option<&str>,
    texto_padrao: Option<&str>,
    nivel: crate::dominio::NivelDeCriacao,
    hipotese: Option<&str>,
    bloco: Option<&str>,
    processos: &[NumeroProcesso],
    incluidos: &[Incluido],
    confirmar: bool,
) -> String {
    let estado = if confirmar { "confirmado" } else { "previa" };
    let origem_texto = if let Some(m) = modelo {
        format!("modelo SEI: {m:?}")
    } else if let Some(tp) = texto_padrao {
        format!("texto padrão: {tp:?}")
    } else {
        "sem texto base".to_owned()
    };
    let mut acesso = format!("acesso: {}", nivel.como_texto());
    if let Some(h) = hipotese {
        acesso.push_str(&format!(" ({h})"));
    }
    if let Some(b) = bloco {
        acesso.push_str(&format!("; bloco: {b}"));
    }
    let mut linhas = vec![
        format!(
            "Inclusão de {tipo:?} em {} processos ({estado})",
            processos.len()
        ),
        format!("Unidade: {unidade:?}; {origem_texto}; {acesso}"),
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
        linhas.push("Nenhum documento criado.".into());
    }
    linhas.join("\n")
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
        let previa = recibo_humano_com_opcoes(
            "TESTE",
            "Despacho",
            Some("007"),
            None,
            crate::dominio::NivelDeCriacao::Publico,
            None,
            None,
            &processos,
            &[],
            false,
        );
        assert!(previa.contains("Unidade: \"TESTE\"; modelo SEI: \"007\"; acesso: publico"));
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
        let recibo = recibo_humano_com_opcoes(
            "TESTE",
            "Despacho",
            Some("007"),
            None,
            crate::dominio::NivelDeCriacao::Publico,
            None,
            None,
            &processos,
            &incluidos,
            true,
        );
        assert!(recibo.contains("00001.000001/2026-01 001"));
        assert!(recibo.contains("00001.000002/2026-02 002"));
        assert!(recibo.contains("conferidos nas árvores"));
        assert!(!recibo.contains("Nenhum documento criado"));
    }

    #[test]
    fn recibo_humano_exibe_texto_padrao_e_nivel_restrito() {
        let processos = [
            NumeroProcesso::novo("00001.000001/2026-01").unwrap(),
            NumeroProcesso::novo("00001.000002/2026-02").unwrap(),
        ];
        let previa = recibo_humano_com_opcoes(
            "TESTE",
            "Despacho",
            None,
            Some("Modelo Teste"),
            crate::dominio::NivelDeCriacao::Restrito,
            Some("31"),
            Some("2195"),
            &processos,
            &[],
            false,
        );
        assert!(
            previa.contains("texto padrão: \"Modelo Teste\"; acesso: restrito (31); bloco: 2195")
        );
    }
}
