//! `ies processo buscar TERMO [--pagina N]` (contracts/cli/processo-buscar.md)
//! e `ies documento buscar TERMO [--pagina N]` (contracts/cli/documento-buscar.md):
//! Link guardado de `protocolo_pesquisar` ou GET do Controle → GET da tela →
//! POST da pesquisa → (N > 1) POST de `navegar(inicio)`. Cada chamada do
//! envio é uma requisição real única, sem retry nem redirect seguido; a
//! sessão fica na página/filtro em que a pesquisa a deixou.
use super::alvo::AlvoDaPesquisa;
use super::alvo::EmDocumentos;
#[cfg(test)]
use super::alvo::EmProcessos;
use super::erro_busca::ErroBuscaDeProcesso;
use super::filtros::{ContatoResolvido, FiltrosDaPesquisa};
use super::formulario_pesquisa::{
    ErroPesquisaProtocolo, conferir_orgaos, derivar_pagina_em_filtrada,
    derivar_pesquisa_em_filtrada, falha_do_envio, ids_orgaos_da_tela,
};
use super::oferta_continuacao::OfertaDePaginacao;
use super::paginacao::{
    Contagem, ErroPaginacaoDaPesquisa, PedidoDePaginaDaPesquisa, conferir_contagem,
    conferir_protocolo_servido, planejar_pagina_por, planejar_pagina_seguinte,
    proxima_pagina_oferecida,
};
use super::redirecionamento::UrlDeTrabalho;
use super::resposta::RespostaDaPesquisa;
use crate::colheita_do_controle::Colheita;
use crate::controle_reconhecido::unidade_do_controle;
use crate::formulario_web::{
    RespostaDoEnvio, SubmissaoDerivada, SubmissaoGuardada, TelaServida, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte::FalhaTransporte;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};
pub(crate) use inicio::tentar_link_guardado;
use inicio::{PesquisaAberta, abrir_pesquisa};
use std::cell::RefCell;

#[path = "fluxo/inicio.rs"]
mod inicio;

/// Arquivos privados da sessão já lidos: URL assinada do Controle e origem.
pub(crate) struct SessaoDaBusca<'a> {
    pub(crate) url_do_controle: &'a str,
    pub(crate) origem: &'a str,
    pub(crate) cookie: &'a CookieDaSessao,
}

/// O que o usuário pediu: termo (já validado pela borda), página opcional
/// e `--unidade` conferida.
pub(crate) struct PedidoDeBusca<'a> {
    pub(crate) termo: &'a str,
    pub(crate) pagina: Option<u32>,
    pub(crate) unidade: Option<&'a str>,
}

/// Contato da busca avançada, resolvido por AJAX e conferido no HTML.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ContatoSelecionado {
    pub(crate) id: String,
    pub(crate) rotulo: String,
    pub(crate) papeis: Vec<&'static str>,
}

/// Resposta observada, unidade do Controle e requisições feitas.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BuscaRealizada<R = RespostaDaPesquisa> {
    pub(crate) unidade: String,
    pub(crate) resposta: R,
    pub(crate) proxima_pagina: Option<u32>,
    /// Identidade resolvida pelo AJAX da tela; ausente no fluxo legado.
    pub(crate) contato_resolvido: Option<(String, String)>,
    pub(crate) contato_avancado: Option<ContatoSelecionado>,
    pub(crate) requisicoes: u8,
    /// URL de `procedimento_trabalhar` do 302, conferida e nunca seguida
    /// aqui; `processo buscar` a descarta, `processo NUP` a abre.
    pub(crate) trabalho: Option<UrlDeTrabalho>,
    /// Preparado em RAM para guardar a próxima página, se foi publicada.
    pub(crate) oferta_paginacao: Option<OfertaDePaginacao>,
}

/// O GET do Controle já feito e a unidade que ele publica (conferida).
#[derive(Debug)]
pub(crate) struct ControleLido {
    pub(crate) tela: TelaDoControle,
    pub(crate) unidade: String,
}

/// Requisição 1: GET do Controle (origem conferida antes de ler o cookie),
/// unidade reconhecida e comparada com `--unidade`.
pub(crate) fn ler_controle<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    envio: &mut V,
) -> Result<ControleLido, ErroBuscaDeProcesso> {
    ler_controle_interno(sessao, unidade_pedida, None, envio)
}

fn ler_controle_com_contagem<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<ControleLido, ErroBuscaDeProcesso> {
    ler_controle_interno(sessao, unidade_pedida, Some(requisicoes), envio)
}

