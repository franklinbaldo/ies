//! Reúso, sob a mesma sessão e unidade, da lista de prazos colhida no Controle.
use super::*;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::controle_contexto::unidade_html;
use crate::tela_html::arvore;
use crate::transporte::envio_post::decodificar_tela_get;

pub(super) type ListaGuardada = (
    String,
    crate::tela_html::HtmlServido,
    String,
    Option<String>,
);

pub(super) fn tentar_reusar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    nup: &str,
    unidade_pedida: Option<&str>,
) -> Result<Option<ListaGuardada>, FalhaDoPrazo> {
    let colheita = Colheita::do_cookie(indice, instalacao, cookie, sessao.url_do_controle);
    colheita
        .tentar_lista(
            AcaoDoSei::ControlePrazoListar,
            unidade_pedida,
            |url| {
                let resposta = rede.get_sem_seguir(url, cookie)?;
                let (html, mime) = decodificar_tela_get(instalacao, url, resposta.resposta)?;
                Ok((url.to_owned(), html, mime))
            },
            |(url, html, mime), unidade| {
                ler_lista_guardada(instalacao, &url, &html, &unidade, nup)
                    .map(|id| (url, html, mime, id))
            },
        )
        .map_err(|falha| {
            FalhaDoPrazo::TelaRelidaNaoObtida(
                crate::processo_concluir::escrita::FalhaDaTela::Transporte(falha),
            )
        })
}

/// A URL guardada só é aceita se a lista fresca confirmar a unidade e seu
/// formulário repetir ação, sistema e unidade publicados no link assinado.
fn ler_lista_guardada(
    instalacao: &Instalacao,
    url: &str,
    html: &crate::tela_html::HtmlServido,
    unidade: &str,
    nup: &str,
) -> Option<Option<String>> {
    let dom = arvore(html);
    if unidade_html(&dom).ok()?? != unidade {
        return None;
    }
    let form = crate::formulario_web::localizar_formulario(&dom, "frmControlePrazoLista").ok()?;
    let unidade_id = crate::consulta_do_controlador::id_decimal(url, "infra_unidade_atual").ok()?;
    let sistema_id = crate::consulta_do_controlador::id_decimal(url, "infra_sistema").ok()?;
    let action = form.atributo("action")?;
    let action = conferir_endereco_relativo_por(
        instalacao,
        action,
        AcaoDoSei::ControlePrazoListar,
        "infra_unidade_atual",
        unidade_id,
    )
    .ok()?;
    if crate::consulta_do_controlador::id_decimal(&action, "infra_sistema").ok()? != sistema_id {
        return None;
    }
    id_na_lista(html, nup).ok()
}
