//! Abertura e listagem do catálogo de tipos internos em documento_escolher_tipo.
use super::fluxo::{ErroDocumentoCriar, erro_da_tela};
use super::{TipoDocumentoOferecido, filtro_de_todos, tipos_detalhados};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ArvoreLida;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, siglas_abertas};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso, abrir_para_escrever};
use crate::tela_html::HtmlServido;
use crate::visao_do_controle::EnvioDoControle as _;

pub(super) const FILTRAR_TIPOS: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoEscolherTipo,
    formulario: "frmDocumentoEscolherTipo",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFiltroSerie"],
    campos_ocultos_reescritos: &["hdnFiltroSerie"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

pub(crate) struct ListaTiposDocumento {
    pub(crate) processo: String,
    pub(crate) unidade: String,
    pub(crate) tipos: Vec<TipoDocumentoOferecido>,
    pub(crate) requisicoes: u8,
}

pub(super) struct ListaAberta {
    pub(super) instalacao: Instalacao,
    pub(super) arvore: ArvoreLida,
    pub(super) unidade: String,
    pub(super) link: String,
    pub(super) cookie: crate::transporte::sessao::CookieLido,
    pub(super) html_lista: HtmlServido,
    pub(super) mime_lista: String,
    pub(super) tipos: Vec<TipoDocumentoOferecido>,
}

pub(crate) fn listar_tipos_documento<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<ListaTiposDocumento, ErroDocumentoCriar> {
    let mut rede = Contador::novo(envio);
    let lista = abrir_lista_de_tipos(sessao, nup, unidade, indice, &mut rede)?;
    if lista.tipos.is_empty() {
        return Err(ErroDocumentoCriar::ListaDeTipos(
            super::ErroListaDeTiposDocumento::ListaForaDaForma,
        ));
    }
    Ok(ListaTiposDocumento {
        processo: lista.arvore.processo.nup,
        unidade: lista.unidade,
        tipos: lista.tipos,
        requisicoes: rede.feitas(),
    })
}

pub(super) fn abrir_lista_de_tipos<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
) -> Result<ListaAberta, ErroDocumentoCriar> {
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroDocumentoCriar::OrigemNaoAutorizada)?;
    let (aberto, acoes) = abrir_para_escrever(sessao, &leitura(nup, unidade, true), indice, rede)?;
    let unidade = aberto
        .unidade
        .ok_or(ErroDocumentoCriar::UnidadeNaoPublicada)?;
    let abertas =
        siglas_abertas(&aberto.arvore.aberto_em).map_err(ErroDocumentoCriar::SituacaoNaoLida)?;
    if !abertas.contains(&unidade) {
        return Err(ErroDocumentoCriar::ProcessoNaoAbertoNaUnidade);
    }
    let link = acoes.incluir?.ok_or(ErroDocumentoCriar::LinkNaoPublicado)?;
    let cookie = acoes.cookie;
    let (mut html_lista, mime_lista) =
        obter_tela(rede, &cookie, link.as_str()).map_err(erro_da_tela)?;
    let mut tipos = tipos_detalhados(&html_lista)?;
    // A lista inicial pode conter só os tipos recentes. Mesmo quando
    // o nome já aparece, a lista completa precisa confirmar sua unicidade:
    // outra série com o mesmo nome pode estar oculta pelo filtro.
    if filtro_de_todos(&html_lista)? {
        let codificacao =
            codificacao_da_tela(&mime_lista).ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
        let servida = TelaServida {
            url: link.as_str(),
            html: &html_lista,
            codificacao,
        };
        let submissao = derivar_submissao(
            &FILTRAR_TIPOS,
            &instalacao,
            &servida,
            Some(unidade.as_str()),
            &[("hdnFiltroSerie", "T")],
        )?;
        let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
            rede.post(post, cookie)
        })?;
        // A evidência conhecida é o HTML da lista completa. Nunca seguir
        // 302 desconhecido nem repetir o POST da mudança de filtro.
        let RespostaDoEnvio::Html(completa) = resposta else {
            return Err(ErroDocumentoCriar::SubmissaoNaoComprovada);
        };
        html_lista = completa;
        tipos = tipos_detalhados(&html_lista)?;
    }
    Ok(ListaAberta {
        instalacao,
        arvore: aberto.arvore,
        unidade,
        link: link.as_str().to_owned(),
        cookie,
        html_lista,
        mime_lista,
        tipos,
    })
}

#[cfg(test)]
mod tests {
    use crate::documento_criar::{TipoDocumentoOferecido, tipos_detalhados};
    use crate::tela_html::HtmlServido;

    #[test]
    fn tipos_detalhados_extraem_id_da_funcao_ou_da_url_e_ignoram_externo() {
        let html = HtmlServido::de_teste(
            r##"<html><body><table id="tblSeries">
                <tr><td><a href="controlador.php?acao=documento_receber&amp;id_serie=-1">Externo</a></td></tr>
                <tr><td><a href="controlador.php?acao=documento_gerar&amp;id_serie=291">Despacho</a></td></tr>
                <tr><td><a href="#" onclick="escolher(-1)">Externo</a></td></tr>
                <tr><td><a href="#" onclick="escolher(5)">Ofício&nbsp;(Formulário)</a></td></tr>
            </table></body></html>"##,
        );
        assert_eq!(
            tipos_detalhados(&html).unwrap(),
            [
                TipoDocumentoOferecido {
                    id: Some("291".into()),
                    nome: "Despacho".into(),
                },
                TipoDocumentoOferecido {
                    id: Some("5".into()),
                    nome: "Ofício\u{a0}(Formulário)".into(),
                },
            ]
        );
    }
}
