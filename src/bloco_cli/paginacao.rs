//! Paginação da lista de blocos por formulário observado, sem executar JS.
use super::{
    FalhaLeitura,
    abertura::{ListaAberta, conferir_escopo},
};
use crate::bloco::{self, ErroBloco, ListaComLinks, TipoBloco};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
    localizar_formulario,
};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::arvore;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle;

const SELETORES_PAGINACAO: [&str; 2] = ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"];

const FILTRO_CAMPOS: [&str; 11] = [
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
];

fn operacao_paginar(tipo: TipoBloco) -> OperacaoDeFormulario {
    OperacaoDeFormulario {
        acao: tipo.acao(),
        formulario: "frmBlocoLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraPaginaAtual", "hdnInfraTipoPagina"],
        campos_ocultos_reescritos: &["hdnInfraPaginaAtual"],
        campos_usuario: &[
            "selInfraPaginacaoSuperior",
            "selInfraPaginacaoInferior",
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

fn pagina_atual_no_formulario(html: &crate::tela_html::HtmlServido) -> Option<String> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoLista").ok()?;
    let mut valores = form
        .descendentes()
        .filter(|n| n.nome() == "input" && n.atributo("name") == Some("hdnInfraPaginaAtual"));
    let no = valores.next()?;
    if valores.next().is_some() {
        return None;
    }
    no.atributo("value").map(str::to_owned)
}

fn script_corresponde(onclick: Option<&str>, sinal: char, indice_atual: usize) -> bool {
    let Some(bruto) = onclick else {
        return false;
    };
    let limpo: String = bruto.chars().filter(|c| !c.is_whitespace()).collect();
    limpo.contains(&format!("infraAcaoPaginar('{sinal}',0,'Infra',null)"))
        || limpo.contains(&format!(
            "infraAcaoPaginar('{sinal}',{indice_atual},'Infra',null)"
        ))
}

fn seta_oferecida(html: &crate::tela_html::HtmlServido, sinal: char, indice_atual: usize) -> bool {
    let dom = arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmBlocoLista") else {
        return false;
    };
    let prefixo = if sinal == '+' {
        "lnkInfraProximaPagina"
    } else {
        "lnkInfraPaginaAnterior"
    };
    ["Superior", "Inferior"].into_iter().any(|sufixo| {
        form.com_id(&format!("{prefixo}{sufixo}")).any(|no| {
            no.nome() == "a" && script_corresponde(no.atributo("onclick"), sinal, indice_atual)
        })
    })
}

/// Prova que os seletores (ou as setas em listas de 2 páginas) oferecem o destino.
pub(super) fn conferir_indice_da_pagina(
    html: &crate::tela_html::HtmlServido,
    indice: &str,
    atual: Option<&str>,
) -> Result<Vec<&'static str>, FalhaLeitura> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmBlocoLista")?;
    let mut seletores = Vec::new();
    for nome in SELETORES_PAGINACAO {
        let mut achados = 0usize;
        for no in form.elementos("select") {
            if no.atributo("name") != Some(nome) || no.presente("disabled") {
                continue;
            }
            achados += 1;
            let valores: Vec<_> = no
                .elementos("option")
                .map(|o| o.atributo("value"))
                .collect();
            if valores.iter().filter(|v| **v == Some(indice)).count() != 1 {
                return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
            }
        }
        if achados > 1 {
            return Err(FalhaLeitura::HtmlDeBlocosInvalido);
        }
        if achados == 1 {
            seletores.push(nome);
        }
    }
    if seletores.contains(&"selInfraPaginacaoSuperior") {
        return Ok(seletores);
    }
    if !seletores.is_empty() {
        return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
    }
    let Some(atual_idx) = atual.and_then(|v| v.parse::<usize>().ok()) else {
        return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
    };
    let Ok(alvo_idx) = indice.parse::<usize>() else {
        return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
    };
    if alvo_idx == atual_idx + 1 && seta_oferecida(html, '+', atual_idx) {
        return Ok(Vec::new());
    }
    if alvo_idx + 1 == atual_idx && seta_oferecida(html, '-', atual_idx) {
        return Ok(Vec::new());
    }
    Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida))
}

