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
mod todas;
mod web;
pub(crate) use todas::listar_todas;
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
    PaginaNaoOferecida,
    Submissao(#[from] crate::formulario_web::ErroSubmissaoFormulario),
    CabecalhoNaoReconhecido,
    LegendaAusenteOuAmbigua,
    Legenda(#[from] ErroLegenda),
    ContagemDivergente,
    LinhaNaoReconhecida,
    ProcessoRepetido,
}

const PAGINA_OCULTA: &str = "hdnInfraPaginaAtual";
const SELETORES_PAGINA: [&str; 2] = ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"];

const PAGINAR: crate::formulario_web::OperacaoDeFormulario =
    crate::formulario_web::OperacaoDeFormulario {
        acao: ACAO,
        formulario: FORMULARIO,
        envio: crate::formulario_web::EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &[PAGINA_OCULTA],
        campos_ocultos_reescritos: &[PAGINA_OCULTA],
        campos_usuario: &[],
        resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: crate::formulario_web::ConferenciaDaUnidade::NaTelaDoFormulario,
        efeito: crate::formulario_web::EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: crate::formulario_web::EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    };

fn unico<'a>(mut elementos: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let elemento = elementos.next()?;
    elementos.next().is_none().then_some(elemento)
}

fn script_corresponde(no: Elemento<'_>, atributo: &str, esperado: &str) -> bool {
    no.atributo(atributo).is_some_and(|valor| {
        valor
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .eq(esperado.chars())
    })
}

fn destino_direto(form: Elemento<'_>, destino: usize) -> bool {
    let valor = destino.to_string();
    SELETORES_PAGINA.iter().any(|id| {
        form.com_id(id).any(|no| {
            no.nome() == "select"
                && script_corresponde(
                    no,
                    "onchange",
                    "infraAcaoPaginar('=',this.value,'Infra',null);",
                )
                && no
                    .elementos("option")
                    .filter(|opcao| {
                        opcao.atributo("value") == Some(valor.as_str())
                            && !opcao.presente("disabled")
                    })
                    .count()
                    == 1
        })
    })
}

fn seta_proxima(form: Elemento<'_>) -> bool {
    ["Superior", "Inferior"].into_iter().any(|sufixo| {
        form.com_id(&format!("lnkInfraProximaPagina{sufixo}"))
            .any(|no| {
                no.nome() == "a"
                    && script_corresponde(no, "onclick", "infraAcaoPaginar('+',0,'Infra',null);")
            })
    })
}

fn ler(html: &HtmlServido, unidade: &str) -> Result<Lista, ErroLista> {
    ler_pagina(html, unidade, 1)
}

fn ler_pagina(
    html: &HtmlServido,
    unidade: &str,
    pagina_esperada: usize,
) -> Result<Lista, ErroLista> {
    let Some(indice_esperado) = pagina_esperada.checked_sub(1) else {
        return Err(ErroLista::PaginacaoNaoSuportada);
    };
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
    let pagina_atual = unico(form.com_id(PAGINA_OCULTA))
        .filter(|e| e.nome() == "input")
        .and_then(|e| e.atributo("value"))
        .and_then(|v| v.parse::<usize>().ok());
    if pagina_atual != Some(indice_esperado) {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let areas: Vec<_> = [
        "divInfraAreaPaginacaoSuperior",
        "divInfraAreaPaginacaoInferior",
    ]
    .into_iter()
    .map(|id| unico(form.com_id(id)).filter(|e| e.nome() == "div"))
    .collect::<Option<Vec<_>>>()
    .ok_or(ErroLista::PaginacaoNaoSuportada)?;
    let areas_vazias = areas
        .iter()
        .all(|e| e.filhos().next().is_none() && e.texto().trim().is_empty());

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
        if pagina_esperada != 1 || !areas_vazias {
            return Err(ErroLista::PaginacaoNaoSuportada);
        }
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
    ler_tabela(conteudo, total_visivel, pagina_esperada, areas_vazias)
}

fn ler_tabela(
    tabela: Elemento<'_>,
    total_visivel: usize,
    pagina_esperada: usize,
    areas_vazias: bool,
) -> Result<Lista, ErroLista> {
    let legenda = unico(tabela.elementos("caption")).ok_or(ErroLista::LegendaAusenteOuAmbigua)?;
    let legenda = ler_legenda(&legenda.texto())?;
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
    if total == 0 || total != total_visivel {
        return Err(ErroLista::ContagemDivergente);
    }
    if areas_vazias && (legenda.faixa.is_some() || legenda.total != total || pagina_esperada > 1) {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let faixa_observada = match legenda.faixa {
        Some(faixa) => {
            if faixa.inicio == 0 || faixa.fim < faixa.inicio || faixa.fim > legenda.total {
                return Err(ErroLista::PaginacaoNaoSuportada);
            }
            if (faixa.fim - faixa.inicio + 1) != total {
                return Err(ErroLista::ContagemDivergente);
            }
            if (pagina_esperada == 1) != (faixa.inicio == 1) {
                return Err(ErroLista::PaginacaoNaoSuportada);
            }
            faixa
        }
        None => {
            if pagina_esperada != 1 {
                return Err(ErroLista::PaginacaoNaoSuportada);
            }
            if total != legenda.total {
                return Err(ErroLista::ContagemDivergente);
            }
            Faixa {
                inicio: 1,
                fim: total,
            }
        }
    };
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
        faixa_observada: Some(faixa_observada),
        sobrestados,
    })
}

fn paginar(
    instalacao: &crate::instalacao::Instalacao,
    tela: &crate::formulario_web::TelaServida<'_>,
    unidade: &str,
    pagina_destino: usize,
) -> Result<crate::formulario_web::SubmissaoDerivada, ErroLista> {
    let Some(destino) = pagina_destino.checked_sub(1).filter(|&i| i >= 1) else {
        return Err(ErroLista::PaginaNaoOferecida);
    };
    let dom = arvore(tela.html);
    let form = unico(dom.com_id(FORMULARIO))
        .filter(|e| e.nome() == "form")
        .ok_or(ErroLista::TelaNaoReconhecida)?;
    if !(destino_direto(form, destino) || (pagina_destino == 2 && seta_proxima(form))) {
        return Err(ErroLista::PaginaNaoOferecida);
    }
    let indice = destino.to_string();
    Ok(crate::formulario_web::derivar_submissao(
        &PAGINAR,
        instalacao,
        tela,
        Some(unidade),
        &[(PAGINA_OCULTA, &indice)],
    )?)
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
