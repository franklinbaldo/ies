//! Paginação Infra compartilhada para leitura e busca multi-página de marcadores.
use super::confirmacao;
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio,
};
use crate::instalacao::Instalacao;
use crate::legenda::Legenda;
use crate::marcadores_unidade::{self, Estado, Lista, Marcador, Selecao};
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::paginacao_infra_lista::{PedidoPaginacao, ler_todas};
use crate::tela_html::HtmlServido;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};

pub(super) const OPERACAO_PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorListar,
    formulario: "frmMarcadorLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

const PEDIDO_TODAS: PedidoPaginacao = PedidoPaginacao {
    acao: AcaoDoSei::MarcadorListar,
    formulario: "frmMarcadorLista",
};

pub(super) struct CatalogoPaginado {
    pub(super) lista: Lista,
    pub(super) paginas: Vec<TelaAtual>,
    pub(super) pagina_do_item: Vec<usize>,
    pub(super) requisicoes: u8,
}

fn ler_pagina_lista(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Marcador>)> {
    let lista = confirmacao::ler_lista(html)?;
    Ok((
        Legenda {
            total: lista.total_declarado,
            faixa: lista.faixa_observada,
        },
        lista.itens,
    ))
}

fn ler_pagina_sn(html: &HtmlServido, estado: Estado) -> anyhow::Result<(Legenda, Vec<Marcador>)> {
    let selecao = confirmacao::ler_selecao_ou_vazia_sn(html, estado)?;
    Ok((
        Legenda {
            total: selecao.total_declarado,
            faixa: selecao.faixa_observada,
        },
        selecao.itens,
    ))
}

pub(super) fn ler_alcance_sn_via<V: EnvioDoControle>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    tela: TelaAtual,
    estado: Estado,
    alcance: AlcanceDaLista,
    envio: &mut V,
) -> anyhow::Result<(Selecao, u8)> {
    let inicial = confirmacao::ler_selecao_ou_vazia_sn(&tela.html, estado)?;
    if alcance == AlcanceDaLista::Padrao {
        return Ok((inicial, 0));
    }
    let legenda = Legenda {
        total: inicial.total_declarado,
        faixa: inicial.faixa_observada,
    };
    let mut contagem = ContagemDeRequisicoes::default();
    let resultado = coletar_alcance(
        &OPERACAO_PAGINAR,
        instalacao,
        cookie,
        unidade,
        alcance,
        TelaPaginavel {
            url: tela.url,
            mime: tela.mime,
            html: tela.html,
        },
        legenda,
        inicial.itens,
        |h| ler_pagina_sn(h, estado),
        |submissao, valor_cookie| {
            contagem.registrar();
            envio.post(submissao, valor_cookie)
        },
        Some(|m: &Marcador| m.id.as_str()),
    )?;
    let mut selecao = Lista {
        total_declarado: resultado.total_declarado,
        faixa_observada: resultado.faixa_observada,
        itens: resultado.itens,
    }
    .selecionar(estado);
    selecao.escopo_total = Some("vista_filtrada");
    Ok((selecao, contagem.total_u8()))
}

pub(super) fn ler_todas_lista_via<V: EnvioDoControle>(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    tela: TelaAtual,
    envio: &mut V,
) -> anyhow::Result<CatalogoPaginado> {
    let lista = confirmacao::ler_lista(&tela.html)?;
    if lista.itens.len() == lista.total_declarado {
        let n = lista.itens.len();
        return Ok(CatalogoPaginado {
            lista,
            paginas: vec![tela],
            pagina_do_item: vec![0; n],
            requisicoes: 0,
        });
    }
    let legenda = Legenda {
        total: lista.total_declarado,
        faixa: lista.faixa_observada,
    };
    let completa = ler_todas(
        PEDIDO_TODAS,
        instalacao,
        cookie,
        unidade,
        tela,
        legenda,
        lista.itens,
        ler_pagina_lista,
        |m| m.id.as_str(),
        envio,
    )?;
    Ok(CatalogoPaginado {
        lista: Lista {
            total_declarado: lista.total_declarado,
            faixa_observada: completa.faixa_observada,
            itens: completa.itens,
        },
        paginas: completa.paginas,
        pagina_do_item: completa.pagina_do_item,
        requisicoes: completa.requisicoes,
    })
}

