//! Filtros sintéticos para `frmBlocoLista` no anti-IES.
use crate::{Estado, escapar};
use iesei::blocos::{self, Pagina, Tipo};
use iesei::blocos_filtros::{FiltroLista, gravar_filtro, ler_filtro, listar_filtrado};
use iesei::grupos_bloco::{self, Escopo, Grupo};
use iesei::instalacao::Instalacao;
use rusqlite::Transaction;
use std::fmt::Write as _;

const ESTADOS: [(&str, &str); 5] = [
    ("chkSinEstadoGerado", "Gerado"),
    ("chkSinEstadoDisponibilizado", "Disponibilizado"),
    ("chkSinEstadoRecebido", "Recebido"),
    ("chkSinEstadoRetornado", "Retornado"),
    ("chkSinEstadoConcluido", "Concluído"),
];

pub(super) struct FiltroRender {
    pub(super) palavras: String,
    pub(super) grupo: String,
    pub(super) estados: Vec<String>,
    pub(super) grupos_disponiveis: Vec<Grupo>,
    pub(super) ativo: bool,
}

impl FiltroRender {
    fn padrao(grupos_disponiveis: Vec<Grupo>) -> Self {
        Self {
            palavras: String::new(),
            grupo: String::new(),
            estados: vec![
                "Gerado".into(),
                "Disponibilizado".into(),
                "Recebido".into(),
                "Retornado".into(),
            ],
            grupos_disponiveis,
            ativo: false,
        }
    }
}

fn eh_padrao(filtro: &FiltroLista) -> bool {
    filtro.palavras.is_empty()
        && filtro.grupo.is_empty()
        && filtro.estados == ["Gerado", "Disponibilizado", "Recebido", "Retornado"]
}

fn apenas_concluido_ligado(filtro: &FiltroLista) -> bool {
    filtro.palavras.is_empty()
        && filtro.grupo.is_empty()
        && filtro.estados
            == [
                "Gerado",
                "Disponibilizado",
                "Recebido",
                "Retornado",
                "Concluído",
            ]
}

pub(super) struct ConsultaFiltro<'a> {
    pub(super) instalacao: &'a Instalacao,
    pub(super) cenario: &'a str,
    pub(super) tipo: Tipo,
    pub(super) unidade: Option<&'a str>,
    pub(super) metodo: &'a str,
    pub(super) corpo: &'a str,
    pub(super) numero_pagina: usize,
}

