//! Leitura integral e resolução multi-página de grupos de envio.
use super::{ErroGrupo, Linha, conferir_unidade_publicada, ler_pagina};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda};
use crate::paginacao_infra_lista::{PedidoPaginacao, ler_todas};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};

const PEDIDO: PedidoPaginacao = PedidoPaginacao {
    acao: AcaoDoSei::GrupoUnidadeListar,
    formulario: "frmGrupoUnidadeLista",
};

pub(super) struct CatalogoCompleto {
    pub(super) legenda: Legenda,
    pub(super) linhas: Vec<Linha>,
    pub(super) faixa_observada: Option<Faixa>,
    pub(super) paginas: Vec<TelaAtual>,
    pub(super) pagina_do_item: Vec<usize>,
}

pub(super) fn ler_catalogo_completo<V: EnvioDoControle>(
    instalacao: &Instalacao,
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    tela: TelaAtual,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<CatalogoCompleto> {
    conferir_unidade_publicada(&tela.html, unidade)?;
    let (legenda, linhas) = ler_pagina(&tela.html)?;
    let completa = ler_todas(
        PEDIDO,
        instalacao,
        sessao.cookie(),
        unidade,
        tela,
        legenda,
        linhas,
        |html| Ok(ler_pagina(html)?),
        |linha| linha.item.id.as_str(),
        envio,
    )?;
    for (idx, linha) in completa.itens.iter().enumerate() {
        let pagina = &completa.paginas[completa.pagina_do_item[idx]];
        super::consulta_direta::colher_ofertas(
            std::slice::from_ref(linha),
            &pagina.url,
            sessao.origem(),
            colheita,
        );
    }
    Ok(CatalogoCompleto {
        legenda,
        linhas: completa.itens,
        faixa_observada: completa.faixa_observada,
        paginas: completa.paginas,
        pagina_do_item: completa.pagina_do_item,
    })
}

pub(super) fn ids_e_pagina<V: EnvioDoControle>(
    instalacao: &Instalacao,
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    tela: TelaAtual,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(Vec<String>, Vec<Linha>, TelaAtual)> {
    conferir_unidade_publicada(&tela.html, unidade)?;
    let (legenda, linhas_pagina) = ler_pagina(&tela.html)?;
    if linhas_pagina.len() == legenda.total {
        let mut ids: Vec<_> = linhas_pagina.iter().map(|l| l.item.id.clone()).collect();
        ids.sort_unstable();
        return Ok((ids, linhas_pagina, tela));
    }
    let mut completo = ler_catalogo_completo(instalacao, sessao, unidade, tela, colheita, envio)?;
    let pos = completo
        .linhas
        .iter()
        .position(|l| l.item.id == id)
        .ok_or(ErroGrupo::GrupoNaoEncontradoNaPagina)?;
    let pagina_idx = completo.pagina_do_item[pos];
    let pagina = completo.paginas.swap_remove(pagina_idx);
    let mut ids: Vec<_> = completo.linhas.iter().map(|l| l.item.id.clone()).collect();
    ids.sort_unstable();
    Ok((ids, completo.linhas, pagina))
}

pub(super) fn localizar_na_lista<V: EnvioDoControle>(
    instalacao: &Instalacao,
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    tela: TelaAtual,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(TelaAtual, Vec<Linha>, usize)> {
    conferir_unidade_publicada(&tela.html, unidade)?;
    let (legenda, linhas) = ler_pagina(&tela.html)?;
    super::consulta_direta::colher_ofertas(&linhas, &tela.url, sessao.origem(), colheita);
    if let Some(pos) = linhas.iter().position(|l| l.item.id == id) {
        return Ok((tela, linhas, pos));
    }
    if legenda.total == linhas.len() {
        return Err(ErroGrupo::GrupoNaoEncontradoNaPagina.into());
    }
    let mut completo = ler_catalogo_completo(instalacao, sessao, unidade, tela, colheita, envio)?;
    let Some(idx) = completo.linhas.iter().position(|l| l.item.id == id) else {
        return Err(ErroGrupo::GrupoNaoEncontradoNaPagina.into());
    };
    let pagina_idx = completo.pagina_do_item[idx];
    let pagina = completo.paginas.swap_remove(pagina_idx);
    let (_, linhas_da_pagina) = ler_pagina(&pagina.html)?;
    let pos_na_pagina = linhas_da_pagina
        .iter()
        .position(|l| l.item.id == id)
        .ok_or(ErroGrupo::GrupoNaoEncontradoNaPagina)?;
    Ok((pagina, linhas_da_pagina, pos_na_pagina))
}

pub(super) fn listar_todas_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(crate::transporte::envio_post::TelaDoControle),
) -> anyhow::Result<(String, Legenda, Vec<Linha>)> {
    let (unidade, instalacao, tela) = super::abrir_lista_com_controle(
        sessao,
        unidade_esperada,
        colheita,
        envio,
        receber_controle,
    )?;
    let completo = ler_catalogo_completo(&instalacao, sessao, &unidade, tela, colheita, envio)?;
    let legenda = Legenda {
        total: completo.legenda.total,
        faixa: completo.faixa_observada,
    };
    Ok((unidade, legenda, completo.linhas))
}

/// Consulta tipada pelo link publicado no catálogo (inclusive além da primeira página).
pub(crate) fn obter_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(crate::transporte::envio_post::TelaDoControle),
) -> anyhow::Result<(String, super::Grupo)> {
    if let Some(resultado) =
        super::consulta_direta::tentar_obter(sessao, unidade_esperada, id, colheita, envio)?
    {
        return Ok(resultado);
    }
    let (unidade, instalacao, tela) = super::abrir_lista_com_controle(
        sessao,
        unidade_esperada,
        colheita,
        envio,
        receber_controle,
    )?;
    let (pagina, linhas, pos) =
        localizar_na_lista(&instalacao, sessao, &unidade, tela, id, colheita, envio)?;
    let grupo = obter_da_lista(sessao, &unidade, &pagina.url, &linhas[pos..=pos], id, envio)?;
    Ok((unidade, grupo))
}

pub(super) fn obter_da_lista<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    url: &str,
    linhas: &[Linha],
    id: &str,
    envio: &mut V,
) -> anyhow::Result<super::Grupo> {
    let linha = linhas
        .iter()
        .find(|l| l.item.id == id)
        .ok_or(ErroGrupo::GrupoNaoEncontradoNaPagina)?;
    let consulta = super::consulta_da_linha(linha, url, sessao.origem())?;
    let cookie = sessao.cookie().valor()?;
    let html = crate::transporte::decodificar_resposta(envio.get(&consulta, cookie)?)?;
    conferir_unidade_publicada(&html, unidade)?;
    Ok(super::ler_grupo(&html, id)?)
}