fn ler_controle_interno<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    mut requisicoes: Option<&mut ContagemDeRequisicoes>,
    envio: &mut V,
) -> Result<ControleLido, ErroBuscaDeProcesso> {
    let tela = ler_tela_via(
        sessao.url_do_controle,
        sessao.cookie,
        sessao.origem,
        |url, cookie| {
            if let Some(contagem) = requisicoes.take() {
                contagem.registrar();
            }
            envio.get(url, cookie)
        },
    )?;
    let unidade = unidade_do_controle(&tela.html)?;
    if unidade_pedida.is_some_and(|s| s.split_whitespace().collect::<Vec<_>>().join(" ") != unidade)
    {
        return Err(ErroBuscaDeProcesso::UnidadeDoControleDiferenteDaSolicitada);
    }
    Ok(ControleLido { tela, unidade })
}

use super::contato::Sugestao;
pub(crate) use super::selecoes::CatalogoDaPesquisa;

#[derive(serde::Serialize)]
pub(crate) struct SugestoesDaPesquisa {
    pub(crate) unidade: String,
    pub(crate) requisicoes: u8,
    pub(crate) sugestoes: Vec<Sugestao>,
}

/// Abre a tela de pesquisa e consulta apenas o autocomplete publicado.
pub(crate) fn buscar_sugestoes<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    catalogo: CatalogoDaPesquisa,
    termo: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<SugestoesDaPesquisa, ErroBuscaDeProcesso> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let aberta = abrir_pesquisa(sessao, unidade_pedida, colheita, &mut requisicoes, envio)?;
    let sugestoes = super::selecoes::sugerir(
        envio,
        &aberta.instalacao,
        &servida(&aberta.tela)?,
        sessao.cookie,
        catalogo,
        termo,
        &mut requisicoes,
    )?;
    Ok(SugestoesDaPesquisa {
        unidade: aberta.unidade,
        requisicoes: requisicoes.total_u8(),
        sugestoes,
    })
}

/// Orçamento: página 1 = GET + GET + POST; página N = mais um POST.
#[cfg(test)]
pub(crate) fn buscar_processo<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada, ErroBuscaDeProcesso> {
    buscar_colhendo::<EmProcessos, V>(sessao, pedido, &Colheita::nenhuma(), envio)
}

/// [`buscar_processo`] em `A` (processos ou documentos), com a colheita do
/// Controle lido (nenhuma requisição a mais).
#[cfg(test)]
pub(crate) fn buscar_colhendo<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    buscar_colhendo_filtrado::<A, V>(
        sessao,
        pedido,
        FiltrosDaPesquisa::default(),
        colheita,
        envio,
    )
}

pub(crate) fn buscar_colhendo_filtrado<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    buscar_colhendo_contado_filtrado::<A, V>(
        sessao,
        pedido,
        filtros,
        colheita,
        &mut requisicoes,
        envio,
    )
}

/// Versão que deixa a contagem disponível também quando uma tentativa
/// falha, para que o chamador e os testes observem o custo real do fluxo.
#[cfg(test)]
pub(crate) fn buscar_colhendo_contado<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    colheita: &Colheita<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    buscar_colhendo_contado_filtrado::<A, V>(
        sessao,
        pedido,
        FiltrosDaPesquisa::default(),
        colheita,
        requisicoes,
        envio,
    )
}

pub(crate) fn buscar_colhendo_contado_filtrado<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    colheita: &Colheita<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let aberta = abrir_pesquisa(sessao, pedido.unidade, colheita, requisicoes, envio)?;
    pesquisar_na_tela::<A, V>(
        &aberta,
        sessao.cookie,
        pedido,
        filtros,
        colheita,
        requisicoes,
        envio,
    )
}

