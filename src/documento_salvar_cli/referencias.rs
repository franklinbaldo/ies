//! Prévia e inserção de referências SEI no corpo editável.
use super::referencias_html;
use crate::arvore_processo::{ConteudoNaArvore, ler_conteudo_na_arvore};
use crate::copia_documento::PreviaCopia;
use crate::documento::NumeroDocumento;
use crate::documento_referencias::Tipo;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_obter::{
    EnvioDoProcesso, ErroDocumentoObter, ErroProcessoObter, LeituraDasPastas, PedidoDeAndamentos,
    PedidoDoAnexo, PedidoDoDocumento, PedidoDoProcesso, SessaoDoProcesso,
    abrir_documento_na_arvore, consulta_parcial::obter_processo_informativo,
};
use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;
use std::fmt::Write as _;

#[derive(Clone, Copy)]
pub(super) struct Opcoes {
    pub(super) vincular: bool,
    pub(super) confirmar: bool,
}

pub(super) struct Plano {
    pub(super) html: String,
    pub(super) referencias: Option<Vec<Referencia>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EstadoDaReferencia {
    SemTrechoEditavel,
    Vinculada,
    ProntaParaVincular,
    JaVinculada,
    Propria,
    Ambigua,
    Inacessivel,
    NaoConfirmada,
}

impl EstadoDaReferencia {
    pub(super) const fn codigo(self) -> &'static str {
        match self {
            Self::SemTrechoEditavel => "sem_trecho_editavel",
            Self::Vinculada => "vinculada",
            Self::ProntaParaVincular => "pronta_para_vincular",
            Self::JaVinculada => "ja_vinculada",
            Self::Propria => "propria",
            Self::Ambigua => "ambigua",
            Self::Inacessivel => "inacessivel",
            Self::NaoConfirmada => "nao_confirmada",
        }
    }
}

impl Serialize for EstadoDaReferencia {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.codigo())
    }
}

#[derive(Serialize)]
pub(super) struct Referencia {
    tipo: Tipo,
    texto: String,
    ocorrencias: usize,
    vinculadas: usize,
    estado: EstadoDaReferencia,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<&'static str>,
}

impl Referencia {
    pub(super) fn mostrar(&self) {
        print!("  {}: {}", self.texto, self.estado.codigo());
        if let Some(motivo) = self.motivo {
            print!(" ({motivo})");
        }
        println!();
    }
}

