//! Busca em páginas seguintes da lista de prazos durante `processo prazo --excluir`.
use super::*;
use crate::paginacao_infra::{PAGINA_ATUAL, indice_atual, seta_adjacente};
use crate::tela_html::arvore;

const PAGINAR_LISTA: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ControlePrazoListar,
    formulario: "frmControlePrazoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: crate::formulario_web::EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

pub(super) fn buscar_nas_paginas<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    unidade: &str,
    nup: &str,
    link_lista: &str,
    mut html: crate::tela_html::HtmlServido,
    mut mime: String,
) -> Result<(crate::tela_html::HtmlServido, String, String), FalhaDoPrazo> {
    if let Some(id) = id_na_lista(&html, nup).map_err(FalhaDoPrazo::ListaDePrazos)? {
        return Ok((html, mime, id));
    }
    let instalacao = Instalacao::interpretar(sessao.origem)
        .ok_or(FalhaDoPrazo::ConfirmacaoSemFormularioSeguro)?;
    let mut paginas_lidas = 1usize;
    loop {
        let (atual, proxima_disponivel) = {
            let dom = arvore(&html);
            let form = crate::formulario_web::localizar_formulario(&dom, "frmControlePrazoLista")
                .map_err(|e| {
                FalhaDoPrazo::ListaDePrazos(ErroListaDePrazos::FormularioDaListaNaoLocalizado(e))
            })?;
            let atual = indice_atual(form).ok().flatten();
            let proxima = seta_adjacente(form, false);
            (atual, proxima)
        };
        let (Some(atual), true) = (atual, proxima_disponivel) else {
            return Err(FalhaDoPrazo::ProcessoForaDaListaDePrazos);
        };
        if paginas_lidas >= 200 {
            return Err(FalhaDoPrazo::ProcessoForaDaListaDePrazos);
        }
        let codificacao =
            codificacao_da_tela(&mime).ok_or(FalhaDoPrazo::ConfirmacaoSemFormularioSeguro)?;
        let servida = TelaServida {
            url: link_lista,
            html: &html,
            codificacao,
        };
        let proximo = (atual + 1).to_string();
        let submissao = derivar_submissao(
            &PAGINAR_LISTA,
            &instalacao,
            &servida,
            Some(unidade),
            &[(PAGINA_ATUAL, proximo.as_str())],
        )
        .map_err(FalhaDoPrazo::SubmissaoRecusada)?;
        let mut mime_novo = String::new();
        let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, c| {
            let resposta = rede.post(post, c)?;
            mime_novo.clone_from(&resposta.resposta.mime);
            Ok(resposta)
        })
        .map_err(FalhaDoPrazo::SubmissaoRecusada)?;
        let RespostaDoEnvio::Html(novo_html) = resposta else {
            return Err(FalhaDoPrazo::ProcessoForaDaListaDePrazos);
        };
        html = novo_html;
        mime = mime_novo;
        paginas_lidas += 1;
        if let Some(id) = id_na_lista(&html, nup).map_err(FalhaDoPrazo::ListaDePrazos)? {
            return Ok((html, mime, id));
        }
    }
}