#[cfg(test)]
mod tests {
    use super::super::{Acao, ErroGrupo, ler_via};
    use crate::colheita_do_controle::Colheita;
    use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
    use crate::transporte::sessao::ReferenciasDaSessao;
    use crate::transporte::{FalhaTransporte, RespostaWeb};
    use crate::visao_do_controle::EnvioDoControle;
    use std::collections::VecDeque;
    use std::io::Cursor;

    const ORIGEM: &str = "https://sei.exemplo.gov.br/sei";
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    struct Envio {
        respostas: VecDeque<String>,
        registro: Vec<&'static str>,
    }

    impl Envio {
        fn proxima(&mut self) -> RespostaWeb<Cursor<Vec<u8>>> {
            let corpo = self.respostas.pop_front().expect("requisição inesperada");
            crate::transporte::testes_http::resposta(
                200,
                "text/html; charset=utf-8",
                corpo.into_bytes(),
                None,
            )
        }
    }

    impl EnvioDoControle for Envio {
        type Corpo = Cursor<Vec<u8>>;

        fn get(&mut self, _: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
            self.registro.push("GET");
            Ok(self.proxima())
        }

        fn post(
            &mut self,
            submissao: SubmissaoDerivada,
            _: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            assert!(submissao.url().contains("acao=grupo_unidade_listar"));
            self.registro.push("POST");
            Ok(RespostaDoPost {
                resposta: self.proxima(),
                localizacao: None,
            })
        }
    }

    fn controle() -> String {
        format!(
            "<html><body><a id='lnkInfraUnidade' href='#'>U-A</a>\
             <a href='controlador.php?acao=grupo_unidade_listar&amp;infra_hash={HASH}'>Grupos</a>\
             <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
             <table id='tblProcessosGerados'><caption>0 registros:</caption></table></body></html>"
        )
    }

