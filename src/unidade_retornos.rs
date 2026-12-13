//! Leitor estrutural da lista mensal de retornos (somente leitura).
//! Fonte dos cenarios: Todos `tests/test_unidade_listar_retornos_010.py` @323eb01.
//! Nao interpreta JavaScript, nao escolhe linhas fora de tabela reconhecida.
use serde::{Serialize, Serializer};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Retorno {
    pub(crate) situacao: &'static str,
    pub(crate) numero: String,
    pub(crate) unidade: String,
    pub(crate) data_programada: String,
    #[serde(rename = "data_retorno")]
    pub(crate) retornado_em: DataDeRetorno,
    pub(crate) prazo_restante: PrazoRestante,
}

/// Célula "Data de Retorno Efetiva": vazia enquanto a unidade não devolveu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DataDeRetorno {
    Pendente,
    Em(String),
}

impl Serialize for DataDeRetorno {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pendente => s.serialize_str("pendente"),
            Self::Em(data) => s.serialize_str(data),
        }
    }
}

/// Célula "Prazo Restante": vazia quando a tabela não publica prazo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrazoRestante {
    SemPrazo,
    Em(String),
}

impl Serialize for PrazoRestante {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SemPrazo => s.serialize_str("sem_prazo"),
            Self::Em(prazo) => s.serialize_str(prazo),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroRetornos {
    TelaDeRetornosDesconhecida,
    Legenda(#[from] crate::legenda::ErroLegenda),
    ListaDeRetornosIncompleta,
    ListaDeRetornosComMaisDeUmaPagina,
    /// A tabela não tem a coluna "Data de Retorno Efetiva".
    ColunaDataDeRetornoAusente,
    /// A tabela não tem a coluna "Prazo Restante".
    ColunaPrazoRestanteAusente,
}

fn texto(tag: crate::tela_html::Elemento<'_>) -> String {
    tag.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn identificador(s: &str) -> String {
    s.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn situacao_da_tabela(summary: &str) -> Option<&'static str> {
    let nome = identificador(summary);
    if nome.contains("aguardando retorno") {
        Some("aguardando")
    } else if nome.contains("para devolver") {
        Some("devolver")
    } else {
        None
    }
}

pub(crate) use iesei::calendario::{DataCivil, MesAno};

pub(crate) fn data_valida(s: &str) -> bool {
    DataCivil::ler(s).is_some()
}

fn ler_tabela(
    tabela: crate::tela_html::Elemento<'_>,
    situacao: &'static str,
) -> Result<Vec<Retorno>, ErroRetornos> {
    let legendas: Vec<_> = tabela.elementos("caption").collect();
    let [legenda] = legendas.as_slice() else {
        return Err(ErroRetornos::TelaDeRetornosDesconhecida);
    };
    let declarado = crate::legenda::ler_legenda(&texto(*legenda))?.total;
    let titulos: Vec<String> = tabela
        .elementos("th")
        .map(|t| identificador(&texto(t)))
        .collect();
    let indice = |nome: &str| {
        titulos
            .iter()
            .position(|c| c == nome)
            .ok_or(ErroRetornos::TelaDeRetornosDesconhecida)
    };
    let (processo, unidade, data) = (
        indice("processo")?,
        indice("unidade")?,
        indice("data programada")?,
    );
    if titulos.iter().collect::<HashSet<_>>().len() != titulos.len() {
        return Err(ErroRetornos::TelaDeRetornosDesconhecida);
    }
    let retorno = titulos
        .iter()
        .position(|c| c == "data de retorno efetiva")
        .ok_or(ErroRetornos::ColunaDataDeRetornoAusente)?;
    let prazo = titulos
        .iter()
        .position(|c| c == "prazo restante")
        .ok_or(ErroRetornos::ColunaPrazoRestanteAusente)?;
    let mut lista = Vec::new();
    for no in tabela.elementos("tr") {
        let celulas: Vec<_> = no.elementos("td").collect();
        if celulas.is_empty() {
            continue;
        }
        if celulas.len() != titulos.len() {
            return Err(ErroRetornos::TelaDeRetornosDesconhecida);
        }
        let valor = |pos: usize| {
            celulas
                .get(pos)
                .copied()
                .map(texto)
                .ok_or(ErroRetornos::TelaDeRetornosDesconhecida)
        };
        let numero = valor(processo)?;
        let origem = valor(unidade)?;
        let programada = valor(data)?;
        if numero.is_empty() || origem.is_empty() || !data_valida(&programada) {
            return Err(ErroRetornos::TelaDeRetornosDesconhecida);
        }
        let devolucao = valor(retorno)?;
        let prazo_lido = valor(prazo)?;
        lista.push(Retorno {
            situacao,
            numero,
            unidade: origem,
            data_programada: programada,
            retornado_em: if devolucao.is_empty() {
                DataDeRetorno::Pendente
            } else {
                DataDeRetorno::Em(devolucao)
            },
            prazo_restante: if prazo_lido.is_empty() {
                PrazoRestante::SemPrazo
            } else {
                PrazoRestante::Em(prazo_lido)
            },
        });
    }
    if lista.len() != declarado {
        return Err(ErroRetornos::ListaDeRetornosIncompleta);
    }
    Ok(lista)
}

/// So retorna uma lista quando cada situacao tem tabela conferida ou
/// evidencia explicita da area sem registros.
pub(crate) fn extrair_retornos(
    html: &crate::tela_html::HtmlServido,
) -> Result<Vec<Retorno>, ErroRetornos> {
    for prefixo in ["Aguardando", "Devolver"] {
        if crate::paginacao_controle::paginador_com_prefixo(html, prefixo) {
            return Err(ErroRetornos::ListaDeRetornosComMaisDeUmaPagina);
        }
    }
    let dom = crate::tela_html::arvore(html);
    let mut situacoes = HashSet::new();
    let mut lista = Vec::new();
    for no in dom.elementos("table") {
        let Some(summary) = no.atributo("summary") else {
            continue;
        };
        let Some(situacao) = situacao_da_tabela(summary) else {
            continue;
        };
        if !situacoes.insert(situacao) || no.elementos("table").next().is_some() {
            return Err(ErroRetornos::TelaDeRetornosDesconhecida);
        }
        lista.extend(ler_tabela(no, situacao)?);
    }
    // A lista mensal completa observada nas instalacoes SEI renderiza uma unica
    // area mensal (divAguardandoAreaTabela) e omite a tabela sem registros,
    // inclusive quando ha somente "Para Devolver" (observado em GO 2026-11).
    // Tabela solta sem essa moldura nao comprova completude.
    let valor_oculto = |nome: &str| {
        dom.elementos("input")
            .find(|no| no.atributo("name") == Some(nome))
            .and_then(|no| no.atributo("value"))
            .map(str::trim)
    };
    let mut vazios = HashSet::new();
    let mut areas_aguardando = 0usize;
    let mut areas_observadas = HashSet::new();
    let mut situacao_unica_mensal: Option<&'static str> = None;
    for no in dom.elementos("div") {
        let situacao = match no.atributo("id") {
            Some("divAguardandoAreaTabela") => "aguardando",
            Some("divDevolverAreaTabela") => "devolver",
            _ => continue,
        };
        // Duas areas com o mesmo id nao permitem provar a completude,
        // mesmo quando uma delas afirma que o mes esta vazio.
        if !areas_observadas.insert(situacao) {
            return Err(ErroRetornos::TelaDeRetornosDesconhecida);
        }
        if situacao == "aguardando" {
            areas_aguardando += 1;
            let mut reconhecidas = Vec::new();
            for no in no.elementos("table") {
                if let Some(summary) = no.atributo("summary")
                    && let Some(tipo) = situacao_da_tabela(summary)
                {
                    reconhecidas.push(tipo);
                }
            }
            if let [unica] = reconhecidas.as_slice() {
                situacao_unica_mensal = Some(*unica);
            }
        }
        if identificador(&texto(no)) == "nenhum registro encontrado." && !vazios.insert(situacao) {
            return Err(ErroRetornos::TelaDeRetornosDesconhecida);
        }
    }
    if areas_observadas.contains("devolver")
        && !situacoes.contains("devolver")
        && !vazios.contains("devolver")
    {
        return Err(ErroRetornos::ListaDeRetornosIncompleta);
    }
    if !situacoes.is_empty() {
        let duas_situacoes = ["aguardando", "devolver"]
            .iter()
            .all(|situacao| situacoes.contains(situacao) || vazios.contains(situacao));
        let oculto_omitido_zerado = match situacao_unica_mensal {
            Some("aguardando") => {
                valor_oculto("hdnDevolverNroItens").is_none_or(|v| v.is_empty() || v == "0")
            }
            Some("devolver") => {
                valor_oculto("hdnAguardandoNroItens").is_none_or(|v| v.is_empty() || v == "0")
            }
            _ => false,
        };
        let area_mensal_observada = areas_aguardando == 1
            && !areas_observadas.contains("devolver")
            && situacoes.len() == 1
            && situacao_unica_mensal.is_some_and(|unica| situacoes.contains(unica))
            && oculto_omitido_zerado;
        if duas_situacoes || area_mensal_observada {
            Ok(lista)
        } else {
            Err(ErroRetornos::ListaDeRetornosIncompleta)
        }
    } else if vazios.contains("aguardando") {
        Ok(Vec::new())
    } else {
        Err(ErroRetornos::TelaDeRetornosDesconhecida)
    }
}

#[cfg(test)]
#[path = "unidade_retornos/acervo.rs"]
mod acervo;

#[cfg(test)]
#[path = "unidade_retornos/tests.rs"]
mod tests;
