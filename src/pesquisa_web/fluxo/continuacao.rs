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
            Err((erro, _)) if erro.sessao_encerrada() => return Err(erro),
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
    let mut requisicoes = ContagemDeRequisicoes::default();
    avancar_oferta::<A, V>(
        sessao,
        pedido,
        filtros,
        oferta,
        colheita,
        envio,
        &mut requisicoes,
        false,
    )
    .map_err(|erro| (erro, requisicoes.total_u8()))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn avancar_oferta<A: AlvoDaPesquisa, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    oferta: &OfertaDePaginacao,
    colheita: &Colheita<'_>,
    envio: &mut V,
    requisicoes: &mut ContagemDeRequisicoes,
    exigir_proxima_oferta: bool,
) -> Result<BuscaRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let instalacao = Instalacao::interpretar(sessao.origem)
        .ok_or(ErroBuscaDeProcesso::ContinuacaoDeOutraInstalacao)?;
    if !oferta.cursor_coerente()
        || oferta.pagina_seguinte != pedido.pagina.unwrap_or(1)
        || filtros.contato_pedido.is_some() != oferta.contato_resolvido.is_some()
        || pedido
            .unidade
            .is_some_and(|u| u.split_whitespace().collect::<Vec<_>>().join(" ") != oferta.unidade)
    {
        return Err(ErroBuscaDeProcesso::Paginacao(
            ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada,
        ));
    }
    let submissao = oferta
        .submissao
        .restaurar_paginacao(
            &super::super::paginacao::PAGINAR_PESQUISA_DE_PROTOCOLO,
            &instalacao,
            oferta.inicio,
        )
        .map_err(|erro| ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Submissao(erro)))?;
    let selecoes: Vec<_> = oferta
        .selecoes
        .iter()
        .map(|selecao| {
            selecao.restaurar().ok_or(ErroBuscaDeProcesso::Pesquisa(
                ErroPesquisaProtocolo::Submissao(
                    crate::formulario_web::ErroSubmissaoFormulario::FormularioAusenteNaTela,
                ),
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
    let (enviada, resultado) = enviar(sessao.cookie, envio, requisicoes, submissao)?;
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
    let pagina_seguinte = proxima_pagina_oferecida(contagem, Some(&html), oferta.pagina_seguinte);
    let oferta_paginacao = match pagina_seguinte {
        Some(seguinte) if exigir_proxima_oferta => oferta_paginacao_result(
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
        )?,
        Some(seguinte) => oferta_paginacao(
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
        ),
        None => None,
    };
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
}

#[allow(clippy::too_many_arguments)]
pub(super) fn oferta_paginacao_result(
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
) -> Result<Option<OfertaDePaginacao>, ErroBuscaDeProcesso> {
    let Some(pedido) = planejar_pagina_seguinte(contagem, html, pagina_emitida, pagina_seguinte)
        .map_err(ErroBuscaDeProcesso::Paginacao)?
    else {
        return Ok(None);
    };
    let Some(codificacao) = codificacao_da_tela(mime) else {
        return Ok(None);
    };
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
    )?;
    let submissao = submissao
        .guardada()
        .map_err(|erro| ErroBuscaDeProcesso::Pesquisa(ErroPesquisaProtocolo::Submissao(erro)))?;
    Ok(Some(OfertaDePaginacao {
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
    }))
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
    oferta_paginacao_result(
        em,
        instalacao,
        url,
        mime,
        html,
        unidade,
        termo,
        pagina_emitida,
        pagina_seguinte,
        contagem,
        filtros,
    )
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Roteiro, controle_com_menu, cookie, ok};
    use super::*;
    use crate::configuracao::ArquivosDeAcesso;
    use crate::formulario_web::RespostaDoPost;
    use crate::indice_local::{IndiceLocal, unidade_dos_links};
    use crate::pesquisa_web::continuacao::{Opcoes, PesquisarEm};
    use crate::pesquisa_web::tests_fixtures::{
        ORIGEM, UNIDADE, resultado, tela_de_pesquisa, url_controle,
    };
    use clap::Parser as _;

    #[derive(clap::Parser)]
    struct Wrapper {
        termo: Option<String>,
        #[command(flatten)]
        opcoes: Opcoes,
    }

    struct StubExpirado {
        posts: usize,
    }

    impl EnvioDoControle for StubExpirado {
        type Corpo = std::io::Cursor<Vec<u8>>;

        fn post(
            &mut self,
            _submissao: SubmissaoDerivada,
            _cookie: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            self.posts += 1;
            Err(FalhaTransporte::PaginaDeLoginRecebidaNoControle)
        }

        fn get(
            &mut self,
            _url: &str,
            _cookie: &str,
        ) -> Result<crate::transporte::RespostaWeb<Self::Corpo>, FalhaTransporte> {
            panic!("não deve fazer fallback");
        }
    }

    #[test]
    fn sessao_encerrada_na_oferta_aborta_sem_refazer_pesquisa_completa() {
        let (_pasta, arquivo_cookie) = cookie();
        let pasta = arquivo_cookie.parent().unwrap().to_path_buf();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let url = url_controle();
        let arquivos = ArquivosDeAcesso {
            url_controle: pasta.join("url-controle"),
            cookie: arquivo_cookie,
            origem: pasta.join("origem"),
        };
        std::fs::write(&arquivos.origem, format!("{ORIGEM}\n")).unwrap();
        std::fs::write(&arquivos.url_controle, format!("{url}\n")).unwrap();

        let indice = IndiceLocal::em(pasta.join("indice").join("ies.sqlite3"));
        let cookie_lido = CookieDaSessao::ler(&arquivos.cookie);
        let geracao = crate::sessao_login::geracao_do_par("PHPSESSID=SINTETICO", &url);
        let unidade_id = unidade_dos_links(&url).ok();
        let sessao = SessaoDaBusca {
            url_do_controle: &url,
            origem: ORIGEM,
            cookie: &cookie_lido,
            controle_do_relogin: None,
        };
        let pedido_p1 = PedidoDeBusca {
            termo: "00001",
            pagina: None,
            unidade: None,
        };
        let mut roteiro_p1 = Roteiro::novo(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado("", 1, 10, "20")),
        ]);
        let busca = buscar_colhendo_filtrado::<EmProcessos, _>(
            &sessao,
            &pedido_p1,
            FiltrosDaPesquisa::default(),
            &Colheita::nenhuma(),
            &mut roteiro_p1,
        )
        .unwrap();
        let proxima = Wrapper::try_parse_from(["ies"])
            .unwrap()
            .opcoes
            .preparar(&arquivos, &indice, PesquisarEm::Processos)
            .unwrap()
            .publicar(
                &indice,
                (ORIGEM, &geracao, unidade_id.as_deref()),
                &busca,
                "00001",
                FiltrosDaPesquisa::default(),
            )
            .unwrap()
            .unwrap();
        let mut json = serde_json::json!({});
        proxima.anexar_json(&mut json);
        let id = json["continuacao"].as_str().unwrap();

        let continuacao = Wrapper::try_parse_from(["ies", "--continuar", id])
            .unwrap()
            .opcoes
            .preparar(&arquivos, &indice, PesquisarEm::Processos)
            .unwrap();
        let pedido_p2 = PedidoDeBusca {
            termo: "00001",
            pagina: Some(2),
            unidade: Some(UNIDADE),
        };
        let mut envio = StubExpirado { posts: 0 };
        let erro = buscar_continuando::<EmProcessos, _>(
            &sessao,
            &pedido_p2,
            FiltrosDaPesquisa::default(),
            &continuacao,
            &geracao,
            &Colheita::nenhuma(),
            &mut envio,
        )
        .unwrap_err();
        assert!(erro.sessao_encerrada(), "{erro:?}");
        assert_eq!(envio.posts, 1);
    }
}
