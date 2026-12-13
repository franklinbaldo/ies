//! Leitura da tela Processos Sobrestados da unidade.
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::dominio::IdProcedimento;
use crate::legenda::{ErroLegenda, Faixa, ler_legenda};
use crate::processo::NumeroProcesso;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use serde::Serialize;
use std::collections::HashSet;

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod tests;
mod web;
pub(crate) use web::{link_para_indice, listar};

const ACAO: AcaoDoSei = AcaoDoSei::ProcedimentoSobrestadoListar;
const TITULO: &str = "Processos Sobrestados";
const FORMULARIO: &str = "frmProcedimentoSobrestar";
const AREA: &str = "divInfraAreaTabela";
const VAZIO: &str = "Nenhum registro encontrado.";
const COLUNAS: [&str; 7] = [
    "",
    "Processo",
    "Usuário",
    "Data de Sobrestamento",
    "Motivo",
    "Vinculação",
    "Ações",
];

#[derive(Debug, PartialEq, Eq, Serialize)]
struct ProcessoListavel {
    id: IdProcedimento,
    numero: NumeroProcesso,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Sobrestado {
    #[serde(flatten)]
    processo: ProcessoListavel,
    usuario: String,
    data_sobrestamento: String,
    motivo: String,
    vinculacao: Option<ProcessoListavel>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Lista {
    total_declarado: usize,
    total_observado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<Faixa>,
    sobrestados: Vec<Sobrestado>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroLista {
    TelaNaoReconhecida,
    Unidade(#[source] crate::erro_web::ErroCaixa),
    UnidadeDivergente,
    TabelaOuVazioNaoConfirmados,
    PaginacaoNaoSuportada,
    CabecalhoNaoReconhecido,
    LegendaAusenteOuAmbigua,
    Legenda(#[from] ErroLegenda),
    ContagemDivergente,
    LinhaNaoReconhecida,
    ProcessoRepetido,
}

fn unico<'a>(mut elementos: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let elemento = elementos.next()?;
    elementos.next().is_none().then_some(elemento)
}

fn ler(html: &HtmlServido, unidade: &str) -> Result<Lista, ErroLista> {
    let dom = arvore(html);
    let titulo =
        unico(dom.com_id("divInfraBarraLocalizacao")).filter(|e| e.texto().trim() == TITULO);
    let form = unico(dom.com_id(FORMULARIO)).filter(|e| e.nome() == "form");
    let (Some(_), Some(form)) = (titulo, form) else {
        return Err(ErroLista::TelaNaoReconhecida);
    };
    if crate::controle_contexto::unidade_html(&dom)
        .map_err(ErroLista::Unidade)?
        .as_deref()
        != Some(unidade)
    {
        return Err(ErroLista::UnidadeDivergente);
    }
    let total_visivel = unico(form.com_id("hdnInfraNroItens"))
        .filter(|e| e.nome() == "input")
        .and_then(|e| e.atributo("value"))
        .and_then(|v| v.parse::<usize>().ok())
        .ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;
    let pagina_inicial = unico(form.com_id("hdnInfraPaginaAtual"))
        .is_some_and(|e| e.nome() == "input" && e.atributo("value") == Some("0"));
    let areas_sem_paginacao = [
        "divInfraAreaPaginacaoSuperior",
        "divInfraAreaPaginacaoInferior",
    ]
    .into_iter()
    .all(|id| {
        unico(form.com_id(id)).is_some_and(|e| {
            e.nome() == "div" && e.filhos().next().is_none() && e.texto().trim().is_empty()
        })
    });
    if !pagina_inicial || !areas_sem_paginacao {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let area = unico(form.com_id(AREA))
        .filter(|e| e.nome() == "div")
        .ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;
    let conteudo = unico(area.filhos()).ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;
    if conteudo.nome() == "label"
        && area.texto().trim() == VAZIO
        && conteudo.texto().trim() == VAZIO
        && conteudo.filhos().next().is_none()
        && (conteudo.total_de_atributos() == 0
            || conteudo.atributo("class") == Some("infraLabelTabelaNenhumRegistro"))
        && total_visivel == 0
    {
        return Ok(Lista {
            total_declarado: 0,
            total_observado: 0,
            faixa_observada: None,
            sobrestados: vec![],
        });
    }
    if conteudo.nome() != "table" || conteudo.atributo("summary") != Some("Tabela de Processos.") {
        return Err(ErroLista::TabelaOuVazioNaoConfirmados);
    }
    ler_tabela(conteudo, total_visivel)
}

fn ler_tabela(tabela: Elemento<'_>, total_visivel: usize) -> Result<Lista, ErroLista> {
    let legenda = unico(tabela.elementos("caption")).ok_or(ErroLista::LegendaAusenteOuAmbigua)?;
    let legenda = ler_legenda(&legenda.texto())?;
    if legenda.faixa.is_some() {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().ok_or(ErroLista::CabecalhoNaoReconhecido)?;
    if !cabecalho
        .filhos()
        .map(|e| (e.nome(), e.texto().trim().to_owned()))
        .eq(COLUNAS.into_iter().map(|coluna| ("th", coluna.to_owned())))
    {
        return Err(ErroLista::CabecalhoNaoReconhecido);
    }
    let sobrestados: Vec<_> = linhas.map(ler_linha).collect::<Result<_, _>>()?;
    let total = sobrestados.len();
    if total == 0 || total != legenda.total || total != total_visivel {
        return Err(ErroLista::ContagemDivergente);
    }
    let mut ids = HashSet::with_capacity(total);
    if !sobrestados
        .iter()
        .all(|s| ids.insert(s.processo.id.as_str()))
    {
        return Err(ErroLista::ProcessoRepetido);
    }
    Ok(Lista {
        total_declarado: legenda.total,
        total_observado: total,
        faixa_observada: Some(Faixa {
            inicio: 1,
            fim: total,
        }),
        sobrestados,
    })
}

fn consulta_do_processo(link: Elemento<'_>) -> Option<ConsultaDoControlador<'_>> {
    let query = link
        .atributo("onclick")?
        .strip_prefix("abrirProcesso('controlador.php?")?
        .strip_suffix("');")?;
    let consulta = ConsultaDoControlador::ler(query).ok()?;
    (consulta.acao().ok()? == AcaoDoSei::ProcedimentoTrabalhar.como_na_url()
        && consulta.acao_de_origem().ok()? == ACAO.como_na_url()
        && consulta.sem_chaves_repetidas())
    .then_some(consulta)
}

fn processo_do_link(link: Elemento<'_>) -> Result<ProcessoListavel, ErroLista> {
    let consulta = consulta_do_processo(link).ok_or(ErroLista::LinhaNaoReconhecida)?;
    let id = consulta
        .unico("id_procedimento")
        .ok()
        .and_then(|id| IdProcedimento::novo(id).ok())
        .ok_or(ErroLista::LinhaNaoReconhecida)?;
    let numero = NumeroProcesso::novo(&link.texto()).map_err(|_| ErroLista::LinhaNaoReconhecida)?;
    Ok(ProcessoListavel { id, numero })
}

fn vinculo(celula: Elemento<'_>) -> Result<Option<ProcessoListavel>, ErroLista> {
    let mut links = celula.elementos("a");
    match (links.next(), links.next(), celula.texto().trim().is_empty()) {
        (None, None, true) => Ok(None),
        (Some(link), None, true)
            if consulta_do_processo(link).is_some_and(|c| c.unico("id_procedimento") == Ok("")) =>
        {
            Ok(None)
        }
        (Some(link), None, false) if celula.texto().trim() == link.texto().trim() => {
            processo_do_link(link).map(Some)
        }
        _ => Err(ErroLista::LinhaNaoReconhecida),
    }
}

fn ler_linha(linha: Elemento<'_>) -> Result<Sobrestado, ErroLista> {
    let celulas: Vec<_> = linha.filhos().collect();
    let [selecao, processo, usuario, data, motivo, vinculacao, _] = celulas.as_slice() else {
        return Err(ErroLista::LinhaNaoReconhecida);
    };
    if !celulas.iter().all(|c| c.nome() == "td") {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let processo =
        processo_do_link(unico(processo.elementos("a")).ok_or(ErroLista::LinhaNaoReconhecida)?)?;
    let checkbox = unico(selecao.elementos("input")).ok_or(ErroLista::LinhaNaoReconhecida)?;
    if checkbox.atributo("type") != Some("checkbox")
        || checkbox.atributo("value") != Some(processo.id.as_str())
    {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let usuario = usuario.texto().trim().to_owned();
    let data_sobrestamento = data.texto().trim().to_owned();
    let motivo = motivo.texto().trim().to_owned();
    if usuario.is_empty() || data_sobrestamento.is_empty() {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    Ok(Sobrestado {
        processo,
        usuario,
        data_sobrestamento,
        motivo,
        vinculacao: vinculo(*vinculacao)?,
    })
}

pub(crate) enum VinculoObservado {
    Encontrado(Option<String>),
    AusenteEmListaCompleta,
    ListaParcial,
}

pub(crate) fn ler_vinculo_na_lista(
    html: &HtmlServido,
    unidade: &str,
    id_proc: &str,
) -> Option<VinculoObservado> {
    let lista = ler(html, unidade).ok()?;
    if let Some(item) = lista
        .sobrestados
        .into_iter()
        .find(|s| s.processo.id.as_str() == id_proc)
    {
        return Some(VinculoObservado::Encontrado(
            item.vinculacao.map(|v| v.id.as_str().to_owned()),
        ));
    }
    if lista.total_observado == lista.total_declarado {
        Some(VinculoObservado::AusenteEmListaCompleta)
    } else {
        Some(VinculoObservado::ListaParcial)
    }
}