pub(super) fn ler_alcance_sn(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    tela: TelaAtual,
    estado: Estado,
    alcance: AlcanceDaLista,
) -> anyhow::Result<(Selecao, u8)> {
    let mut envio = crate::visao_do_controle::EnvioHttps;
    ler_alcance_sn_via(
        instalacao, cookie, unidade, tela, estado, alcance, &mut envio,
    )
}

pub(super) fn ler_todas_lista(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    url: &str,
    html: HtmlServido,
    mime: &str,
) -> anyhow::Result<CatalogoPaginado> {
    let _ = marcadores_unidade::ErroCatalogo::TabelaAusenteOuAmbigua;
    let mut envio = crate::visao_do_controle::EnvioHttps;
    ler_todas_lista_via(
        instalacao,
        cookie,
        unidade,
        TelaAtual {
            url: url.to_owned(),
            mime: mime.to_owned(),
            html,
        },
        &mut envio,
    )
}

pub(super) fn localizar<'a>(
    catalogo: &'a CatalogoPaginado,
    id: &str,
) -> anyhow::Result<(&'a Marcador, &'a TelaAtual)> {
    let pos = catalogo
        .lista
        .itens
        .iter()
        .position(|m| m.id == id)
        .ok_or_else(|| anyhow::anyhow!("MarcadorAusente"))?;
    Ok((
        &catalogo.lista.itens[pos],
        &catalogo.paginas[catalogo.pagina_do_item[pos]],
    ))
}

