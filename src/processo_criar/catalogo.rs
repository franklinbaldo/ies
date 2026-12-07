//! Catálogo por unidade, com o filtro Todos publicado por Iniciar Processo.
use super::{FILTRO_TIPOS, enviada, get, link_de_iniciar};
use crate::formulario_web::RespostaDoEnvio;
use crate::instalacao::Instalacao;
use crate::processo_criar_lista::{ErroListaDeTipos, TipoPublicado, tipos_publicados};
use crate::processo_obter::SessaoDoProcesso;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};

pub(crate) fn listar_tipos<V: EnvioDoControle>(
    sessao: &SessaoDoProcesso<'_>,
    unidade_esperada: Option<&str>,
    envio: &mut V,
) -> anyhow::Result<(String, Vec<TipoPublicado>, u32)> {
    let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
    let cookie = sessao.cookie.lido()?;
    let mut requisicoes = 0;
    let controle = get(envio, sessao.url_do_controle, &cookie, &mut requisicoes)?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_esperada.is_none_or(|esperada| unidade == esperada),
        "UnidadeDiferente"
    );
    let link = link_de_iniciar(&instalacao, &controle.url, &controle.html)?;
    let lista = get(envio, &link, &cookie, &mut requisicoes)?;
    let tipos = match tipos_publicados(&lista.html) {
        Err(ErroListaDeTipos::ListaIncompleta) if publica_todos(&lista.html) => {
            let resposta = enviada(
                envio,
                sessao.cookie,
                &FILTRO_TIPOS,
                &instalacao,
                &lista,
                &unidade,
                &[("hdnFiltroTipoProcedimento", "T")],
                &mut requisicoes,
                false,
            )?;
            let RespostaDoEnvio::Html(html) = resposta else {
                return Err(ErroListaDeTipos::ListaIncompleta.into());
            };
            tipos_publicados(&html)?
        }
        outro => outro?,
    };
    Ok((unidade, tipos, requisicoes))
}

fn publica_todos(html: &crate::tela_html::HtmlServido) -> bool {
    let dom = crate::tela_html::arvore(html);
    let mut controles = dom
        .elementos("button")
        .chain(dom.elementos("a"))
        .filter(|no| {
            no.atributo("onclick")
                .is_some_and(|js| js.trim_end_matches(';') == "exibirTiposProcedimento('T')")
        });
    controles.next().is_some() && controles.next().is_none()
}

#[cfg(test)]
#[path = "catalogo/acervo.rs"]
mod acervo;
