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
    let seletores = conferir_indice_da_pagina(&tela.html, &indice_alvo, atual_no_form.as_deref())?;
    let codificacao = codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida))?;
    let servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    };
    let extras = extrair_campos_de_filtro(&tela.html);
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
        &tela.instalacao,
        &servida,
        Some(unidade),
        &campos,
    )?;

    *requisicoes += 1;
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), |post, cookie| {
        envio.post(post, cookie)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    };
    if aberta.guardada && conferir_escopo(tela, &html, tipo, unidade).is_none() {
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
    let tamanho_referencia = (inicio_inicial == 1).then_some(fim_inicial);
    validar_geometria(pagina, total, faixa_destino, tamanho_referencia)?;
    Ok(Some(lista_destino))
}