/// Tenta a próxima página a partir da submissão preservada pela resposta
/// anterior. O chamador faz o fallback integral quando qualquer conferência
/// falhar, incluindo recusa do servidor.
pub(crate) fn buscar_documentos_com_oferta<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    oferta: &OfertaDePaginacao,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada<super::documentos::RespostaDeDocumentos>, (ErroBuscaDeProcesso, u8)> {
    let instalacao = Instalacao::interpretar(sessao.origem)
        .ok_or((ErroBuscaDeProcesso::ContinuacaoDeOutraInstalacao, 0))?;
    if !oferta.cursor_coerente()
        || oferta.pagina_seguinte != pedido.pagina.unwrap_or(1)
        || pedido
            .unidade
            .is_some_and(|u| u.split_whitespace().collect::<Vec<_>>().join(" ") != oferta.unidade)
    {
        return Err((
            ErroBuscaDeProcesso::Paginacao(
                ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada,
            ),
            0,
        ));
    }
    let submissao = oferta
        .submissao
        .restaurar_paginacao(
            &super::paginacao::PAGINAR_PESQUISA_DE_PROTOCOLO,
            &instalacao,
            oferta.inicio,
        )
        .map_err(|erro| {
            (
                ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Submissao(erro)),
                0,
            )
        })?;
    let selecoes: Vec<_> = oferta
        .selecoes
        .iter()
        .map(|selecao| {
            selecao.restaurar().ok_or_else(|| {
                (
                    ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Submissao(
                        crate::formulario_web::ErroSubmissaoFormulario::FormularioAusenteNaTela,
                    )),
                    0,
                )
            })
        })
        .collect::<Result<_, _>>()?;
    let filtros = FiltrosDaPesquisa {
        selecoes: &selecoes,
        orgaos_resolvidos: oferta.orgaos_resolvidos.as_deref(),
        ..filtros
    };
    let pagina = PedidoDePaginaDaPesquisa {
        numero: u64::from(oferta.pagina_seguinte),
        inicio: oferta.inicio,
        total: oferta.total,
        esperada: oferta.faixa,
    };
    let mut requisicoes = ContagemDeRequisicoes::default();
    let resultado = (|| {
        let (enviada, resultado) = enviar(sessao.cookie, envio, &mut requisicoes, submissao)?;
        let html = match enviada {
            RespostaDoEnvio::Html(html) => html,
            RespostaDoEnvio::Redirecionamento(_) => {
                return Err(ErroBuscaDeProcesso::Paginacao(
                    ErroPaginacaoDaPesquisa::RedirecionamentoAoPaginarAPesquisa,
                ));
            }
        };
        super::selecoes::conferir_eco(&html, filtros)?;
        conferir_protocolo_servido(&html, pedido.termo).map_err(ErroBuscaDeProcesso::Paginacao)?;
        if let Some(esperados) = filtros.orgaos_resolvidos {
            super::formulario_pesquisa::conferir_orgaos(&html, esperados)?;
        }
        let resposta = EmDocumentos::ler_pagina(&html, (pagina.esperada, pagina.numero))
            .map_err(|erro| ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Resposta(erro)))?;
        let contagem = EmDocumentos::contagem(&resposta);
        conferir_contagem(&pagina, contagem)?;
        let pagina_seguinte =
            proxima_pagina_oferecida(contagem, Some(&html), oferta.pagina_seguinte);
        let oferta_paginacao = pagina_seguinte.and_then(|seguinte| {
            oferta_paginacao_documentos(
                super::regras_formulario::PesquisarEm::Documentos,
                &instalacao,
                &resultado.url,
                &resultado.mime,
                &html,
                &oferta.unidade,
                pedido.termo,
                oferta.pagina_seguinte,
                seguinte,
                contagem,
                filtros,
                &selecoes,
                filtros.orgaos_resolvidos,
            )
        });
        let contato_avancado = super::selecoes::contato_selecionado(&selecoes, filtros.avancados);
        EmDocumentos::colher(&resposta, colheita, &resultado.url);
        Ok(BuscaRealizada {
            unidade: oferta.unidade.clone(),
            resposta,
            proxima_pagina: pagina_seguinte,
            contato_resolvido: None,
            contato_avancado,
            requisicoes: requisicoes.total_u8(),
            trabalho: None,
            oferta_paginacao,
        })
    })();
    resultado.map_err(|erro| (erro, requisicoes.total_u8()))
}

