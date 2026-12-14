//! Leitura da tela Atribuições de Processos (`procedimento_atribuicao_listar`).
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::dominio::IdProcedimento;
use crate::instalacao::Instalacao;
use crate::legenda::{ErroLegenda, Faixa, ler_legenda};
use crate::processo::NumeroProcesso;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::url_observada::UrlHttps;
use serde::Serialize;
use std::collections::HashSet;

#[cfg(test)]
mod tests;
mod web;
pub(crate) use web::executar;

const ACAO: AcaoDoSei = AcaoDoSei::ProcedimentoAtribuicaoListar;
const FORMULARIO: &str = "frmProcedimentoAtribuicaoLista";
const AREA: &str = "divInfraAreaTabela";
const VAZIO: &str = "Nenhum registro encontrado.";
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct UsuarioAtribuido {
    pub(super) id: String,
    pub(super) sigla: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) nome: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OfertaUsuario {
    pub(super) usuario: UsuarioAtribuido,
    pub(super) url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct ProcessoAtribuido {
    pub(super) id: IdProcedimento,
    pub(super) numero: NumeroProcesso,
    pub(super) tipo: String,
    pub(super) usuario_id: String,
    pub(super) usuario_sigla: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(super) usuario_nome: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct ListaUsuario {
    pub(super) usuario: UsuarioAtribuido,
    pub(super) total_declarado: usize,
    pub(super) total_observado: usize,
    pub(super) faixa_observada: Option<Faixa>,
    pub(super) processos: Vec<ProcessoAtribuido>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroLista {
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

fn unico<'a>(mut elementos: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let elemento = elementos.next()?;
    elementos.next().is_none().then_some(elemento)
}

fn normalizar_espacos(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn extrair_ofertas_controle(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
) -> Vec<OfertaUsuario> {
    let Some(servido) = UrlHttps::interpretar(url_controle) else {
        return Vec::new();
    };
    if !instalacao.autoriza_controlador(servido.host, servido.caminho) {
        return Vec::new();
    }
    let Ok(contexto) = ConsultaDoControlador::da_url(servido.consulta) else {
        return Vec::new();
    };
    let dom = arvore(controle);
    let mut vistos = HashSet::new();
    let mut ofertas = Vec::new();
    for a in dom.elementos("a") {
        let Some(href) = a.atributo("href") else {
            continue;
        };
        if !menciona_acao(href, ACAO) {
            continue;
        }
        let Some(query) = href.strip_prefix("controlador.php?") else {
            continue;
        };
        let Ok(consulta) = ConsultaDoControlador::ler(query) else {
            continue;
        };
        if !consulta.sem_chaves_repetidas()
            || consulta.acao().ok() != Some(ACAO.como_na_url())
            || consulta.valores("acao_ajax").next().is_some()
        {
            continue;
        }
        let Ok(hash) = consulta.unico("infra_hash") else {
            continue;
        };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let Ok(uid) = consulta.unico("id_usuario_atribuicao") else {
            continue;
        };
        if uid.is_empty() || !uid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let mut contexto_ok = true;
        for chave in ["infra_sistema", "infra_unidade_atual"] {
            if let Ok(esperado) = contexto.unico(chave)
                && consulta.unico(chave).ok() != Some(esperado)
            {
                contexto_ok = false;
                break;
            }
        }
        if !contexto_ok || !vistos.insert(uid.to_owned()) {
            continue;
        }
        let url = format!("https://{}/{}?{query}", servido.host, servido.caminho);
        if UrlHttps::interpretar(&url).is_none() {
            continue;
        }
        let sigla = normalizar_espacos(&a.texto());
        let nome = a
            .atributo("title")
            .map(|t| normalizar_espacos(t.trim().strip_prefix("Atribuído para ").unwrap_or(t)))
            .unwrap_or_default();
        ofertas.push(OfertaUsuario {
            usuario: UsuarioAtribuido {
                id: uid.to_owned(),
                sigla,
                nome,
            },
            url,
        });
    }
    ofertas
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

fn enriquecer_usuario(form: Elemento<'_>, base: &UsuarioAtribuido) -> UsuarioAtribuido {
    let Some(sel) = unico(form.com_id("selAtribuicao")).filter(|e| e.nome() == "select") else {
        return base.clone();
    };
    for opt in sel.elementos("option") {
        if opt.atributo("value") == Some(base.id.as_str()) {
            let rotulo = normalizar_espacos(&opt.texto());
            if let Some((sigla, nome)) = rotulo.split_once(" - ") {
                return UsuarioAtribuido {
                    id: base.id.clone(),
                    sigla: if base.sigla.is_empty() {
                        sigla.trim().to_owned()
                    } else {
                        base.sigla.clone()
                    },
                    nome: if base.nome.is_empty() {
                        nome.trim().to_owned()
                    } else {
                        base.nome.clone()
                    },
                };
            }
        }
    }
    base.clone()
}

pub(super) fn ler_pagina(
    html: &HtmlServido,
    unidade: &str,
    usuario_base: &UsuarioAtribuido,
    pagina_esperada: usize,
) -> Result<ListaUsuario, ErroLista> {
    let Some(indice_esperado) = pagina_esperada.checked_sub(1) else {
        return Err(ErroLista::PaginacaoNaoSuportada);
    };
    let dom = arvore(html);
    let titulo = unico(dom.com_id("divInfraBarraLocalizacao"))
        .filter(|e| normalizar_espacos(&e.texto()).starts_with("Atribuições de Processos"));
    let form = unico(dom.com_id(FORMULARIO)).filter(|e| e.nome() == "form");
    let (Some(_), Some(form)) = (titulo, form) else {
        return Err(ErroLista::TelaNaoReconhecida);
    };
    if let Some(action) = form.atributo("action")
        && let Some(query) = action.strip_prefix("controlador.php?")
        && let Ok(c) = ConsultaDoControlador::ler(query)
        && let Ok(uid) = c.unico("id_usuario_atribuicao")
        && uid != usuario_base.id
    {
        return Err(ErroLista::TelaNaoReconhecida);
    }
    if crate::controle_contexto::unidade_html(&dom)
        .map_err(ErroLista::Unidade)?
        .as_deref()
        != Some(unidade)
    {
        return Err(ErroLista::UnidadeDivergente);
    }
    let usuario = enriquecer_usuario(form, usuario_base);
    let total_visivel = unico(form.com_id("hdnInfraNroItens"))
        .filter(|e| e.nome() == "input")
        .and_then(|e| e.atributo("value"))
        .and_then(|v| v.parse::<usize>().ok())
        .ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;

    let paginador = unico(form.com_id(PAGINA_OCULTA)).filter(|e| e.nome() == "input");
    let paginada = paginador.is_some();
    if let Some(campo_pg) = paginador {
        let atual = campo_pg
            .atributo("value")
            .and_then(|v| v.parse::<usize>().ok());
        if atual != Some(indice_esperado) {
            return Err(ErroLista::PaginacaoNaoSuportada);
        }
    } else if pagina_esperada != 1 {
        return Err(ErroLista::PaginaNaoOferecida);
    }

    let area = unico(form.com_id(AREA))
        .filter(|e| e.nome() == "div")
        .ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;
    let conteudo = unico(area.filhos()).ok_or(ErroLista::TabelaOuVazioNaoConfirmados)?;
    if conteudo.nome() == "label"
        && area.texto().trim() == VAZIO
        && conteudo.texto().trim() == VAZIO
        && total_visivel == 0
    {
        if pagina_esperada != 1 {
            return Err(ErroLista::PaginaNaoOferecida);
        }
        return Ok(ListaUsuario {
            usuario,
            total_declarado: 0,
            total_observado: 0,
            faixa_observada: None,
            processos: vec![],
        });
    }
    if conteudo.nome() != "table" || conteudo.atributo("id") != Some("tblAtribuicoes") {
        return Err(ErroLista::TabelaOuVazioNaoConfirmados);
    }
    ler_tabela(conteudo, total_visivel, pagina_esperada, paginada, &usuario)
}

fn ler_tabela(
    tabela: Elemento<'_>,
    total_visivel: usize,
    pagina_esperada: usize,
    paginada: bool,
    usuario: &UsuarioAtribuido,
) -> Result<ListaUsuario, ErroLista> {
    let legenda = unico(tabela.elementos("caption")).ok_or(ErroLista::LegendaAusenteOuAmbigua)?;
    let legenda = ler_legenda(&legenda.texto())?;
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().ok_or(ErroLista::CabecalhoNaoReconhecido)?;
    let ths: Vec<_> = cabecalho.filhos().collect();
    let [c0, c1, c2, c3] = ths.as_slice() else {
        return Err(ErroLista::CabecalhoNaoReconhecido);
    };
    if c0.nome() != "th"
        || c1.nome() != "th"
        || !c1.texto().trim().is_empty()
        || c2.nome() != "th"
        || c2.texto().trim() != "Processo"
        || c3.nome() != "th"
        || c3.texto().trim() != "Tipo"
    {
        return Err(ErroLista::CabecalhoNaoReconhecido);
    }

    let processos: Vec<_> = linhas
        .map(|tr| ler_linha(tr, usuario))
        .collect::<Result<_, _>>()?;
    let total = processos.len();
    if total == 0 || total != total_visivel {
        return Err(ErroLista::ContagemDivergente);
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
            if pagina_esperada != 1 || total != legenda.total {
                return Err(ErroLista::ContagemDivergente);
            }
            let _ = paginada;
            Faixa {
                inicio: 1,
                fim: total,
            }
        }
    };
    let mut ids = HashSet::with_capacity(total);
    if !processos.iter().all(|p| ids.insert(p.id.as_str())) {
        return Err(ErroLista::ProcessoRepetido);
    }
    Ok(ListaUsuario {
        usuario: usuario.clone(),
        total_declarado: legenda.total,
        total_observado: total,
        faixa_observada: Some(faixa_observada),
        processos,
    })
}

fn ler_linha(
    linha: Elemento<'_>,
    usuario: &UsuarioAtribuido,
) -> Result<ProcessoAtribuido, ErroLista> {
    let celulas: Vec<_> = linha.filhos().collect();
    let [_, _, processo, tipo_celula] = celulas.as_slice() else {
        return Err(ErroLista::LinhaNaoReconhecida);
    };
    if processo.nome() != "td" || tipo_celula.nome() != "td" {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let link = unico(processo.elementos("a")).ok_or(ErroLista::LinhaNaoReconhecida)?;
    if normalizar_espacos(&processo.texto()) != normalizar_espacos(&link.texto()) {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let href = link
        .atributo("href")
        .ok_or(ErroLista::LinhaNaoReconhecida)?;
    let query = href
        .strip_prefix("controlador.php?")
        .ok_or(ErroLista::LinhaNaoReconhecida)?;
    let consulta = ConsultaDoControlador::ler(query).map_err(|_| ErroLista::LinhaNaoReconhecida)?;
    if consulta.acao().ok() != Some(AcaoDoSei::ProcedimentoTrabalhar.como_na_url())
        || !consulta.sem_chaves_repetidas()
    {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let id = consulta
        .unico("id_procedimento")
        .ok()
        .and_then(|v| IdProcedimento::novo(v).ok())
        .ok_or(ErroLista::LinhaNaoReconhecida)?;
    let numero = NumeroProcesso::novo(&link.texto()).map_err(|_| ErroLista::LinhaNaoReconhecida)?;
    let tipo = normalizar_espacos(&tipo_celula.texto());
    Ok(ProcessoAtribuido {
        id,
        numero,
        tipo,
        usuario_id: usuario.id.clone(),
        usuario_sigla: usuario.sigla.clone(),
        usuario_nome: usuario.nome.clone(),
    })
}

pub(super) fn paginar(
    instalacao: &Instalacao,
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