pub(super) fn mostrar_previa(
    json_mode: bool,
    previa: &PreviaCopia,
    mut referencias: Option<Vec<Referencia>>,
    indice: &IndiceLocal,
    requisicoes: usize,
) {
    for referencia in referencias.iter_mut().flatten() {
        if referencia.estado == EstadoDaReferencia::Vinculada {
            referencia.estado = EstadoDaReferencia::ProntaParaVincular;
        }
    }
    if json_mode {
        let mut previa = previa.clone();
        previa.base_verificada = true;
        let mut valor = json!({
            "previa": previa,
            "confirmado": false,
            "referencias": referencias,
            "requisicoes": requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else {
        println!(
            "IES: prévia de {} v{} sobre a v{} conferida. Nenhuma edição enviada.",
            previa.documento, previa.versao_editada, previa.versao_base
        );
        for referencia in referencias.iter().flatten() {
            referencia.mostrar();
        }
        println!("Requisições: {requisicoes}");
    }
}

type Desfecho = Result<String, (EstadoDaReferencia, &'static str)>;

pub(super) struct Destino<'a> {
    pub(super) numero: &'a str,
    pub(super) nup: &'a str,
    pub(super) id_documento: &'a str,
}

pub(super) fn preparar<V: EnvioDoProcesso>(
    html: String,
    destino: &Destino<'_>,
    (sessao, instalacao, unidade, indice): (
        &SessaoDoProcesso<'_>,
        &Instalacao,
        Option<&str>,
        &IndiceLocal,
    ),
    envio: &mut V,
    vincular: bool,
) -> anyhow::Result<Plano> {
    if !vincular {
        return Ok(Plano {
            html,
            referencias: None,
        });
    }
    vincular_com(&html, destino, |tipo, texto| match tipo {
        Tipo::Documento => {
            let numero = NumeroDocumento::novo(texto)?;
            let pedido = PedidoDoDocumento {
                numero: &numero,
                processo: None,
                unidade,
                anexo: PedidoDoAnexo::default(),
            };
            let alvo = abrir_documento_na_arvore(sessao, &pedido, indice, envio);
            match alvo {
                Err(erro) if erro.sessao_encerrada() => Err(erro.into()),
                Err(ErroDocumentoObter::Processo(ErroProcessoObter::EntradaPorIdRecusada)) => {
                    Err(ErroProcessoObter::EntradaPorIdRecusada.into())
                }
                Err(ErroDocumentoObter::NumeroSeiRepetidoNaArvore) => Ok(Err((
                    EstadoDaReferencia::Ambigua,
                    "o número SEI identifica mais de um nó",
                ))),
                Err(_) => Ok(Err((
                    EstadoDaReferencia::NaoConfirmada,
                    "a árvore não confirmou o número SEI",
                ))),
                Ok(alvo) if alvo.id_documento == destino.id_documento => Ok(Err((
                    EstadoDaReferencia::Propria,
                    "a referência aponta para o próprio documento",
                ))),
                Ok(alvo) => {
                    match ler_conteudo_na_arvore(instalacao, &alvo.html, &alvo.id_documento) {
                        Ok(
                            ConteudoNaArvore::Visualizar(_) | ConteudoNaArvore::DownloadDeAnexo(_),
                        ) => Ok(Ok(alvo.id_documento)),
                        _ => Ok(Err((
                            EstadoDaReferencia::Inacessivel,
                            "a árvore não oferece acesso ao documento",
                        ))),
                    }
                }
            }
        }
        Tipo::Processo => {
            let nup = NumeroProcesso::novo(texto)?;
            let pedido = PedidoDoProcesso {
                nup: &nup,
                unidade,
                andamentos: PedidoDeAndamentos::Omitidos,
                propriedades: false,
                marcadores: false,
                unidade_exigida: unidade.is_some(),
                leitura_das_pastas: LeituraDasPastas::Informativa,
            };
            match obter_processo_informativo(sessao, &pedido, indice, envio, None) {
                Err(erro)
                    if erro.sessao_encerrada()
                        || matches!(erro, ErroProcessoObter::EntradaPorIdRecusada) =>
                {
                    Err(erro.into())
                }
                Err(_) => Ok(Err((
                    EstadoDaReferencia::NaoConfirmada,
                    "a árvore não confirmou o NUP",
                ))),
                Ok(alvo) => Ok(Ok(alvo.arvore.processo.id)),
            }
        }
    })
}

fn vincular_com(
    html: &str,
    destino: &Destino<'_>,
    mut resolver: impl FnMut(Tipo, &str) -> anyhow::Result<Desfecho>,
) -> anyhow::Result<Plano> {
    let ocorrencias = referencias_html::localizar(html, destino.numero, destino.nup)?;
    let mut referencias = Vec::new();
    let mut indices = HashMap::new();
    let mut editado = String::with_capacity(html.len());
    let mut cursor = 0;
    for ocorrencia in ocorrencias {
        let chave = (ocorrencia.tipo, ocorrencia.texto.clone());
        let indice = *indices.entry(chave).or_insert_with(|| {
            let i = referencias.len();
            referencias.push(Referencia {
                tipo: ocorrencia.tipo,
                texto: ocorrencia.texto.clone(),
                ocorrencias: 0,
                vinculadas: 0,
                estado: EstadoDaReferencia::SemTrechoEditavel,
                id: None,
                motivo: Some("o texto atravessa marcação ou contém entidades"),
            });
            i
        });
        let refe = referencias
            .get_mut(indice)
            .ok_or_else(|| anyhow::anyhow!("IndiceDaReferenciaInvalido"))?;
        refe.ocorrencias += 1;
        let Some(faixa) = ocorrencia.faixa else {
            continue;
        };
        if refe.estado == EstadoDaReferencia::SemTrechoEditavel {
            match resolver(refe.tipo, &refe.texto)? {
                Ok(id) if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => {
                    refe.estado = EstadoDaReferencia::Vinculada;
                    refe.id = Some(id);
                    refe.motivo = None;
                }
                Ok(_) => {
                    refe.estado = EstadoDaReferencia::NaoConfirmada;
                    refe.motivo = Some("a identidade do alvo não é decimal");
                }
                Err((estado, motivo)) => {
                    refe.estado = estado;
                    refe.motivo = Some(motivo);
                }
            }
        }
        if let Some(id) = &refe.id {
            let prefixo = html
                .get(cursor..faixa.start)
                .ok_or_else(|| anyhow::anyhow!("FaixaDaReferenciaInvalida"))?;
            editado.push_str(prefixo);
            write!(
                editado,
                r#"<span contenteditable="false" style="text-indent:0;"><a class="ancora_sei" id="lnkSei{id}" style="text-indent:0;">{}</a></span>"#,
                refe.texto
            )?;
            cursor = faixa.end;
            refe.vinculadas += 1;
        }
    }
    for referencia in &mut referencias {
        if referencia.vinculadas > 0 && referencia.vinculadas < referencia.ocorrencias {
            referencia.motivo = Some("parte das ocorrências permaneceu como texto formatado");
        }
    }
    ja_vinculadas(html, &mut referencias)?;
    editado.push_str(
        html.get(cursor..)
            .ok_or_else(|| anyhow::anyhow!("FaixaDaReferenciaInvalida"))?,
    );
    Ok(Plano {
        html: editado,
        referencias: Some(referencias),
    })
}

fn ja_vinculadas(html: &str, referencias: &mut Vec<Referencia>) -> anyhow::Result<()> {
    let html = crate::tela_html::HtmlServido::novo(html.to_owned())?;
    let dom = crate::tela_html::fragmento(&html);
    let padroes = crate::documento_referencias::Padroes::novos()?;
    let mut indice: HashMap<(String, String), usize> = HashMap::new();
    for ancora in dom.elementos("a") {
        if ancora.presente("href")
            || !(ancora.tem_classe("ancora_sei") || ancora.tem_classe("ancoraSei"))
        {
            continue;
        }
        let Some(id) = ancora
            .atributo("id")
            .and_then(|id| id.strip_prefix("lnkSei"))
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let texto = ancora.texto();
        let texto = texto.trim();
        let tipo = if texto.len() == 7 && texto.bytes().all(|b| b.is_ascii_digit()) {
            Some(Tipo::Documento)
        } else {
            padroes
                .encontrar(texto, "", "")
                .into_iter()
                .find_map(|(tipo, achado)| (achado.as_str() == texto).then_some(tipo))
        };
        let Some(tipo) = tipo else {
            continue;
        };
        let chave = (texto.to_owned(), id.to_owned());
        if let Some(referencia) = indice.get(&chave).and_then(|&i| referencias.get_mut(i)) {
            referencia.ocorrencias += 1;
        } else {
            indice.insert(chave, referencias.len());
            referencias.push(Referencia {
                tipo,
                texto: texto.to_owned(),
                ocorrencias: 1,
                vinculadas: 0,
                estado: EstadoDaReferencia::JaVinculada,
                id: Some(id.to_owned()),
                motivo: None,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "testes_referencias.rs"]
mod testes;