pub(super) fn consultar_todas_oposta(
    sessao: &crate::transporte::sessao::ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    estado: Estado,
) -> anyhow::Result<(Selecao, u8)> {
    super::filtro_sn::consultar_com(
        sessao,
        instalacao,
        unidade,
        url,
        html,
        mime,
        estado,
        |_post, atual, mime_atual| {
            ler_alcance_sn(
                instalacao,
                sessao.cookie(),
                unidade,
                TelaAtual {
                    url: url.to_owned(),
                    mime: mime_atual.to_owned(),
                    html: atual,
                },
                estado,
                AlcanceDaLista::Todas,
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
    use crate::transporte::{FalhaTransporte, RespostaWeb};
    use std::collections::VecDeque;
    use std::io::Cursor;

    const ORIGEM: &str = "https://sei.exemplo.gov.br/sei";
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    struct Envio {
        respostas: VecDeque<String>,
        posts: Vec<Vec<u8>>,
    }

    impl EnvioDoControle for Envio {
        type Corpo = Cursor<Vec<u8>>;

        fn get(&mut self, _: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
            unreachable!()
        }

        fn post(
            &mut self,
            submissao: SubmissaoDerivada,
            _: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            assert!(submissao.url().contains("acao=marcador_listar"));
            self.posts.push(submissao.corpo().to_vec());
            let corpo = self.respostas.pop_front().expect("POST esperado");
            Ok(RespostaDoPost {
                resposta: crate::transporte::testes_http::resposta(
                    200,
                    "text/html; charset=utf-8",
                    corpo.into_bytes(),
                    None,
                ),
                localizacao: None,
            })
        }
    }

    fn pagina_html(indice: usize, itens: &[(&str, &str)], filtro: &str) -> String {
        let inicio = indice * 2 + 1;
        let fim = inicio + itens.len() - 1;
        let (acao, summary, legenda) = if filtro == "S" {
            (
                "Desativar Marcador",
                "Tabela de Marcadores.",
                "Lista de Marcadores",
            )
        } else {
            (
                "Reativar Marcador",
                "Tabela de Marcadores Inativos.",
                "Lista de Marcadores Inativos",
            )
        };
        let linhas: String = itens
            .iter()
            .map(|(id, nome)| {
                format!(
                    "<tr><td></td><td>{nome}</td>\
                     <td><img title=\"{acao}\"></td>\
                     <td>{id}</td><td><img title=\"Verde\"></td></tr>"
                )
            })
            .collect();
        let sel0 = if indice == 0 { " selected" } else { "" };
        let sel1 = if indice == 1 { " selected" } else { "" };
        format!(
            "<html><body><a id='lnkInfraUnidade'>U-A</a>\
             <form id='frmMarcadorLista' method='post' action='controlador.php?acao=marcador_listar&amp;infra_hash={HASH}'>\
             <input type='hidden' id='hdnMarcadoresFiltro' name='hdnMarcadoresFiltro' value='{filtro}'>\
             <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>\
             <select id='selInfraPaginacaoSuperior' name='selInfraPaginacaoSuperior' onchange=\"infraAcaoPaginar('=',this.value,'Infra',null);\">\
             <option value='0'{sel0}>1</option><option value='1'{sel1}>2</option></select>\
             <table summary=\"{summary}\">\
             <caption>{legenda} (3 registros - {inicio} a {fim}):</caption>\
             <tr><th></th><th>Nome</th><th>Ações</th><th>ID</th><th>Ícone</th></tr>{linhas}</table>\
             </form></body></html>"
        )
    }

    fn url_lista() -> String {
        format!("{ORIGEM}/controlador.php?acao=marcador_listar&infra_hash={HASH}")
    }

    #[test]
    fn ler_alcance_sn_pagina_e_todas_preserva_filtro_e_itens() {
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let cookie = CookieDaSessao::sintetico("SEISESSAO=abc");
        let mut envio = Envio {
            respostas: [pagina_html(1, &[("103", "Tres")], "N")].into(),
            posts: Vec::new(),
        };
        let p2 = HtmlServido::de_teste(&pagina_html(0, &[("101", "Um"), ("102", "Dois")], "N"));
        let (sel, reqs) = ler_alcance_sn_via(
            &instalacao,
            &cookie,
            "U-A",
            TelaAtual {
                url: url_lista(),
                mime: "text/html; charset=utf-8".into(),
                html: p2,
            },
            Estado::Inativo,
            AlcanceDaLista::Pagina(2),
            &mut envio,
        )
        .unwrap();
        assert_eq!(reqs, 1);
        assert_eq!(
            sel.itens.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
            ["103"]
        );
        assert_eq!(sel.estado, Estado::Inativo);

        let mut envio_todas = Envio {
            respostas: [
                pagina_html(1, &[("103", "Tres")], "S"),
                pagina_html(0, &[("101", "Um"), ("102", "Dois")], "S"),
            ]
            .into(),
            posts: Vec::new(),
        };
        let p1 = HtmlServido::de_teste(&pagina_html(0, &[("101", "Um"), ("102", "Dois")], "S"));
        let (todas, reqs_todas) = ler_alcance_sn_via(
            &instalacao,
            &cookie,
            "U-A",
            TelaAtual {
                url: url_lista(),
                mime: "text/html; charset=utf-8".into(),
                html: p1,
            },
            Estado::Ativo,
            AlcanceDaLista::Todas,
            &mut envio_todas,
        )
        .unwrap();
        assert_eq!(reqs_todas, 2);
        assert_eq!(todas.total_declarado, 3);
        assert_eq!(
            todas
                .itens
                .iter()
                .map(|m| m.id.as_str())
                .collect::<Vec<_>>(),
            ["101", "102", "103"]
        );
    }

    #[test]
    fn ler_todas_lista_devolve_pagina_de_cada_marcador() {
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let cookie = CookieDaSessao::sintetico("SEISESSAO=abc");
        let mut envio = Envio {
            respostas: [
                pagina_html(1, &[("103", "Tres")], "S"),
                pagina_html(0, &[("101", "Um"), ("102", "Dois")], "S"),
            ]
            .into(),
            posts: Vec::new(),
        };
        let cat = ler_todas_lista_via(
            &instalacao,
            &cookie,
            "U-A",
            TelaAtual {
                url: url_lista(),
                mime: "text/html; charset=utf-8".into(),
                html: HtmlServido::de_teste(&pagina_html(
                    0,
                    &[("101", "Um"), ("102", "Dois")],
                    "S",
                )),
            },
            &mut envio,
        )
        .unwrap();
        assert_eq!(cat.lista.itens.len(), 3);
        assert_eq!(cat.pagina_do_item, [0, 0, 1]);
        assert_eq!(cat.paginas.len(), 2);
    }
}
