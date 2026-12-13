//! Filtros em `frmBlocoLista` para `ies bloco listar` (--estado, --grupo, --palavras).
use super::abertura::{Abertura, ListaAberta, conferir_escopo_da_lista};
use super::{FalhaLeitura, paginacao};
use crate::bloco::{self, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::TelaDoControle;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const TODOS_ESTADOS: [&str; 5] = [
    "chkSinEstadoGerado",
    "chkSinEstadoDisponibilizado",
    "chkSinEstadoRecebido",
    "chkSinEstadoRetornado",
    "chkSinEstadoConcluido",
];

const EXTRAS_CHECKBOX: [&str; 3] = ["chkSinPrioridade", "chkSinRevisao", "chkSinComentario"];

const fn operacao_filtrar(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao(),
        formulario: "frmBlocoLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraPaginaAtual"],
        campos_ocultos_reescritos: &["hdnInfraPaginaAtual"],
        campos_usuario: &[
            "txtPalavrasPesquisaBloco",
            "selGrupoBloco",
            "selUnidadeGeradora",
            "chkSinPrioridade",
            "chkSinRevisao",
            "chkSinComentario",
            "chkSinEstadoGerado",
            "chkSinEstadoDisponibilizado",
            "chkSinEstadoRecebido",
            "chkSinEstadoRetornado",
            "chkSinEstadoConcluido",
        ],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    }
}

pub(super) struct FiltrosLista<'a> {
    pub(super) estados: &'a [EstadoDoBloco],
    pub(super) grupo: Option<&'a str>,
    pub(super) palavras: Option<&'a str>,
    pub(super) prioridade: bool,
    pub(super) revisao: bool,
    pub(super) comentario: bool,
}

impl FiltrosLista<'_> {
    pub(super) fn vazio(&self) -> bool {
        self.estados.is_empty()
            && self.grupo.is_none()
            && self.palavras.is_none()
            && !self.prioridade
            && !self.revisao
            && !self.comentario
    }
}

struct SnapshotFiltros {
    palavras: String,
    grupo: String,
    unidade_geradora: Option<String>,
    extras_marcados: Vec<(&'static str, String)>,
    extras_disponiveis: BTreeMap<&'static str, String>,
    estados_marcados: BTreeSet<&'static str>,
    estados_disponiveis: BTreeSet<&'static str>,
    pagina_inicial_idx: String,
    opcoes_grupo: Vec<(String, String)>,
}

fn valor_select(no: Elemento<'_>) -> String {
    no.elementos("option")
        .find(|o| o.presente("selected") && !o.presente("disabled"))
        .or_else(|| no.elementos("option").find(|o| !o.presente("disabled")))
        .and_then(|o| o.atributo("value"))
        .unwrap_or("")
        .to_owned()
}

fn ler_snapshot(html: &HtmlServido) -> Result<SnapshotFiltros, FalhaLeitura> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmBlocoLista")?;
    let pagina_inicial_idx = form
        .descendentes()
        .find(|n| n.atributo("name") == Some("hdnInfraPaginaAtual"))
        .and_then(|n| n.atributo("value"))
        .ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?
        .to_owned();
    let palavras = form
        .descendentes()
        .find(|n| n.atributo("name") == Some("txtPalavrasPesquisaBloco") && !n.presente("disabled"))
        .and_then(|n| n.atributo("value"))
        .unwrap_or("")
        .to_owned();
    let (grupo, opcoes_grupo) = match form
        .descendentes()
        .find(|n| n.atributo("name") == Some("selGrupoBloco") && !n.presente("disabled"))
    {
        Some(sel) => {
            let opcoes = sel
                .elementos("option")
                .filter(|o| !o.presente("disabled"))
                .filter_map(|o| {
                    let val = o.atributo("value")?.to_owned();
                    let texto = o.texto().split_whitespace().collect::<Vec<_>>().join(" ");
                    Some((val, texto))
                })
                .collect();
            (valor_select(sel), opcoes)
        }
        None => (String::new(), Vec::new()),
    };
    let unidade_geradora = form
        .descendentes()
        .find(|n| n.atributo("name") == Some("selUnidadeGeradora") && !n.presente("disabled"))
        .map(valor_select);

