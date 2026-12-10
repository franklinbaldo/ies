use super::super::link_da_pesquisa::link_da_pesquisa;
use super::{
    Colheita, ContagemDeRequisicoes, EnvioDoControle, ErroBuscaDeProcesso, SessaoDaBusca,
    TelaAtual, conferir_unidade_do_controle, ler_controle_com_contagem, obter_tela,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::controle_contexto::unidade_html;
use crate::formulario_web::localizar_formulario;
use crate::indice_local::unidade_dos_links;
use crate::instalacao::Instalacao;
use crate::transporte::FalhaTransporte;

pub(crate) struct PesquisaAberta {
    pub(crate) instalacao: Instalacao,
    pub(crate) tela: TelaAtual,
    pub(crate) unidade: String,
}

pub(super) fn abrir_pesquisa<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<PesquisaAberta, ErroBuscaDeProcesso> {
    let antes = requisicoes.total();
    let aberta = if let Some(aberta) = tentar_link_guardado(
        sessao,
        unidade_pedida,
        colheita,
        |_| true,
        requisicoes,
        envio,
    )? {
        aberta
    } else {
        let oferta_do_relogin = sessao
            .controle_do_relogin
            .filter(|_| requisicoes.total() == antes)
            .and_then(|tela| {
                let unidade = conferir_unidade_do_controle(tela, unidade_pedida).ok()?;
                let url = link_da_pesquisa(&tela.instalacao, &tela.url, &tela.html).ok()?;
                if unidade_dos_links(&url).ok()?
                    != unidade_dos_links(sessao.url_do_controle).ok()?
                {
                    return None;
                }
                Some((tela, unidade, url))
            });
        let controle_fresco;
        let (controle, unidade, url) = match oferta_do_relogin {
            Some(oferta) => oferta,
            None => {
                controle_fresco =
                    ler_controle_com_contagem(sessao, unidade_pedida, requisicoes, envio)?;
                let tela = &controle_fresco.tela;
                let url = link_da_pesquisa(&tela.instalacao, &tela.url, &tela.html)?;
                (tela, controle_fresco.unidade, url)
            }
        };
        colheita.colher(&controle.html, Some(&controle.mime));
        let instalacao = &controle.instalacao;
        let tela = obter_tela(instalacao, sessao.cookie, &url, requisicoes, envio)?;
        PesquisaAberta {
            instalacao: instalacao.clone(),
            tela,
            unidade,
        }
    };
    crate::pesquisas_salvas::colher_seletor_da_pesquisa(
        &aberta.instalacao,
        &aberta.tela.url,
        &aberta.tela.html,
        &aberta.unidade,
        colheita,
    );
    Ok(aberta)
}

pub(crate) fn tentar_link_guardado<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    conferir_contexto: impl FnOnce(&str) -> bool,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<Option<PesquisaAberta>, FalhaTransporte> {
    let acao = AcaoDoSei::ProtocoloPesquisar;
    let Some(url) = colheita.link(acao, "") else {
        return Ok(None);
    };
    let (Ok(unidade_do_link), Ok(unidade_da_sessao)) = (
        unidade_dos_links(&url),
        unidade_dos_links(sessao.url_do_controle),
    ) else {
        return Ok(None);
    };
    if unidade_do_link != unidade_da_sessao || !conferir_contexto(&url) {
        return Ok(None);
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let tela = match obter_tela(&instalacao, sessao.cookie, &url, requisicoes, envio) {
        Ok(tela) => tela,
        Err(erro) => {
            let status = erro.status_http().map(|recusa| recusa.status);
            if matches!(status, Some(404 | 410)) {
                colheita.esquecer_link_lido(acao, "", &url);
                return Ok(None);
            }
            if erro.sessao_encerrada() || status == Some(302) {
                colheita.esquecer_link_lido(acao, "", &url);
            }
            return Err(erro);
        }
    };
    let unidade = {
        let dom = crate::tela_html::arvore(&tela.html);
        let solicitada =
            unidade_pedida.map(|pedida| pedida.split_whitespace().collect::<Vec<_>>().join(" "));
        unidade_html(&dom)
            .ok()
            .flatten()
            .filter(|unidade| solicitada.as_ref().is_none_or(|pedida| pedida == unidade))
            .filter(|_| localizar_formulario(&dom, "frmPesquisaProtocolo").is_ok())
    };
    let Some(unidade) = unidade else {
        colheita.esquecer_link_lido(acao, "", &url);
        return Ok(None);
    };
    Ok(Some(PesquisaAberta {
        instalacao,
        tela,
        unidade,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indice_local::IndiceLocal;
    use crate::pesquisa_web::fluxo::tests::{Roteiro, controle_com_menu, cookie, get, ok};
    use crate::pesquisa_web::tests_fixtures::{
        ORIGEM, UNIDADE, tela_de_pesquisa, url_controle, url_da_tela,
    };
    use crate::tela_html::HtmlServido;
    use crate::transporte::sessao::CookieDaSessao;

    #[test]
    fn link_guardado_confere_tela_e_reconhece_sessao_encerrada() {
        let (_pasta, arquivo) = cookie();
        let indice = IndiceLocal::em(arquivo.with_file_name("indice").join("ies.sqlite3"));
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        let url = url_controle();
        let sessao = SessaoDaBusca {
            url_do_controle: &url,
            origem: ORIGEM,
            cookie: &CookieDaSessao::ler(&arquivo),
            controle_do_relogin: None,
        };
        let colheita =
            Colheita::do_cookie(&indice, &instalacao, sessao.cookie.valor().unwrap(), &url);
        let controle = controle_com_menu();
        for desatualizada in [
            (404, String::new(), None),
            ok(tela_de_pesquisa().replace(UNIDADE, "OUTRA UNIDADE")),
        ] {
            colheita.colher(&HtmlServido::de_teste(&controle), None);
            let mut rede = Roteiro::novo(vec![
                desatualizada,
                ok(controle.clone()),
                ok(tela_de_pesquisa()),
            ]);
            let mut requisicoes = ContagemDeRequisicoes::default();
            let aberta = abrir_pesquisa(
                &sessao,
                Some(UNIDADE),
                &colheita,
                &mut requisicoes,
                &mut rede,
            )
            .unwrap();
            assert_eq!(aberta.unidade, UNIDADE);
            assert_eq!(requisicoes.total_u8(), 3);
            assert_eq!(
                rede.pedidos,
                [get(url_da_tela()), get(url_controle()), get(url_da_tela())]
            );
        }
        let mut rede = Roteiro::novo(vec![(302, String::new(), Some("/sip/login.php".into()))]);
        let mut requisicoes = ContagemDeRequisicoes::default();
        let encerrada = abrir_pesquisa(
            &sessao,
            Some(UNIDADE),
            &colheita,
            &mut requisicoes,
            &mut rede,
        );
        assert!(encerrada.is_err_and(|erro| erro.sessao_encerrada()));
        assert_eq!(requisicoes.total_u8(), 1);
        assert!(colheita.link(AcaoDoSei::ProtocoloPesquisar, "").is_none());
    }
}
