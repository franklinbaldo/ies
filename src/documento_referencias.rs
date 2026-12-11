//! Inventário de candidatos no texto extraído; não resolve nem reescreve HTML.
use crate::tela_html::{HtmlServido, No, fragmento};
use crate::{Cli, DocumentoAcao, Domain};
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Tipo {
    Documento,
    Processo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoCandidato {
    Candidato,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EscopoReferencias {
    TextoExtraidoOffline,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Candidato {
    tipo: Tipo,
    texto: String,
    ocorrencias: usize,
    estado: EstadoCandidato,
}

fn separador(segmentos: &mut Vec<String>, corrente: &mut String) {
    if !corrente.is_empty() {
        segmentos.push(std::mem::take(corrente));
    }
}

fn segmentos(html: &HtmlServido) -> Vec<String> {
    enum Visita<'a> {
        No(No<'a>),
        Limite,
    }
    let documento = fragmento(html);
    let mut segmentos = Vec::new();
    let mut corrente = String::new();
    let mut pilha: Vec<_> = documento.nos().map(Visita::No).collect();
    pilha.reverse();
    while let Some(visita) = pilha.pop() {
        match visita {
            Visita::Limite => separador(&mut segmentos, &mut corrente),
            Visita::No(No::Texto(texto)) => corrente.push_str(texto),
            Visita::No(No::Comentario) => {}
            Visita::No(No::Elemento(e)) => {
                if e.presente("hidden")
                    || matches!(
                        e.nome(),
                        "a" | "script"
                            | "style"
                            | "head"
                            | "title"
                            | "template"
                            | "textarea"
                            | "select"
                            | "option"
                            | "optgroup"
                            | "input"
                            | "button"
                            | "datalist"
                            | "output"
                            | "noscript"
                    )
                {
                    separador(&mut segmentos, &mut corrente);
                    continue;
                }
                if matches!(
                    e.nome(),
                    "p" | "div"
                        | "li"
                        | "td"
                        | "th"
                        | "tr"
                        | "table"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "h5"
                        | "h6"
                        | "blockquote"
                        | "pre"
                        | "br"
                        | "hr"
                        | "section"
                        | "article"
                        | "dl"
                        | "dt"
                        | "dd"
                        | "address"
                        | "figure"
                        | "figcaption"
                        | "header"
                        | "footer"
                        | "main"
                        | "nav"
                        | "aside"
                        | "hgroup"
                        | "ul"
                        | "ol"
                        | "menu"
                        | "details"
                        | "summary"
                ) {
                    separador(&mut segmentos, &mut corrente);
                    pilha.push(Visita::Limite);
                }
                let filhos: Vec<_> = e.nos().map(Visita::No).collect();
                pilha.extend(filhos.into_iter().rev());
            }
        }
    }
    separador(&mut segmentos, &mut corrente);
    segmentos
}

pub(crate) struct Padroes {
    numeros: Regex,
    anterior: Regex,
    posterior: Regex,
    contexto: Regex,
    prefixo_sei: Regex,
}

impl Padroes {
    pub(crate) fn novos() -> Result<Self, regex::Error> {
        Ok(Self {
            numeros: Regex::new(r"[0-9]{4,5}\.[0-9]{6}/[0-9]{4}-[0-9]{2}|00[0-9]{8}|[0-9]{7,8}")?,
            anterior: Regex::new(r"^[\p{L}\p{N}\p{M}_./#&-]$")?,
            posterior: Regex::new(r"^(?:[\p{L}\p{N}\p{M}_/-]|\.\p{Nd})")?,
            prefixo_sei: Regex::new(r"(?i)\bsei\b(?:\s*n\.?[º°o])?[\s:]*$")?,
            contexto: Regex::new(
                r"(?i)\b(?:ids?|PJe|guias?|OB|CPF|RG|CEP|CNPJ|OAB|NIT|PIS|PASEP|matr[íi]cula|mat|conta|ag[êe]ncia|banco|empenho|NE)\s*[.:]?\s*(?:n(?:[º°o]|\.?º)?\.?\s*)?(?:[0-9][0-9.\-/]*\s*(?:,|;|/|\be\b|\ba\b)\s*)*[0-9][0-9.\-/]*",
            )?,
        })
    }

    pub(crate) fn encontrar<'a>(
        &self,
        segmento: &'a str,
        proprio: &str,
        processo: &str,
    ) -> Vec<(Tipo, regex::Match<'a>)> {
        let mut ocorrencias = Vec::new();
        let mut contextos = self.contexto.find_iter(segmento).peekable();
        for numero in self.numeros.find_iter(segmento) {
            let texto = numero.as_str();
            while contextos.peek().is_some_and(|c| c.end() <= numero.start()) {
                contextos.next();
            }
            let (antes, _) = segmento.split_at(numero.start());
            let (_, depois) = segmento.split_at(numero.end());
            if texto == proprio
                || texto == processo
                || (texto.len() == 7 && !self.prefixo_sei.is_match(antes))
                || antes
                    .chars()
                    .next_back()
                    .is_some_and(|c| self.anterior.is_match(c.encode_utf8(&mut [0; 4])))
                || self.posterior.is_match(depois)
                || contextos
                    .peek()
                    .is_some_and(|c| c.start() <= numero.start() && numero.end() <= c.end())
            {
                continue;
            }
            let tipo = if texto.contains('/') {
                Tipo::Processo
            } else {
                Tipo::Documento
            };
            ocorrencias.push((tipo, numero));
        }
        ocorrencias
    }
}

fn inventariar(
    html: &HtmlServido,
    proprio: &str,
    processo: &str,
) -> Result<Vec<Candidato>, regex::Error> {
    let padroes = Padroes::novos()?;
    let mut indices: HashMap<(Tipo, String), usize> = HashMap::new();
    let mut candidatos: Vec<Candidato> = Vec::new();
    for segmento in segmentos(html) {
        for (tipo, numero) in padroes.encontrar(&segmento, proprio, processo) {
            let texto = numero.as_str();
            let chave = (tipo, texto.to_owned());
            if let Some(candidato) = indices.get(&chave).and_then(|&i| candidatos.get_mut(i)) {
                candidato.ocorrencias += 1;
            } else {
                indices.insert(chave, candidatos.len());
                candidatos.push(Candidato {
                    tipo,
                    texto: texto.to_owned(),
                    ocorrencias: 1,
                    estado: EstadoCandidato::Candidato,
                });
            }
        }
    }
    Ok(candidatos)
}

pub(crate) fn tentar_inventariar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(doc) = &cli.command else {
        return None;
    };
    let Some(DocumentoAcao::Referencias {
        arquivo,
        proprio,
        nup,
    }) = &doc.acao
    else {
        return None;
    };
    if cli.unidade.is_some()
        || !doc.numeros.is_empty()
        || doc.processo.is_some()
        || doc.versao.is_some()
        || doc.html_privado.is_some()
        || doc.saida.is_some()
        || doc.sem_cache
        || doc.ocultar_inacessiveis
        || doc.com_propriedades
    {
        crate::uso_invalido::recusar(
            crate::uso_invalido::UsoInvalido::OpcoesDeDocumentoSemEvidencia,
        );
    }
    Some((|| {
        let limite = u64::try_from(crate::MAX_HTML_BYTES)?;
        let html = HtmlServido::novo(crate::arquivo_privado::ler(arquivo, limite)?)?;
        let candidatos = inventariar(
            &html,
            proprio.as_deref().unwrap_or(""),
            nup.as_deref().unwrap_or(""),
        )?;
        if cli.json {
            println!(
                "{}",
                serde_json::json!({
                    "escopo": EscopoReferencias::TextoExtraidoOffline,
                    "candidatos": candidatos
                })
            );
        } else {
            println!("Candidatos no texto extraído (sem resolução SEI):");
            for c in candidatos {
                println!("{:?} {} ({} ocorrências)", c.tipo, c.texto, c.ocorrencias);
            }
        }
        Ok(())
    })())
}

#[cfg(test)]
mod testes;