fn extrair_campos_de_filtro(html: &crate::tela_html::HtmlServido) -> Vec<(&'static str, String)> {
    let dom = arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmBlocoLista") else {
        return Vec::new();
    };
    let mut extras = Vec::new();
    for nome in FILTRO_CAMPOS {
        let Some(no) = form
            .descendentes()
            .find(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
        else {
            continue;
        };
        if nome.starts_with("chk") {
            if no.presente("checked") {
                extras.push((nome, no.atributo("value").unwrap_or("on").to_owned()));
            }
        } else if no.nome() == "select" {
            let selecionada = no
                .elementos("option")
                .find(|o| o.presente("selected") && !o.presente("disabled"))
                .or_else(|| no.elementos("option").find(|o| !o.presente("disabled")))
                .and_then(|o| o.atributo("value"))
                .unwrap_or("")
                .to_owned();
            extras.push((nome, selecionada));
        } else {
            extras.push((nome, no.atributo("value").unwrap_or("").to_owned()));
        }
    }
    extras
}

fn validar_geometria(
    pagina: usize,
    total: usize,
    faixa: &crate::legenda::Faixa,
    tamanho_referencia: Option<usize>,
) -> Result<(), FalhaLeitura> {
    if faixa.inicio == 0 || faixa.fim < faixa.inicio || faixa.fim > total {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let tamanho_atual = faixa.fim - faixa.inicio + 1;
    if pagina == 1 {
        if faixa.inicio != 1 {
            return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
        }
        return Ok(());
    }
    let anteriores = pagina - 1;
    if faixa.inicio <= 1 || !(faixa.inicio - 1).is_multiple_of(anteriores) {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let tamanho_pagina = (faixa.inicio - 1) / anteriores;
    if let Some(esperado) = tamanho_referencia
        && tamanho_pagina != esperado
    {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    if tamanho_atual > tamanho_pagina || (faixa.fim < total && tamanho_atual != tamanho_pagina) {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn post_pagina<V: EnvioDoControle>(
    url_tela: &str,
    html_tela: &crate::tela_html::HtmlServido,
    mime_tela: &str,
    origem_tela: &crate::transporte::envio_post::TelaDoControle,
    guardada: bool,
    tipo: TipoBloco,
    pagina: usize,
    total: usize,
    tamanho_referencia: Option<usize>,
    unidade: &str,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<(ListaComLinks, String, crate::tela_html::HtmlServido, String), FalhaLeitura> {
    let indice_alvo = (pagina - 1).to_string();
    let atual_no_form = pagina_atual_no_formulario(html_tela);
    let seletores = conferir_indice_da_pagina(html_tela, &indice_alvo, atual_no_form.as_deref())?;
    let codificacao = codificacao_da_tela(mime_tela)
        .ok_or(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida))?;
    let servida = TelaServida {
        url: url_tela,
        html: html_tela,
        codificacao,
    };
    let extras = extrair_campos_de_filtro(html_tela);
    let mut campos: Vec<(&str, &str)> = vec![("hdnInfraPaginaAtual", indice_alvo.as_str())];
    for seletor in seletores {
        campos.push((seletor, indice_alvo.as_str()));
    }
    for (nome, valor) in &extras {
        campos.push((*nome, valor.as_str()));
    }
    let operacao = operacao_paginar(tipo);
    let submissao = derivar_submissao(
        &operacao,
        &origem_tela.instalacao,
        &servida,
        Some(unidade),
        &campos,
    )?;
    let url_post = submissao.url().to_owned();
    let mut mime_post = String::new();
    *requisicoes += 1;
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), |post, cookie| {
        let r = envio.post(post, cookie)?;
        mime_post.clone_from(&r.resposta.mime);
        Ok(r)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    };
    if guardada && conferir_escopo(origem_tela, &html, tipo, unidade).is_none() {
        return Err(FalhaLeitura::HtmlDeBlocosInvalido);
    }
    if let Some(atual_depois) = pagina_atual_no_formulario(&html)
        && atual_depois != indice_alvo
    {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let lista_destino = bloco::ler_lista(&html, tipo)?;
    if lista_destino.lista.total_declarado != total {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let faixa_destino = lista_destino
        .lista
        .faixa_observada
        .as_ref()
        .ok_or(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente))?;
    validar_geometria(pagina, total, faixa_destino, tamanho_referencia)?;
    Ok((lista_destino, url_post, html, mime_post))
}

/// Abre a página `pagina` (1-based) para qualquer tipo de bloco, reusando a
/// resposta inicial quando ela já corresponde à página pedida e preservando
/// filtros e checkboxes ativos ao paginar por POST.
pub(super) fn ler_pagina_solicitada<V: EnvioDoControle>(
    aberta: &ListaAberta,
    tipo: TipoBloco,
    pagina: u32,
    unidade: &str,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<Option<ListaComLinks>, FalhaLeitura> {
    let pagina = usize::try_from(pagina)
        .ok()
        .filter(|p| *p >= 1)
        .ok_or(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida))?;
    let total = aberta.lista.lista.total_declarado;
    let Some(faixa_inicial) = aberta.lista.lista.faixa_observada.as_ref() else {
        if pagina == 1 {
            return Ok(None);
        }
        return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
    };
    let inicio_inicial = faixa_inicial.inicio;
    let fim_inicial = faixa_inicial.fim;
    let indice_alvo = (pagina - 1).to_string();
    let atual_no_form = pagina_atual_no_formulario(&aberta.tela.html);
    if pagina == 1 && inicio_inicial == 1 {
        return Ok(None);
    }
    if pagina > 1 && atual_no_form.as_deref() == Some(indice_alvo.as_str()) {
        validar_geometria(pagina, total, faixa_inicial, None)?;
        return Ok(None);
    }
    if pagina > 1 && inicio_inicial == 1 && fim_inicial == total {
        return Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida));
    }

    let tela = &aberta.tela;
    let tamanho_referencia = (inicio_inicial == 1).then_some(fim_inicial);
    let (lista_destino, _, _, _) = post_pagina(
        &tela.url,
        &tela.html,
        &tela.mime,
        tela,
        aberta.guardada,
        tipo,
        pagina,
        total,
        tamanho_referencia,
        unidade,
        sessao,
        envio,
        requisicoes,
    )?;
    Ok(Some(lista_destino))
}

pub(super) fn ler_todas_paginas<V: EnvioDoControle>(
    aberta: ListaAberta,
    tipo: TipoBloco,
    unidade: &str,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<bloco::ListaDeBlocos, FalhaLeitura> {
    let ListaAberta {
        mut lista,
        tela,
        guardada,
    } = aberta;
    let total = lista.lista.total_declarado;
    let Some(faixa_inicial) = lista.lista.faixa_observada else {
        return Ok(lista.lista);
    };
    if faixa_inicial.inicio == 1 && faixa_inicial.fim == total {
        return Ok(lista.lista);
    }
    let pagina_inicial = pagina_atual_no_formulario(&tela.html)
        .and_then(|v| v.parse::<usize>().ok())
        .map_or(1, |idx| idx + 1);
    let mut cur_url = tela.url.clone();
    let mut cur_html = tela.html.clone();
    let mut cur_mime = tela.mime.clone();
    let mut primeira_itens = if pagina_inicial == 1 {
        std::mem::take(&mut lista.lista.itens)
    } else {
        let (p1, u, h, m) = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            &tela,
            guardada,
            tipo,
            1,
            total,
            None,
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
        cur_url = u;
        cur_html = h;
        cur_mime = m;
        p1.lista.itens
    };
    let tamanho_pagina = primeira_itens.len();
    if tamanho_pagina == 0 || total == 0 {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let mut acumuladas = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for item in primeira_itens.drain(..) {
        if !vistos.insert(item.numero.clone()) {
            return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
        }
        acumuladas.push(item);
    }
    let total_paginas = total.div_ceil(tamanho_pagina);
    let mut pagina_corrente = 1usize;
    for pagina in 2..=total_paginas {
        let (pn, u, h, m) = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            &tela,
            guardada,
            tipo,
            pagina,
            total,
            Some(tamanho_pagina),
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
        cur_url = u;
        cur_html = h;
        cur_mime = m;
        pagina_corrente = pagina;
        for item in pn.lista.itens {
            if !vistos.insert(item.numero.clone()) {
                return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
            }
            acumuladas.push(item);
        }
    }
    if acumuladas.len() != total {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    if pagina_corrente != pagina_inicial {
        let _ = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            &tela,
            guardada,
            tipo,
            pagina_inicial,
            total,
            Some(tamanho_pagina),
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
    }
    Ok(bloco::ListaDeBlocos {
        tipo,
        total_declarado: total,
        faixa_observada: Some(crate::legenda::Faixa {
            inicio: 1,
            fim: total,
        }),
        itens: acumuladas,
    })
}

pub(super) struct BlocoLocalizado {
    pub(super) url: String,
    pub(super) estado: crate::bloco_estado::EstadoDoBloco,
}

pub(super) fn procurar_bloco_outras_paginas<V: EnvioDoControle>(
    aberta: &ListaAberta,
    tipo: TipoBloco,
    numero: &str,
    unidade: &str,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<Option<BlocoLocalizado>, FalhaLeitura> {
    let total = aberta.lista.lista.total_declarado;
    let Some(faixa_inicial) = &aberta.lista.lista.faixa_observada else {
        return Ok(None);
    };
    if faixa_inicial.inicio == 1 && faixa_inicial.fim == total {
        return Ok(None);
    }
    let tela = &aberta.tela;
    let pagina_inicial = pagina_atual_no_formulario(&tela.html)
        .and_then(|v| v.parse::<usize>().ok())
        .map_or(1, |idx| idx + 1);
    let mut cur_url = tela.url.clone();
    let mut cur_html = tela.html.clone();
    let mut cur_mime = tela.mime.clone();
    let mut pagina_corrente = pagina_inicial;
    let mut tamanho_pagina = if pagina_inicial == 1 {
        aberta.lista.lista.itens.len()
    } else {
        0
    };
    let mut encontrado = None;
    let resolver =
        |lista: &ListaComLinks, tela_url: &str| -> Result<Option<BlocoLocalizado>, FalhaLeitura> {
            let Some(item) = lista.lista.itens.iter().find(|item| item.numero == numero) else {
                return Ok(None);
            };
            let url = bloco::resolver_link(
                &tela.instalacao,
                tela_url,
                lista.href_do_bloco(numero)?,
                crate::acao_do_sei::AcaoDoSei::RelBlocoProtocoloListar,
                Some(numero),
            )?;
            Ok(Some(BlocoLocalizado {
                url,
                estado: item.estado,
            }))
        };
    if pagina_inicial != 1 {
        let (p1, u, h, m) = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            tela,
            aberta.guardada,
            tipo,
            1,
            total,
            None,
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
        tamanho_pagina = p1.lista.itens.len();
        cur_url = u;
        cur_html = h;
        cur_mime = m;
        pagina_corrente = 1;
        encontrado = resolver(&p1, &cur_url)?;
    }
    if tamanho_pagina == 0 || total == 0 {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let total_paginas = total.div_ceil(tamanho_pagina);
    if encontrado.is_none() {
        for pagina in 2..=total_paginas {
            if pagina == pagina_inicial {
                continue;
            }
            let (pn, u, h, m) = post_pagina(
                &cur_url,
                &cur_html,
                &cur_mime,
                tela,
                aberta.guardada,
                tipo,
                pagina,
                total,
                Some(tamanho_pagina),
                unidade,
                sessao,
                envio,
                requisicoes,
            )?;
            cur_url = u;
            cur_html = h;
            cur_mime = m;
            pagina_corrente = pagina;
            if let Some(hit) = resolver(&pn, &cur_url)? {
                encontrado = Some(hit);
                break;
            }
        }
    }
    if pagina_corrente != pagina_inicial {
        let _ = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            tela,
            aberta.guardada,
            tipo,
            pagina_inicial,
            total,
            Some(tamanho_pagina),
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
    }
    Ok(encontrado)
}
