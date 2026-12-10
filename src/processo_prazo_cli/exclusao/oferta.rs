//! Reúso da lista de prazos colhida antes do comando, na mesma sessão/unidade.
use super::*;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::controle_contexto::unidade_html;
use crate::tela_html::arvore;
use crate::transporte::envio_post::decodificar_tela_get;

pub(super) type OfertaCapturada = (String, String);
pub(super) type ListaGuardada = (
    String,
    crate::tela_html::HtmlServido,
    String,
    Option<String>,
);

pub(super) fn capturar(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    unidade_pedida: Option<&str>,
) -> Option<OfertaCapturada> {
    let cookie = sessao.cookie.valor().ok()?;
    let colheita = Colheita::do_cookie(indice, instalacao, cookie, sessao.url_do_controle);
    colheita.link_da_unidade(AcaoDoSei::ControlePrazoListar, unidade_pedida)
}

pub(super) fn tentar_reusar<V: EnvioDoProcesso>(
    oferta: Option<&OfertaCapturada>,
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    nup: &str,
) -> Result<Option<ListaGuardada>, FalhaDoPrazo> {
    let Some((url, unidade)) = oferta else {
        return Ok(None);
    };
    let colheita = Colheita::do_cookie(indice, instalacao, cookie, sessao.url_do_controle);
    let resposta = rede.get_sem_seguir(url, cookie).map_err(erro_tela)?;
    if matches!(resposta.resposta.status_code, 404 | 410) {
        colheita.esquecer_link_lido(AcaoDoSei::ControlePrazoListar, unidade, url);
        return Ok(None);
    }
    let (html, mime) = match decodificar_tela_get(instalacao, url, resposta.resposta) {
        Ok(tela) => tela,
        Err(falha) => return Err(erro_tela(falha)),
    };
    let Some(id) = ler_lista_guardada(instalacao, url, &html, unidade, nup) else {
        colheita.esquecer_link_lido(AcaoDoSei::ControlePrazoListar, unidade, url);
        return Ok(None);
    };
    Ok(Some((url.clone(), html, mime, id)))
}

fn erro_tela(falha: crate::transporte::FalhaTransporte) -> FalhaDoPrazo {
    let tela = if falha.sessao_encerrada() {
        crate::processo_concluir::escrita::FalhaDaTela::SessaoEncerrada(
            crate::erro_publico::SessaoEncerrada,
        )
    } else {
        crate::processo_concluir::escrita::FalhaDaTela::Transporte(falha)
    };
    FalhaDoPrazo::TelaRelidaNaoObtida(tela)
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