    let mut extras_marcados = Vec::new();
    let mut extras_disponiveis = BTreeMap::new();
    for nome in EXTRAS_CHECKBOX {
        if let Some(no) = form
            .descendentes()
            .find(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
        {
            let valor = no.atributo("value").unwrap_or("on").to_owned();
            extras_disponiveis.insert(nome, valor.clone());
            if no.presente("checked") {
                extras_marcados.push((nome, valor));
            }
        }
    }

    let mut estados_marcados = BTreeSet::new();
    let mut estados_disponiveis = BTreeSet::new();
    for nome in TODOS_ESTADOS {
        if let Some(no) = form
            .descendentes()
            .find(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
        {
            estados_disponiveis.insert(nome);
            if no.presente("checked") {
                estados_marcados.insert(nome);
            }
        }
    }

    Ok(SnapshotFiltros {
        palavras,
        grupo,
        unidade_geradora,
        extras_marcados,
        extras_disponiveis,
        estados_marcados,
        estados_disponiveis,
        pagina_inicial_idx,
        opcoes_grupo,
    })
}

pub(in crate::bloco_cli) fn resolver_grupo_cadastro(
    html: &HtmlServido,
    pedido: &str,
) -> Result<String, FalhaLeitura> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmBlocoCadastro")?;
    let sel = form
        .descendentes()
        .find(|n| n.atributo("name") == Some("selGrupoBloco") && !n.presente("disabled"))
        .ok_or(FalhaLeitura::GrupoDeBlocoNaoEncontrado)?;
    let opcoes: Vec<(String, String)> = sel
        .elementos("option")
        .filter(|o| !o.presente("disabled"))
        .filter_map(|o| {
            let val = o.atributo("value")?.to_owned();
            let texto = o.texto().split_whitespace().collect::<Vec<_>>().join(" ");
            Some((val, texto))
        })
        .collect();
    if pedido.trim().is_empty() {
        if let Some((val, _)) = opcoes.iter().find(|(v, _)| v == "null") {
            return Ok(val.clone());
        }
        if let Some((val, _)) = opcoes.iter().find(|(v, _)| v.is_empty()) {
            return Ok(val.clone());
        }
        return Err(FalhaLeitura::GrupoDeBlocoNaoEncontrado);
    }
    resolver_grupo(&opcoes, pedido)
}

fn resolver_grupo(opcoes: &[(String, String)], pedido: &str) -> Result<String, FalhaLeitura> {
    let pedido_limpo = pedido.split_whitespace().collect::<Vec<_>>().join(" ");
    let por_nome: Vec<&str> = opcoes
        .iter()
        .filter(|(_, nome)| nome.eq_ignore_ascii_case(&pedido_limpo))
        .map(|(val, _)| val.as_str())
        .collect();
    match por_nome.as_slice() {
        [unico] => return Ok((*unico).to_owned()),
        [] => {}
        _ => return Err(FalhaLeitura::GrupoDeBlocoAmbiguo),
    }
    let por_id: Vec<&str> = opcoes
        .iter()
        .filter(|(val, _)| val == &pedido_limpo)
        .map(|(val, _)| val.as_str())
        .collect();
    match por_id.as_slice() {
        [unico] => Ok((*unico).to_owned()),
        [] => Err(FalhaLeitura::GrupoDeBlocoNaoEncontrado),
        _ => Err(FalhaLeitura::GrupoDeBlocoAmbiguo),
    }
}

struct ParametrosPost<'a> {
    url_tela: &'a str,
    html_tela: &'a HtmlServido,
    mime_tela: &'a str,
    instalacao: &'a Instalacao,
    tipo: TipoBloco,
    unidade: &'a str,
    pagina_idx: &'a str,
    palavras: &'a str,
    grupo: &'a str,
    snap: &'a SnapshotFiltros,
    estados: &'a BTreeSet<&'static str>,
    extras: &'a [(&'static str, String)],
}