fn pesquisar_na_tela<A: AlvoDaPesquisa, V: EnvioDoControle>(
    aberta: &PesquisaAberta,
    cookie: &CookieDaSessao,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    colheita: &Colheita<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let unidade = &aberta.unidade;
    let instalacao = &aberta.instalacao;
    let servida_inicial = servida(&aberta.tela)?;
    let selecoes = super::selecoes::resolver(
        envio,
        instalacao,
        &servida_inicial,
        cookie,
        filtros,
        requisicoes,
    )?;
    // Uma consulta adicional, somente para o filtro explícito de interessado.
    let contato_resolvido = if let Some(pedido_contato) = filtros.contato_pedido {
        if !matches!(A::EM, super::regras_formulario::PesquisarEm::Processos) {
            return Err(ErroBuscaDeProcesso::ContatoNaoDeclarado);
        }
        Some(super::contato::resolver(
            envio,
            instalacao,
            &servida_inicial,
            cookie,
            pedido_contato,
            requisicoes,
        )?)
    } else {
        None
    };
    let orgaos_pedidos = filtros
        .avancados
        .map_or(&[][..], |opcoes| opcoes.orgao_gerador.as_slice());
    let orgaos_resolvidos = if orgaos_pedidos.is_empty() {
        None
    } else {
        Some(ids_orgaos_da_tela(servida_inicial.html, orgaos_pedidos)?)
    };
    let filtros = FiltrosDaPesquisa {
        orgaos_resolvidos: orgaos_resolvidos.as_deref(),
        selecoes: &selecoes,
        contato: contato_resolvido
            .as_ref()
            .map(|(id, rotulo)| ContatoResolvido { id, rotulo })
            .or(filtros.contato),
        ..filtros
    };
    // POST da pesquisa (a resolução nunca é repetida na paginação).
    let termo = pedido.termo;
    let submissao = derivar_pesquisa_em_filtrada(
        A::EM,
        instalacao,
        &servida_inicial,
        (unidade, termo),
        filtros,
    )?;
    let (enviada, resultado) = enviar(cookie, envio, requisicoes, submissao)?;
    let interpretado = A::interpretar(enviada, instalacao)?;
    let (resposta, html) = (interpretado.resposta, interpretado.html);
    if let Some(contato) = filtros.contato {
        let html = html
            .as_ref()
            .ok_or(ErroBuscaDeProcesso::ContatoEcoDivergente)?;
        super::contato::conferir_eco(html, contato)?;
    }
    if let Some(html) = &html {
        super::selecoes::conferir_eco(html, filtros)?;
        if let Some(esperados) = filtros.orgaos_resolvidos {
            conferir_orgaos(html, esperados)?;
        }
    }
    let contato_avancado = html
        .as_ref()
        .and_then(|_| super::selecoes::contato_selecionado(&selecoes, filtros.avancados));
    let solicitada = pedido.pagina.unwrap_or(1);
    let contagem = A::contagem(&resposta);
    let pagina = planejar_pagina_por(contagem, html.as_ref(), solicitada)?;
    A::colher(&resposta, colheita, &resultado.url);
    let Some(pagina) = pagina else {
        let proxima_pagina = proxima_pagina_oferecida(contagem, html.as_ref(), solicitada);
        let oferta_paginacao = proxima_pagina.and_then(|seguinte| {
            oferta_paginacao_documentos(
                A::EM,
                instalacao,
                &resultado.url,
                &resultado.mime,
                html.as_ref()?,
                unidade,
                termo,
                solicitada,
                seguinte,
                contagem,
                filtros,
                &selecoes,
                orgaos_resolvidos.as_deref(),
            )
        });
        return Ok(BuscaRealizada {
            unidade: unidade.clone(),
            resposta,
            proxima_pagina,
            contato_resolvido,
            contato_avancado,
            requisicoes: requisicoes.total_u8(),
            trabalho: interpretado.trabalho,
            oferta_paginacao,
        });
    };
    // 4. POST de `navegar(inicio)` derivado da tela de resultado.
    let html = html.ok_or(ErroBuscaDeProcesso::Paginacao(
        ErroPaginacaoDaPesquisa::HtmlDaRespostaParaPaginarAusente,
    ))?;
    conferir_protocolo_servido(&html, termo)?;
    let tela_do_resultado = TelaAtual {
        url: resultado.url,
        html,
        mime: resultado.mime,
    };
    let submissao = derivar_pagina_em_filtrada(
        A::EM,
        instalacao,
        &servida(&tela_do_resultado)?,
        (unidade, termo),
        pagina.inicio,
        filtros,
    )?;
    let (enviada, resultado) = enviar(cookie, envio, requisicoes, submissao)?;
    let (resposta, proxima_pagina, oferta_paginacao) = match enviada {
        RespostaDoEnvio::Redirecionamento(_) => {
            return Err(ErroBuscaDeProcesso::Paginacao(
                ErroPaginacaoDaPesquisa::RedirecionamentoAoPaginarAPesquisa,
            ));
        }
        RespostaDoEnvio::Html(html) => {
            if let Some(contato) = filtros.contato {
                super::contato::conferir_eco(&html, contato)?;
            }
            super::selecoes::conferir_eco(&html, filtros)?;
            if let Some(esperados) = filtros.orgaos_resolvidos {
                conferir_orgaos(&html, esperados)?;
            }
            let resposta =
                A::ler_pagina(&html, (pagina.esperada, pagina.numero)).map_err(|erro| {
                    ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Resposta(erro))
                })?;
            let contagem = A::contagem(&resposta);
            conferir_contagem(&pagina, contagem)?;
            let proxima_pagina = proxima_pagina_oferecida(contagem, Some(&html), solicitada);
            let oferta_paginacao = proxima_pagina.and_then(|seguinte| {
                oferta_paginacao_documentos(
                    A::EM,
                    instalacao,
                    &resultado.url,
                    &resultado.mime,
                    &html,
                    unidade,
                    termo,
                    solicitada,
                    seguinte,
                    contagem,
                    filtros,
                    &selecoes,
                    orgaos_resolvidos.as_deref(),
                )
            });
            (resposta, proxima_pagina, oferta_paginacao)
        }
    };
    A::colher(&resposta, colheita, &resultado.url);
    Ok(BuscaRealizada {
        unidade: unidade.clone(),
        resposta,
        proxima_pagina,
        contato_resolvido,
        contato_avancado,
        requisicoes: requisicoes.total_u8(),
        trabalho: None,
        oferta_paginacao,
    })
}