    fn pagina_lista(indice: usize, itens: &[(usize, &str)]) -> String {
        let inicio = indice * 2 + 1;
        let fim = inicio + itens.len() - 1;
        let linhas: String = itens
            .iter()
            .map(|(id, nome)| {
                format!(
                    "<tr><td><input type='checkbox' value='{id}'></td>\
                     <td>{nome}</td><td>D{id}</td>\
                     <td><a href='controlador.php?acao=grupo_unidade_consultar&amp;id_grupo_unidade={id}&amp;infra_hash={HASH}'>C</a></td></tr>"
                )
            })
            .collect();
        let sel0 = if indice == 0 { " selected" } else { "" };
        let sel1 = if indice == 1 { " selected" } else { "" };
        format!(
            "<html><body><a id='lnkInfraUnidade'>U-A</a>\
             <form id='frmGrupoUnidadeLista' method='post' action='controlador.php?acao=grupo_unidade_listar&amp;infra_hash={HASH}'>\
             <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>\
             <select id='selInfraPaginacaoSuperior' name='selInfraPaginacaoSuperior' onchange=\"infraAcaoPaginar('=',this.value,'Infra',null);\">\
             <option value='0'{sel0}>1</option><option value='1'{sel1}>2</option></select>\
             <table><caption>Grupos de Envio (3 registros - {inicio} a {fim}):</caption>\
             <tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>{linhas}</table>\
             </form></body></html>"
        )
    }

    fn com_sessao(nome: &str, corpo: impl FnOnce(&ReferenciasDaSessao)) {
        let pasta =
            std::env::temp_dir().join(format!("ies-grupo-todas-{nome}-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let url = pasta.join("url");
        let origem = pasta.join("origem");
        let cookie = pasta.join("cookie");
        for (arquivo, valor) in [
            (
                &url,
                format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
            ),
            (&origem, ORIGEM.to_owned()),
            (&cookie, "PHPSESSID=SINTETICO".to_owned()),
        ] {
            std::fs::write(arquivo, valor).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(arquivo, std::fs::Permissions::from_mode(0o600)).unwrap();
            }
        }
        let sessao = ReferenciasDaSessao::ler(&url, &origem, &cookie).unwrap();
        let _ = std::fs::remove_dir_all(&pasta);
        corpo(&sessao);
    }

    #[test]
    fn listar_todas_percorre_paginas_e_restaura_inicial() {
        com_sessao("listar", |sessao| {
            let mut envio = Envio {
                respostas: [
                    controle(),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                    pagina_lista(1, &[(3, "Gama")]),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                ]
                .into(),
                registro: Vec::new(),
            };
            let saida = ler_via(
                sessao,
                None,
                &Acao::Listar {
                    pagina: None,
                    todas: true,
                },
                &Colheita::nenhuma(),
                &mut envio,
            )
            .unwrap();
            assert_eq!(envio.registro, ["GET", "GET", "POST", "POST"]);
            assert_eq!(saida["total_declarado"], 3);
            assert_eq!(
                saida["faixa_observada"],
                serde_json::json!({"inicio": 1, "fim": 3})
            );
            let ids: Vec<_> = saida["itens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["id"].as_str().unwrap())
                .collect();
            assert_eq!(ids, ["1", "2", "3"]);
        });
    }

    #[test]
    fn obter_encontra_grupo_na_segunda_pagina() {
        com_sessao("obter", |sessao| {
            let detalhe = "<html><body><a id='lnkInfraUnidade'>U-A</a>\
                <form id='frmGrupoCadastro'>\
                <input name='hdnIdGrupoUnidade' value='3'>\
                <input name='txtNome' value='Gama'>\
                <textarea name='txaDescricao'>D3</textarea>\
                <input name='hdnUnidades' value=''>\
                <select name='selUnidades' multiple><option value='9'>U9</option></select>\
                </form></body></html>"
                .into();
            let mut envio = Envio {
                respostas: [
                    controle(),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                    pagina_lista(1, &[(3, "Gama")]),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                    detalhe,
                ]
                .into(),
                registro: Vec::new(),
            };
            let saida = ler_via(
                sessao,
                None,
                &Acao::Obter { id: "3".into() },
                &Colheita::nenhuma(),
                &mut envio,
            )
            .unwrap();
            assert_eq!(saida["grupo"]["nome"], "Gama");
            assert_eq!(envio.registro, ["GET", "GET", "POST", "POST", "GET"]);
        });
    }

    #[test]
    fn obter_ausente_apos_varredura_completa_devolve_erro_tipado() {
        com_sessao("ausente", |sessao| {
            let mut envio = Envio {
                respostas: [
                    controle(),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                    pagina_lista(1, &[(3, "Gama")]),
                    pagina_lista(0, &[(1, "Alfa"), (2, "Beta")]),
                ]
                .into(),
                registro: Vec::new(),
            };
            let err = ler_via(
                sessao,
                None,
                &Acao::Obter { id: "99".into() },
                &Colheita::nenhuma(),
                &mut envio,
            )
            .unwrap_err();
            assert_eq!(
                err.downcast_ref::<ErroGrupo>(),
                Some(&ErroGrupo::GrupoNaoEncontradoNaPagina)
            );
        });
    }
}
