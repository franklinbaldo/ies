//! Coleta sequencial de todas as páginas de `processo buscar` e `documento buscar`.
use super::continuacao;
use super::{
    BuscaRealizada, ContatoSelecionado, PedidoDeBusca, SessaoDaBusca, abrir_pesquisa,
    pesquisar_na_tela,
};
use crate::colheita_do_controle::Colheita;
use crate::pesquisa_web::alvo::{AlvoDaPesquisa, EmProcessos};
use crate::pesquisa_web::documentos::{EmDocumentos, RespostaDeDocumentos};
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::filtros::FiltrosDaPesquisa;
use crate::pesquisa_web::paginacao::{Contagem, ErroPaginacaoDaPesquisa};
use crate::pesquisa_web::redirecionamento::UrlDeTrabalho;
use crate::pesquisa_web::resposta::{FaixaDaPesquisa, RespostaDaPesquisa};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::visao_do_controle::EnvioDoControle;

pub(crate) trait AlvoPaginavel: AlvoDaPesquisa {
    fn anexar(acumulada: &mut Self::Resposta, proxima: Self::Resposta);
}

impl AlvoPaginavel for EmProcessos {
    fn anexar(acumulada: &mut RespostaDaPesquisa, proxima: RespostaDaPesquisa) {
        if let (RespostaDaPesquisa::Lista(acc), RespostaDaPesquisa::Lista(prox)) =
            (acumulada, proxima)
        {
            acc.processos.extend(prox.processos);
            acc.linhas_ausentes_da_faixa = acc
                .linhas_ausentes_da_faixa
                .saturating_add(prox.linhas_ausentes_da_faixa);
            acc.faixa.fim = prox.faixa.fim;
        }
    }
}

impl AlvoPaginavel for EmDocumentos {
    fn anexar(acumulada: &mut RespostaDeDocumentos, proxima: RespostaDeDocumentos) {
        if let (RespostaDeDocumentos::Lista(acc), RespostaDeDocumentos::Lista(prox)) =
            (acumulada, proxima)
        {
            acc.documentos.extend(prox.documentos);
            acc.linhas_ausentes_da_faixa = acc
                .linhas_ausentes_da_faixa
                .saturating_add(prox.linhas_ausentes_da_faixa);
            acc.faixa.fim = prox.faixa.fim;
        }
    }
}

#[derive(Debug)]
pub(crate) struct BuscaTodasRealizada<R = RespostaDaPesquisa> {
    pub(crate) unidade: String,
    pub(crate) resposta: R,
    pub(crate) contato_resolvido: Option<(String, String)>,
    pub(crate) contato_avancado: Option<ContatoSelecionado>,
    pub(crate) requisicoes: usize,
    pub(crate) trabalho: Option<UrlDeTrabalho>,
}

impl<R> BuscaTodasRealizada<R> {
    fn da_unica(busca: BuscaRealizada<R>, requisicoes: usize) -> Self {
        Self {
            unidade: busca.unidade,
            resposta: busca.resposta,
            contato_resolvido: busca.contato_resolvido,
            contato_avancado: busca.contato_avancado,
            requisicoes,
            trabalho: busca.trabalho,
        }
    }
}

