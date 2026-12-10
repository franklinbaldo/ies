use super::*;

pub(crate) fn buscar_continuando<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    continuacao: &super::super::continuacao::Continuacao,
    geracao: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let mut tentativas = 0;
    if let Some(oferta) = continuacao.oferta_paginacao(
        sessao.origem,
        geracao,
        sessao.url_do_controle,
        pedido.unidade.unwrap_or(""),
        pedido.pagina.unwrap_or(1),
    ) {
        match buscar_com_oferta::<A, V>(sessao, pedido, filtros, &oferta, colheita, envio) {
            Ok(busca) => return Ok(busca),
            Err((_, feitas)) => tentativas = feitas,
        }
    }
    let mut busca = buscar_colhendo_filtrado::<A, V>(sessao, pedido, filtros, colheita, envio)?;
    busca.requisicoes = busca.requisicoes.saturating_add(tentativas);
    Ok(busca)
}

/// Tenta a próxima página a partir da submissão preservada pela resposta
/// anterior. O chamador faz o fallback integral quando qualquer conferência
/// falhar, incluindo recusa do servidor.
fn buscar_com_oferta<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    oferta: &OfertaDePaginacao,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaRealizada<A::Resposta>, (ErroBuscaDeProcesso, u8)> {
    let instalacao = Instalacao::interpretar(sessao.origem)
        .ok_or((ErroBuscaDeProcesso::ContinuacaoDeOutraInstalacao, 0))?;
    if !oferta.cursor_coerente()
        || oferta.pagina_seguinte != pedido.pagina.unwrap_or(1)
        || filtros.contato_pedido.is_some() != oferta.contato_resolvido.is_some()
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
            &super::super::paginacao::PAGINAR_PESQUISA_DE_PROTOCOLO,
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
            selecao.restaurar().ok_or((
                ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Submissao(
                    crate::formulario_web::ErroSubmissaoFormulario::FormularioAusenteNaTela,
                )),
                0,
            ))
        })
        .collect::<Result<_, _>>()?;
    let filtros = FiltrosDaPesquisa {
        selecoes: &selecoes,
        orgaos_resolvidos: oferta.orgaos_resolvidos.as_deref(),
        contato: oferta
            .contato_resolvido
            .as_ref()
            .map(|(id, rotulo)| ContatoResolvido { id, rotulo }),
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
        super::super::selecoes::conferir_eco(&html, filtros)?;
        if let Some(contato) = filtros.contato {
            super::super::contato::conferir_eco(&html, contato)?;
        }
        conferir_protocolo_servido(&html, pedido.termo).map_err(ErroBuscaDeProcesso::Paginacao)?;
        if let Some(esperados) = filtros.orgaos_resolvidos {
            super::super::formulario_pesquisa::conferir_orgaos(&html, esperados)?;
        }
        let resposta = A::ler_pagina(&html, (pagina.esperada, pagina.numero))
            .map_err(|erro| ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Resposta(erro)))?;
        let contagem = A::contagem(&resposta);
        conferir_contagem(&pagina, contagem)?;
        let pagina_seguinte =
            proxima_pagina_oferecida(contagem, Some(&html), oferta.pagina_seguinte);
        let oferta_paginacao = pagina_seguinte.and_then(|seguinte| {
            oferta_paginacao(
                A::EM,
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
            )
        });
        let contato_avancado =
            super::super::selecoes::contato_selecionado(&selecoes, filtros.avancados);
        A::colher(&resposta, colheita, &resultado.url, pedido.termo);
        Ok(BuscaRealizada {
            unidade: oferta.unidade.clone(),
            resposta,
            proxima_pagina: pagina_seguinte,
            contato_resolvido: oferta.contato_resolvido.clone(),
            contato_avancado,
            requisicoes: requisicoes.total_u8(),
            trabalho: None,
            oferta_paginacao,
        })
    })();
    resultado.map_err(|erro| (erro, requisicoes.total_u8()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn oferta_paginacao(
    em: super::super::regras_formulario::PesquisarEm,
    instalacao: &Instalacao,
    url: &str,
    mime: &str,
    html: &crate::tela_html::HtmlServido,
    unidade: &str,
    termo: &str,
    pagina_emitida: u32,
    pagina_seguinte: u32,
    contagem: super::super::paginacao::Contagem,
    filtros: FiltrosDaPesquisa<'_>,
) -> Option<OfertaDePaginacao> {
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
    let submissao = submissao.guardada().ok()?;
    Some(OfertaDePaginacao {
        pagina_emitida,
        pagina_seguinte,
        inicio: pedido.inicio,
        faixa: pedido.esperada,
        total: pedido.total,
        unidade: unidade.to_owned(),
        submissao,
        selecoes: filtros
            .selecoes
            .iter()
            .map(super::super::selecoes::Selecao::guardar)
            .collect(),
        orgaos_resolvidos: filtros.orgaos_resolvidos.map(<[String]>::to_vec),
        contato_resolvido: filtros
            .contato
            .map(|c| (c.id.to_owned(), c.rotulo.to_owned())),
    })
}