pub(super) fn resolver_e_carregar(
    tx: &Transaction<'_>,
    consulta: ConsultaFiltro<'_>,
) -> Result<(FiltroRender, Vec<usize>, Option<Pagina>), Estado> {
    let ConsultaFiltro {
        instalacao,
        cenario,
        tipo,
        unidade,
        metodo,
        corpo,
        numero_pagina,
    } = consulta;
    let grupos_disponiveis = match unidade {
        Some(u) => grupos_bloco::listar(
            tx,
            Escopo {
                instalacao,
                cenario,
                unidade: u,
            },
        )
        .map_err(|_| Estado::DadosInsuficientes)?
        .unwrap_or_default(),
        None => Vec::new(),
    };

    let tem_filtro_no_post = metodo == "POST"
        && (crate::documentos::campo_formulario_unico(corpo, "txtPalavrasPesquisaBloco").is_some()
            || crate::documentos::campo_formulario_unico(corpo, "selGrupoBloco").is_some());

    let mut concluido_sozinho_em_um = false;
    let render = if tem_filtro_no_post {
        let palavras = crate::documentos::campo_formulario_unico(corpo, "txtPalavrasPesquisaBloco")
            .unwrap_or_default();
        let grupo =
            crate::documentos::campo_formulario_unico(corpo, "selGrupoBloco").unwrap_or_default();
        let mut estados = Vec::new();
        for (campo, rotulo) in ESTADOS {
            if crate::documentos::campo_formulario_unico(corpo, campo).as_deref() == Some("on") {
                estados.push(rotulo.to_owned());
            }
        }
        let filtro = FiltroLista {
            palavras: palavras.clone(),
            grupo: grupo.clone(),
            estados: estados.clone(),
        };
        let obs_base = blocos::paginas_observadas(tx, instalacao, cenario, tipo)
            .map_err(|_| Estado::DadosInsuficientes)?;
        if obs_base == [1] && apenas_concluido_ligado(&filtro) {
            // Preserva o fluxo sintético de concluir na página 1 sem persistir filtro.
            concluido_sozinho_em_um = true;
            FiltroRender {
                palavras,
                grupo,
                estados,
                grupos_disponiveis,
                ativo: false,
            }
        } else if eh_padrao(&filtro) {
            gravar_filtro(tx, instalacao, cenario, tipo, None)
                .map_err(|_| Estado::DadosInsuficientes)?;
            FiltroRender::padrao(grupos_disponiveis)
        } else {
            gravar_filtro(tx, instalacao, cenario, tipo, Some(&filtro))
                .map_err(|_| Estado::DadosInsuficientes)?;
            FiltroRender {
                palavras,
                grupo,
                estados,
                grupos_disponiveis,
                ativo: true,
            }
        }
    } else if metodo == "GET" {
        match ler_filtro(tx, instalacao, cenario, tipo).map_err(|_| Estado::DadosInsuficientes)? {
            Some(f) => FiltroRender {
                palavras: f.palavras,
                grupo: f.grupo,
                estados: f.estados,
                grupos_disponiveis,
                ativo: true,
            },
            None => FiltroRender::padrao(grupos_disponiveis),
        }
    } else {
        FiltroRender::padrao(grupos_disponiveis)
    };

    if render.ativo && !concluido_sozinho_em_um {
        let filtro = FiltroLista {
            palavras: render.palavras.clone(),
            grupo: render.grupo.clone(),
            estados: render.estados.clone(),
        };
        let (obs, pag) = listar_filtrado(tx, instalacao, cenario, tipo, numero_pagina, &filtro)
            .map_err(|_| Estado::DadosInsuficientes)?;
        Ok((render, obs, Some(pag)))
    } else {
        let obs = blocos::paginas_observadas(tx, instalacao, cenario, tipo)
            .map_err(|_| Estado::DadosInsuficientes)?;
        let pag = blocos::ler_pagina(tx, instalacao, cenario, tipo, numero_pagina)
            .map_err(|_| Estado::DadosInsuficientes)?;
        Ok((render, obs, pag))
    }
}

pub(super) fn escrever_controles(
    saida: &mut String,
    render: &FiltroRender,
    inclui_concluidos: bool,
) {
    saida.push_str("<select name='selGrupoBloco'>");
    let sel_todos = if render.grupo.is_empty() {
        " selected"
    } else {
        ""
    };
    let sel_nenhum = if render.grupo == "null" {
        " selected"
    } else {
        ""
    };
    write!(
        saida,
        "<option{sel_todos} value=''>Todos</option><option{sel_nenhum} value='null'>Nenhum</option>"
    )
    .expect("String");
    for g in &render.grupos_disponiveis {
        let sel = if render.grupo == g.id {
            " selected"
        } else {
            ""
        };
        write!(
            saida,
            "<option{sel} value='{}'>{}</option>",
            escapar(&g.id),
            escapar(&g.nome)
        )
        .expect("String");
    }
    write!(
        saida,
        "</select>\
    <select name='selUnidadeGeradora'><option selected value=''>Todas</option></select>\
    <input type='text' name='txtPalavrasPesquisaBloco' value='{}'>\
    <input type='hidden' name='hdnMeusBlocos' value='T'>\
    <input type='checkbox' name='chkSinPrioridade'>\
    <input type='checkbox' name='chkSinRevisao'>\
    <input type='checkbox' name='chkSinComentario'>",
        escapar(&render.palavras)
    )
    .expect("String");
    for (campo, rotulo) in ESTADOS {
        let marcado = if render.estados.iter().any(|e| e == rotulo)
            || (campo == "chkSinEstadoConcluido" && inclui_concluidos)
        {
            " checked"
        } else {
            ""
        };
        write!(saida, "<input type='checkbox' name='{campo}'{marcado}>").expect("String");
    }
}