pub(crate) fn buscar_todas<A: AlvoPaginavel, V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    pedido: &PedidoDeBusca<'_>,
    filtros: FiltrosDaPesquisa<'_>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<BuscaTodasRealizada<A::Resposta>, ErroBuscaDeProcesso> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let aberta = abrir_pesquisa(sessao, pedido.unidade, colheita, &mut requisicoes, envio)?;
    let pedido_inicial = PedidoDeBusca {
        termo: pedido.termo,
        pagina: None,
        unidade: pedido.unidade,
    };
    let mut acumulada = pesquisar_na_tela::<A, V>(
        &aberta,
        sessao.cookie,
        &pedido_inicial,
        filtros,
        colheita,
        &mut requisicoes,
        envio,
        true,
    )?;
    let total = match A::contagem(&acumulada.resposta) {
        Contagem::SemResultado | Contagem::Unico => {
            return Ok(BuscaTodasRealizada::da_unica(
                acumulada,
                requisicoes.total(),
            ));
        }
        Contagem::Lista { faixa, total } => {
            if faixa.inicio != 1 || faixa.fim > total {
                return Err(ErroBuscaDeProcesso::Paginacao(
                    ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada,
                ));
            }
            if faixa.fim == total {
                return Ok(BuscaTodasRealizada::da_unica(
                    acumulada,
                    requisicoes.total(),
                ));
            }
            let tamanho = faixa.fim - faixa.inicio + 1;
            let paginas = u32::try_from(total.div_ceil(tamanho)).map_err(|_| {
                ErroBuscaDeProcesso::Paginacao(
                    ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada,
                )
            })?;
            let mut oferta_atual = acumulada.oferta_paginacao.take();
            for pagina_esperada in 2..=paginas {
                let oferta = oferta_atual.take().ok_or(ErroBuscaDeProcesso::Paginacao(
                    ErroPaginacaoDaPesquisa::PaginadorDaPesquisaNaoPublicado,
                ))?;
                let pedido_pagina = PedidoDeBusca {
                    termo: pedido.termo,
                    pagina: Some(pagina_esperada),
                    unidade: Some(&acumulada.unidade),
                };
                let proxima = continuacao::avancar_oferta::<A, V>(
                    sessao,
                    &pedido_pagina,
                    filtros,
                    &oferta,
                    colheita,
                    envio,
                    &mut requisicoes,
                    pagina_esperada < paginas,
                )?;
                oferta_atual = proxima.oferta_paginacao;
                A::anexar(&mut acumulada.resposta, proxima.resposta);
            }
            total
        }
    };
    match A::contagem(&acumulada.resposta) {
        Contagem::Lista {
            faixa: FaixaDaPesquisa { inicio: 1, fim },
            total: total_final,
        } if fim == total && total_final == total => Ok(BuscaTodasRealizada::da_unica(
            acumulada,
            requisicoes.total(),
        )),
        _ => Err(ErroBuscaDeProcesso::Paginacao(
            ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Roteiro, controle_com_menu, cookie, ok};
    use super::*;
    use crate::pesquisa_web::tests_fixtures::{
        ORIGEM, localizacao, resultado, resultado_numa_pagina, sem_resultado, tela_de_pesquisa,
        url_controle, url_da_tela, url_do_envio,
    };
    use crate::transporte::sessao::CookieDaSessao;

    fn executar(
        respostas: Vec<(i32, String, Option<String>)>,
    ) -> (
        Result<BuscaTodasRealizada<RespostaDaPesquisa>, ErroBuscaDeProcesso>,
        Vec<super::super::tests::Pedido>,
    ) {
        let (_pasta, arquivo) = cookie();
        let url = url_controle();
        let sessao = SessaoDaBusca {
            url_do_controle: &url,
            origem: ORIGEM,
            cookie: &CookieDaSessao::ler(&arquivo),
            controle_do_relogin: None,
        };
        let pedido = PedidoDeBusca {
            termo: "00001",
            pagina: None,
            unidade: None,
        };
        let mut roteiro = Roteiro::novo(respostas);
        let colheita = Colheita::nenhuma();
        let res = buscar_todas::<EmProcessos, _>(
            &sessao,
            &pedido,
            FiltrosDaPesquisa::default(),
            &colheita,
            &mut roteiro,
        );
        (res, roteiro.pedidos)
    }

    #[test]
    fn sem_resultado_unico_e_uma_pagina_terminam_sem_paginar() {
        let (sem, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(sem_resultado("00001")),
        ]);
        let sem = sem.unwrap();
        assert_eq!(sem.requisicoes, 3);
        assert_eq!(pedidos.len(), 3);
        assert!(matches!(sem.resposta, RespostaDaPesquisa::SemResultado));

        let (unico, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            (302, String::new(), Some(localizacao("99"))),
        ]);
        let unico = unico.unwrap();
        assert_eq!(unico.requisicoes, 3);
        assert_eq!(pedidos.len(), 3);
        assert!(unico.trabalho.is_some());

        let (uma, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_numa_pagina("00001", 3, "3 resultados")),
        ]);
        let uma = uma.unwrap();
        assert_eq!(uma.requisicoes, 3);
        assert_eq!(pedidos.len(), 3);
        let RespostaDaPesquisa::Lista(lista) = uma.resposta else {
            panic!("esperava lista");
        };
        assert_eq!(lista.total_declarado, 3);
        assert_eq!(lista.processos.len(), 3);
        assert_eq!(lista.faixa, FaixaDaPesquisa { inicio: 1, fim: 3 });
    }

    #[test]
    fn multiplas_paginas_agrega_itens_e_confere_faixa() {
        let p1 = resultado("00001", 1, 10, "23");
        let p2 = resultado("00001", 11, 20, "23");
        let p3 = resultado("00001", 21, 23, "23");
        let (res, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(p1),
            ok(p2),
            ok(p3),
        ]);
        let busca = res.unwrap();
        assert_eq!(busca.requisicoes, 5);
        assert_eq!(pedidos.len(), 5);
        assert_eq!(pedidos[0].url, url_controle());
        assert_eq!(pedidos[1].url, url_da_tela());
        assert_eq!(pedidos[2].url, url_do_envio());
        assert!(
            pedidos[3]
                .corpo
                .as_deref()
                .unwrap()
                .contains("hdnInicio=10")
        );
        assert!(
            pedidos[4]
                .corpo
                .as_deref()
                .unwrap()
                .contains("hdnInicio=20")
        );
        let RespostaDaPesquisa::Lista(lista) = busca.resposta else {
            panic!("esperava lista");
        };
        assert_eq!(lista.total_declarado, 23);
        assert_eq!(lista.faixa, FaixaDaPesquisa { inicio: 1, fim: 23 });
        assert_eq!(lista.processos.len(), 23);
    }

    #[test]
    fn recusa_paginador_ausente_total_alterado_ou_faixa_divergente() {
        let p1_sem_regra =
            resultado("00001", 1, 10, "23").replace("function navegar", "function x");
        let (err_regra, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(p1_sem_regra),
        ]);
        assert!(matches!(
            err_regra,
            Err(ErroBuscaDeProcesso::Paginacao(
                ErroPaginacaoDaPesquisa::PaginadorDaPesquisaNaoPublicado
            ))
        ));
        assert_eq!(pedidos.len(), 3);

        let (err_total, pedidos) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado("00001", 1, 10, "23")),
            ok(resultado("00001", 11, 20, "24")),
        ]);
        assert!(matches!(
            err_total,
            Err(ErroBuscaDeProcesso::Paginacao(
                ErroPaginacaoDaPesquisa::TotalDaPesquisaAlteradoAposPaginar
            ))
        ));
        assert_eq!(pedidos.len(), 4);

        let (err_faixa, _) = executar(vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado("00001", 1, 10, "23")),
            ok(resultado("00001", 1, 10, "23")),
        ]);
        assert!(matches!(
            err_faixa,
            Err(ErroBuscaDeProcesso::Paginacao(
                ErroPaginacaoDaPesquisa::FaixaDaPesquisaDiferenteDaPaginaSolicitada
            ))
        ));
    }
}
