//! Catálogo por unidade, com o filtro Todos publicado por Iniciar Processo.
use super::{FILTRO_TIPOS, Tela, enviada, get, link_de_iniciar};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::formulario_web::{RespostaDoEnvio, consulta_do_controlador, localizar_formulario};
use crate::instalacao::Instalacao;
use crate::processo_criar_lista::{ErroListaDeTipos, TipoPublicado, tipos_publicados};
use crate::processo_obter::SessaoDoProcesso;
use crate::tela_html::arvore;
use crate::transporte::{FalhaTransporte, envio_post::decodificar_tela_get};
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};

pub(crate) fn listar_tipos<V: EnvioDoControle>(
    sessao: &SessaoDoProcesso<'_>,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(String, Vec<TipoPublicado>, u32)> {
    let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
    let cookie = sessao.cookie.lido()?;
    let mut requisicoes = 0;
    let (unidade, lista) = if let Some(guardada) = abrir_guardada(
        &instalacao,
        unidade_esperada,
        &cookie,
        colheita,
        envio,
        &mut requisicoes,
    )? {
        guardada
    } else {
        let controle = get(envio, sessao.url_do_controle, &cookie, &mut requisicoes)?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_esperada.is_none_or(|esperada| unidade == esperada),
            "UnidadeDiferente"
        );
        colheita.colher(&controle.html, Some(&controle.mime));
        let link = link_de_iniciar(&instalacao, &controle.url, &controle.html)?;
        (unidade, get(envio, &link, &cookie, &mut requisicoes)?)
    };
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

pub(super) fn abrir_guardada<V: EnvioDoControle>(
    instalacao: &Instalacao,
    unidade: Option<&str>,
    cookie: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
    requisicoes: &mut u32,
) -> Result<Option<(String, Tela)>, FalhaTransporte> {
    colheita.tentar_lista(
        AcaoDoSei::ProcedimentoEscolherTipo,
        unidade,
        |url| {
            *requisicoes += 1;
            let (html, mime) = decodificar_tela_get(instalacao, url, envio.get(url, cookie)?)?;
            Ok(Tela {
                url: url.to_owned(),
                html,
                mime,
            })
        },
        |tela, unidade| {
            conferir_escopo(&tela, unidade)?;
            Some(tela)
        },
    )
}

fn conferir_escopo(tela: &Tela, unidade: &str) -> Option<()> {
    let dom = arvore(&tela.html);
    if crate::controle_contexto::unidade_html(&dom).ok()?? != unidade {
        return None;
    }
    let form = localizar_formulario(&dom, FILTRO_TIPOS.formulario).ok()?;
    let action = form.atributo("action")?;
    if !(action.starts_with("controlador.php?") || action.starts_with("https://")) {
        return None;
    }
    let consulta = consulta_do_controlador(action, &tela.url)?;
    let q = ConsultaDoControlador::ler(consulta).ok()?;
    if !q.sem_chaves_repetidas()
        || q.acao().ok()? != AcaoDoSei::ProcedimentoEscolherTipo.como_na_url()
    {
        return None;
    }
    for chave in ["infra_sistema", "infra_unidade_atual"] {
        if q.unico(chave).ok()? != id_decimal(&tela.url, chave).ok()? {
            return None;
        }
    }
    Some(())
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
