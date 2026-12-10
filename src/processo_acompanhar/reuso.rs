//! Reúso da oferta de gerenciamento, sempre validada por geração, unidade e processo.
use super::fluxo::Pedido;
use crate::acao_do_sei::AcaoDoSei;
use crate::indice_local::{ChaveDoLink, IndiceLocal, UrlAssinada, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_obter::SessaoDoProcesso;

pub(super) struct GerenciadorGuardado {
    pub(super) id: String,
    pub(super) unidade: String,
    pub(super) unidade_id: String,
    pub(super) link: UrlAssinada,
    pub(super) cookie: String,
}

pub(super) fn gerenciador_guardado(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &Pedido<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
) -> Option<GerenciadorGuardado> {
    let cookie = sessao.cookie.valor().ok()?;
    let geracao = crate::sessao_login::geracao_da_sessao(cookie);
    let unidade_id = unidade_dos_links(sessao.url_do_controle).ok()?;
    let unidade = indice.unidade_observada(instalacao, &geracao)?;
    if pedido.unidade.is_some_and(|pedida| pedida != unidade) {
        return None;
    }
    let id = indice.id_por_nup(instalacao, pedido.nup.as_str())?;
    let chave = ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: &unidade_id,
        acao: AcaoDoSei::AcompanhamentoGerenciar,
        alvo: &id,
    };
    let link = indice.link(instalacao, chave)?;
    if parametro(link.url(), "id_procedimento")? != id.as_str()
        || parametro(link.url(), "infra_unidade_atual")? != unidade_id.as_str()
    {
        return None;
    }
    Some(GerenciadorGuardado {
        id,
        unidade,
        unidade_id,
        link,
        cookie: cookie.to_owned(),
    })
}

pub(super) fn formulario_do_gerenciador_confere(
    html: &crate::tela_html::HtmlServido,
    id: &str,
    unidade_id: &str,
) -> bool {
    let dom = crate::tela_html::arvore(html);
    let forms: Vec<_> = dom
        .elementos("form")
        .filter(|form| form.atributo("id") == Some("frmGerenciarAcompanhamento"))
        .collect();
    let [form] = forms.as_slice() else {
        return false;
    };
    let Some(action) = form.atributo("action") else {
        return false;
    };
    let Some((_, query)) = action.split_once('?') else {
        return false;
    };
    let Ok(consulta) = crate::consulta_do_controlador::ConsultaDoControlador::ler(query) else {
        return false;
    };
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok("acompanhamento_gerenciar")
        && parametro(action, "id_procedimento") == Some(id)
        && parametro(action, "infra_unidade_atual") == Some(unidade_id)
}

fn parametro<'a>(url: &'a str, nome: &'static str) -> Option<&'a str> {
    crate::consulta_do_controlador::id_decimal(url, nome).ok()
}