fn postar_filtro<V: EnvioDoControle>(
    params: &ParametrosPost<'_>,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<(String, HtmlServido, String), FalhaLeitura> {
    let codificacao =
        codificacao_da_tela(params.mime_tela).ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    let servida = TelaServida {
        url: params.url_tela,
        html: params.html_tela,
        codificacao,
    };
    let mut campos: Vec<(&str, &str)> = vec![
        ("hdnInfraPaginaAtual", params.pagina_idx),
        ("txtPalavrasPesquisaBloco", params.palavras),
        ("selGrupoBloco", params.grupo),
    ];
    if let Some(ug) = params.snap.unidade_geradora.as_deref() {
        campos.push(("selUnidadeGeradora", ug));
    }
    for (k, v) in params.extras {
        campos.push((k, v.as_str()));
    }
    for nome in TODOS_ESTADOS {
        if params.estados.contains(nome) {
            campos.push((nome, "on"));
        }
    }
    let operacao = operacao_filtrar(params.tipo);
    let submissao = derivar_submissao(
        &operacao,
        params.instalacao,
        &servida,
        Some(params.unidade),
        &campos,
    )?;
    let url_novo = submissao.url().to_owned();
    let mut mime_novo = String::new();
    *requisicoes += 1;
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), |sub, cookie| {
        let r = envio.post(sub, cookie)?;
        mime_novo.clone_from(&r.resposta.mime);
        Ok(r)
    })?;
    let crate::formulario_web::RespostaDoEnvio::Html(html_novo) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado);
    };
    let controle_novo = TelaDoControle {
        instalacao: params.instalacao.clone(),
        url: url_novo.clone(),
        html: html_novo.clone(),
        mime: mime_novo.clone(),
    };
    if conferir_escopo_da_lista(
        &controle_novo,
        &html_novo,
        "frmBlocoLista",
        params.tipo.acao(),
        params.unidade,
    )
    .is_none()
    {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    Ok((url_novo, html_novo, mime_novo))
}