#[allow(clippy::too_many_arguments)]
fn oferta_paginacao_documentos(
    em: super::regras_formulario::PesquisarEm,
    instalacao: &Instalacao,
    url: &str,
    mime: &str,
    html: &crate::tela_html::HtmlServido,
    unidade: &str,
    termo: &str,
    pagina_emitida: u32,
    pagina_seguinte: u32,
    contagem: super::paginacao::Contagem,
    filtros: FiltrosDaPesquisa<'_>,
    selecoes: &[super::selecoes::Selecao],
    orgaos_resolvidos: Option<&[String]>,
) -> Option<OfertaDePaginacao> {
    if em != super::regras_formulario::PesquisarEm::Documentos {
        return None;
    }
    let pedido =
        planejar_pagina_seguinte(contagem, html, pagina_emitida, pagina_seguinte).ok()??;
    let codificacao = codificacao_da_tela(mime)?;
    let tela = TelaServida {
        url,
        html,
        codificacao,
    };
    let submissao = derivar_pagina_em_filtrada(
        em,
        instalacao,
        &tela,
        (unidade, termo),
        pedido.inicio,
        filtros,
    )
    .ok()?;
    let submissao = SubmissaoGuardada::guardar(&submissao).ok()?;
    Some(OfertaDePaginacao {
        pagina_emitida,
        pagina_seguinte,
        inicio: pedido.inicio,
        faixa: pedido.esperada,
        total: pedido.total,
        unidade: unidade.to_owned(),
        submissao,
        selecoes: selecoes
            .iter()
            .map(super::selecoes::Selecao::guardar)
            .collect(),
        orgaos_resolvidos: orgaos_resolvidos.map(<[String]>::to_vec),
    })
}

/// URL e `Content-Type` da resposta de um POST, para derivar o seguinte.
struct Resultado {
    url: String,
    mime: String,
}

fn servida(tela: &TelaAtual) -> Result<TelaServida<'_>, ErroBuscaDeProcesso> {
    let codificacao =
        codificacao_da_tela(&tela.mime).ok_or(ErroBuscaDeProcesso::CharsetDaTelaNaoSuportado)?;
    Ok(TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao,
    })
}

/// Um GET de URL já autorizada (link publicado pelo Controle).
fn obter_tela<V: EnvioDoControle>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    url: &str,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<TelaAtual, FalhaTransporte> {
    let cookie = cookie.valor()?;
    requisicoes.registrar();
    let resposta = envio.get(url, cookie)?;
    let (html, mime) = decodificar_tela_get(instalacao, url, resposta)?;
    Ok(TelaAtual {
        url: url.to_owned(),
        html,
        mime,
    })
}

/// Um POST, sem retry; o 302 volta como dado, nunca seguido.
fn enviar<V: EnvioDoControle>(
    cookie: &CookieDaSessao,
    envio: &mut V,
    requisicoes: &mut ContagemDeRequisicoes,
    submissao: SubmissaoDerivada,
) -> Result<(RespostaDoEnvio, Resultado), ErroBuscaDeProcesso> {
    let url = submissao.url().to_owned();
    let mime = RefCell::new(String::new());
    let resposta = enviar_submissao_via(submissao, cookie, |s, c| {
        requisicoes.registrar();
        let resposta = envio.post(s, c)?;
        mime.replace(resposta.resposta.mime.clone());
        Ok(resposta)
    })
    .map_err(|erro| ErroBuscaDeProcesso::Pesquisa(falha_do_envio(erro)))?;
    Ok((
        resposta,
        Resultado {
            url,
            mime: mime.into_inner(),
        },
    ))
}

#[cfg(test)]
#[path = "tests_fluxo.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "tests_fluxo_contato.rs"]
mod tests_contato;

#[cfg(test)]
#[path = "tests_colheita_resultados.rs"]
mod tests_colheita_resultados;
