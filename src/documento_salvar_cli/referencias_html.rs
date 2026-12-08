//! Localiza texto no HTML original para inserir âncoras sem reserializar a cópia.
use crate::documento_referencias::{Padroes, Tipo};
use lol_html::html_content::TextType;
use lol_html::{HtmlRewriter, Settings, doc_text, element, end_tag, text};
use std::cell::RefCell;
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;

const IGNORADOS: &str = "a,[hidden],script,style,head,title,template,textarea,select,option,optgroup,input,button,datalist,output,noscript,svg,math";
const LIMITES: &str = "p,div,li,td,th,tr,table,h1,h2,h3,h4,h5,h6,blockquote,pre,br,hr,section,article,dl,dt,dd,address,figure,figcaption,header,footer,main,nav,aside,hgroup,ul,ol,menu,details,summary";

#[derive(Debug)]
pub(super) struct Ocorrencia {
    pub(super) tipo: Tipo,
    pub(super) texto: String,
    pub(super) faixa: Option<Range<usize>>,
}

pub(super) fn localizar(
    html: &str,
    proprio: &str,
    processo: &str,
) -> anyhow::Result<Vec<Ocorrencia>> {
    let mut textos = Vec::new();
    let mut ignorados = HashSet::new();
    let limites = Rc::new(RefCell::new(Vec::new()));
    {
        let marcar = Rc::clone(&limites);
        let marcador = move |e: &mut lol_html::html_content::Element<'_, '_>| {
            marcar.borrow_mut().push(e.source_location().bytes().start);
            if e.can_have_content() {
                let marcar = Rc::clone(&marcar);
                e.on_end_tag(end_tag!(move |tag| {
                    marcar
                        .borrow_mut()
                        .push(tag.source_location().bytes().start);
                    Ok(())
                }))?;
            }
            Ok(())
        };
        let ajustes = Settings::new()
            .append_element_content_handler(element!(LIMITES, marcador))
            .append_element_content_handler(text!(IGNORADOS, |t| {
                ignorados.insert(t.source_location().bytes());
                Ok(())
            }))
            .append_document_content_handler(doc_text!(|t| {
                let faixa = t.source_location().bytes();
                if !faixa.is_empty() {
                    textos.push((faixa, t.text_type() == TextType::Data));
                }
                Ok(())
            }));
        let mut parser = HtmlRewriter::new(ajustes, |_: &[u8]| {});
        parser.write(html.as_bytes())?;
        parser.end()?;
    }
    let mut limites = limites.borrow_mut();
    limites.sort_unstable();
    let mut limites = limites.iter().copied().peekable();
    let padroes = Padroes::novos()?;
    let mut encontrados = Vec::new();
    let mut segmento = Segmento::default();
    let mut anterior = 0;
    for (faixa, visivel) in textos {
        let mut quebra = !visivel || ignorados.contains(&faixa);
        while limites
            .peek()
            .is_some_and(|&posicao| posicao <= faixa.start)
        {
            quebra |= limites.next().is_some_and(|posicao| posicao >= anterior);
        }
        if quebra {
            segmento.registrar(html, &padroes, proprio, processo, &mut encontrados);
        }
        anterior = faixa.end;
        if visivel && !ignorados.contains(&faixa) {
            let trecho = html
                .get(faixa.clone())
                .ok_or_else(|| anyhow::anyhow!("FaixaDaReferenciaInvalida"))?;
            segmento.adicionar(trecho, faixa);
        }
    }
    segmento.registrar(html, &padroes, proprio, processo, &mut encontrados);
    Ok(encontrados)
}

#[derive(Default)]
struct Segmento {
    texto: String,
    partes: Vec<(Range<usize>, Range<usize>)>,
}

impl Segmento {
    fn adicionar(&mut self, bruto: &str, original: Range<usize>) {
        let inicio = self.texto.len();
        self.texto
            .push_str(&html_escape::decode_html_entities(bruto));
        self.partes.push((inicio..self.texto.len(), original));
    }

    fn registrar(
        &mut self,
        html: &str,
        padroes: &Padroes,
        proprio: &str,
        processo: &str,
        encontrados: &mut Vec<Ocorrencia>,
    ) {
        for (tipo, numero) in padroes.encontrar(&self.texto, proprio, processo) {
            let candidato = numero.as_str();
            let faixa = self
                .partes
                .get(
                    self.partes
                        .partition_point(|(f, _)| f.end <= numero.start()),
                )
                .filter(|(f, _)| numero.start() >= f.start && numero.end() <= f.end)
                .and_then(|(decodificada, original)| {
                    let relativo = numero.start() - decodificada.start;
                    let bruto = html.get(original.clone())?;
                    let inicio = if bruto.len() == decodificada.len() {
                        bruto
                            .get(relativo..)
                            .is_some_and(|r| r.starts_with(candidato))
                            .then_some(relativo)?
                    } else {
                        bruto.match_indices(candidato).find_map(|(inicio, _)| {
                            (html_escape::decode_html_entities(bruto.get(..inicio)?).len()
                                == relativo)
                                .then_some(inicio)
                        })?
                    };
                    let inicio = original.start + inicio;
                    Some(inicio..inicio + candidato.len())
                });
            encontrados.push(Ocorrencia {
                tipo,
                texto: candidato.to_owned(),
                faixa,
            });
        }
        self.texto.clear();
        self.partes.clear();
    }
}