pub(super) fn listar_com_filtros<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    filtros: &FiltrosLista<'_>,
    pagina: Option<u32>,
    todas: bool,
) -> Result<Value, FalhaLeitura> {
    let (unidade, aberta) = abertura.lista(tipo, unidade_esperada)?;
    let sessao = abertura.sessao;
    let requisicoes = &mut abertura.requisicoes;
    let envio = abertura.envio;
    let snap = ler_snapshot(&aberta.tela.html)?;

    for estado in filtros.estados {
        if !snap.estados_disponiveis.contains(estado.campo_filtro()) {
            return Err(FalhaLeitura::FiltroDeBlocoNaoOferecido);
        }
    }
    let grupo_alvo = match filtros.grupo {
        Some(g) => Some(resolver_grupo(&snap.opcoes_grupo, g)?),
        None => None,
    };
    let palavras_alvo = filtros.palavras.unwrap_or(&snap.palavras);
    let grupo_efetivo = grupo_alvo.as_deref().unwrap_or(&snap.grupo);
    let estados_alvo: BTreeSet<&'static str> = if filtros.estados.is_empty() {
        snap.estados_marcados.clone()
    } else {
        filtros.estados.iter().map(|e| e.campo_filtro()).collect()
    };
    let pedido_extras = [
        (filtros.prioridade, "chkSinPrioridade"),
        (filtros.revisao, "chkSinRevisao"),
        (filtros.comentario, "chkSinComentario"),
    ];
    let extras_alvo: Vec<(&'static str, String)> = if !pedido_extras.iter().any(|(a, _)| *a) {
        snap.extras_marcados.clone()
    } else {
        let mut selecionados = Vec::new();
        for (ativo, nome) in pedido_extras {
            if ativo {
                let val = snap
                    .extras_disponiveis
                    .get(nome)
                    .ok_or(FalhaLeitura::FiltroDeBlocoNaoOferecido)?;
                selecionados.push((nome, val.clone()));
            }
        }
        selecionados
    };

    if palavras_alvo == snap.palavras
        && grupo_efetivo == snap.grupo
        && estados_alvo == snap.estados_marcados
        && extras_alvo == snap.extras_marcados
    {
        let lista = if todas {
            paginacao::ler_todas_paginas(aberta, tipo, &unidade, sessao, envio, requisicoes)?
        } else if let Some(n) = pagina {
            paginacao::ler_pagina_solicitada(
                &aberta,
                tipo,
                n,
                &unidade,
                sessao,
                envio,
                requisicoes,
            )?
            .map_or(aberta.lista.lista, |l| l.lista)
        } else {
            aberta.lista.lista
        };
        return Ok(json!({
            "unidade": unidade,
            "origem": "web",
            "requisicoes": *requisicoes,
            "lista": lista,
        }));
    }

    let instalacao = aberta.tela.instalacao.clone();
    let (url_f, html_f, mime_f) = postar_filtro(
        &ParametrosPost {
            url_tela: &aberta.tela.url,
            html_tela: &aberta.tela.html,
            mime_tela: &aberta.tela.mime,
            instalacao: &instalacao,
            tipo,
            unidade: &unidade,
            pagina_idx: "0",
            palavras: palavras_alvo,
            grupo: grupo_efetivo,
            snap: &snap,
            estados: &estados_alvo,
            extras: &extras_alvo,
        },
        sessao,
        envio,
        requisicoes,
    )?;

    let parsed = bloco::ler_lista(&html_f, tipo)?;
    let aberta_filtrada = ListaAberta {
        tela: TelaDoControle {
            instalacao: instalacao.clone(),
            url: url_f.clone(),
            html: html_f.clone(),
            mime: mime_f.clone(),
        },
        lista: parsed,
        guardada: false,
    };

    let (resultado, ultimo) = if todas {
        match paginacao::ler_todas_sem_restaurar(
            aberta_filtrada,
            tipo,
            &unidade,
            sessao,
            envio,
            requisicoes,
        ) {
            Ok((lista, ult)) => (Ok(lista), ult),
            Err(erro) => (Err(erro), (url_f, html_f, mime_f)),
        }
    } else if let Some(n) = pagina {
        if n == 1 {
            (Ok(aberta_filtrada.lista.lista), (url_f, html_f, mime_f))
        } else {
            let res = paginacao::ler_pagina_solicitada(
                &aberta_filtrada,
                tipo,
                n,
                &unidade,
                sessao,
                envio,
                requisicoes,
            )
            .map(|opt| opt.map_or(aberta_filtrada.lista.lista, |l| l.lista));
            (res, (url_f, html_f, mime_f))
        }
    } else {
        (Ok(aberta_filtrada.lista.lista), (url_f, html_f, mime_f))
    };

    let _ = postar_filtro(
        &ParametrosPost {
            url_tela: &ultimo.0,
            html_tela: &ultimo.1,
            mime_tela: &ultimo.2,
            instalacao: &instalacao,
            tipo,
            unidade: &unidade,
            pagina_idx: &snap.pagina_inicial_idx,
            palavras: &snap.palavras,
            grupo: &snap.grupo,
            snap: &snap,
            estados: &snap.estados_marcados,
            extras: &snap.extras_marcados,
        },
        sessao,
        envio,
        requisicoes,
    );

    let lista = resultado?;
    Ok(json!({
        "unidade": unidade,
        "origem": "web",
        "requisicoes": *requisicoes,
        "lista": lista,
    }))
}
