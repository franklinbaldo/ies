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
use std::collections::BTreeSet;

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
}

impl FiltrosLista<'_> {
    pub(super) fn vazio(&self) -> bool {
        self.estados.is_empty() && self.grupo.is_none() && self.palavras.is_none()
    }
}

struct SnapshotFiltros {
    palavras: String,
    grupo: String,
    unidade_geradora: Option<String>,
    extras_marcados: Vec<(&'static str, String)>,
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
    for nome in EXTRAS_CHECKBOX {
        if let Some(no) = form
            .descendentes()
            .find(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
            && no.presente("checked")
        {
            extras_marcados.push((nome, no.atributo("value").unwrap_or("on").to_owned()));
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
        estados_marcados,
        estados_disponiveis,
        pagina_inicial_idx,
        opcoes_grupo,
    })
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

fn postar_filtro<V: EnvioDoControle>(
    url_tela: &str,
    html_tela: &HtmlServido,
    mime_tela: &str,
    instalacao: &Instalacao,
    tipo: TipoBloco,
    unidade: &str,
    pagina_idx: &str,
    palavras: &str,
    grupo: &str,
    snap: &SnapshotFiltros,
    estados: &BTreeSet<&'static str>,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<(String, HtmlServido, String), FalhaLeitura> {
    let codificacao = codificacao_da_tela(mime_tela).ok_or(FalhaLeitura::HtmlDeBlocosInvalido)?;
    let servida = TelaServida {
        url: url_tela,
        html: html_tela,
        codificacao,
    };
    let mut campos: Vec<(&str, &str)> = vec![
        ("hdnInfraPaginaAtual", pagina_idx),
        ("txtPalavrasPesquisaBloco", palavras),
        ("selGrupoBloco", grupo),
    ];
    if let Some(ug) = snap.unidade_geradora.as_deref() {
        campos.push(("selUnidadeGeradora", ug));
    }
    for (k, v) in &snap.extras_marcados {
        campos.push((k, v.as_str()));
    }
    for nome in TODOS_ESTADOS {
        if estados.contains(nome) {
            campos.push((nome, "on"));
        }
    }
    let operacao = operacao_filtrar(tipo);
    let submissao = derivar_submissao(&operacao, instalacao, &servida, Some(unidade), &campos)?;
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
        instalacao: instalacao.clone(),
        url: url_novo.clone(),
        html: html_novo.clone(),
        mime: mime_novo.clone(),
    };
    if conferir_escopo_da_lista(
        &controle_novo,
        &html_novo,
        "frmBlocoLista",
        tipo.acao(),
        unidade,
    )
    .is_none()
    {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    Ok((url_novo, html_novo, mime_novo))
}

#[allow(clippy::too_many_arguments)]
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

    if palavras_alvo == snap.palavras
        && grupo_efetivo == snap.grupo
        && estados_alvo == snap.estados_marcados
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
        &aberta.tela.url,
        &aberta.tela.html,
        &aberta.tela.mime,
        &instalacao,
        tipo,
        &unidade,
        "0",
        palavras_alvo,
        grupo_efetivo,
        &snap,
        &estados_alvo,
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
        &ultimo.0,
        &ultimo.1,
        &ultimo.2,
        &instalacao,
        tipo,
        &unidade,
        &snap.pagina_inicial_idx,
        &snap.palavras,
        &snap.grupo,
        &snap,
        &snap.estados_marcados,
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
