use super::conferir_url;
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_obter::{PedidoDoDocumento, SessaoDoProcesso};
use crate::transporte::sessao::CookieLido;

pub(super) struct OfertaGuardada {
    pub(super) cookie: CookieLido,
    pub(super) unidade: String,
    pub(super) geracao: String,
    pub(super) numero: String,
    pub(super) nup: String,
    pub(super) processo: String,
    pub(super) documento: String,
    pub(super) url: String,
}

fn chave<'a>(geracao: &'a str, unidade: &'a str, documento: &'a str) -> ChaveDoLink<'a> {
    ChaveDoLink {
        geracao_sessao: geracao,
        unidade,
        acao: AcaoDoSei::PublicacaoListar,
        alvo: documento,
    }
}

pub(super) fn buscar(
    instalacao: &Instalacao,
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
) -> Option<OfertaGuardada> {
    let cookie = sessao.cookie.lido().ok()?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let unidade = unidade_dos_links(sessao.url_do_controle).ok()?;
    let sistema = id_decimal(sessao.url_do_controle, "infra_sistema").ok()?;
    // `--unidade` é sigla; a observação da mesma geração a liga ao id numérico
    // da URL de Controle usada como chave da oferta.
    if pedido.unidade.is_some_and(|unidade| {
        indice.unidade_observada(instalacao, &geracao).as_deref() != Some(unidade)
    }) {
        return None;
    }
    let documento = indice.documento_por_numero(instalacao, pedido.numero.as_str())?;
    let nup = indice.nup_por_id(instalacao, &documento.id_procedimento)?;
    if pedido.processo.is_some_and(|pedido| pedido.as_str() != nup) {
        return None;
    }
    let guardada = indice.link(
        instalacao,
        chave(&geracao, &unidade, &documento.id_documento),
    )?;
    let prefixo = format!("{}/", instalacao.url_base());
    let relativa = guardada.url().strip_prefix(&prefixo)?;
    let url = conferir_url(
        instalacao,
        relativa,
        &documento.id_documento,
        &documento.id_procedimento,
    )
    .ok()?;
    if id_decimal(relativa, "infra_sistema").ok()? != sistema
        || id_decimal(relativa, "infra_unidade_atual").ok()? != unidade
    {
        return None;
    }
    Some(OfertaGuardada {
        cookie,
        unidade,
        geracao,
        numero: pedido.numero.as_str().to_owned(),
        nup,
        processo: documento.id_procedimento,
        documento: documento.id_documento,
        url,
    })
}

pub(super) fn guardar(
    instalacao: &Instalacao,
    sessao: &SessaoDoProcesso<'_>,
    cookie: &CookieLido,
    indice: &IndiceLocal,
    documento: &str,
    url: &str,
) {
    let Ok(unidade) = unidade_dos_links(sessao.url_do_controle) else {
        return;
    };
    let Ok(sistema) = id_decimal(sessao.url_do_controle, "infra_sistema") else {
        return;
    };
    let Some(relativa) = url.strip_prefix(&format!("{}/", instalacao.url_base())) else {
        return;
    };
    if id_decimal(relativa, "infra_sistema").ok() != Some(sistema)
        || id_decimal(relativa, "infra_unidade_atual").ok() != Some(unidade.as_str())
    {
        return;
    }
    let geracao = crate::sessao_login::geracao_da_sessao(cookie);
    indice.guardar_link(instalacao, chave(&geracao, &unidade, documento), url);
}

pub(super) fn esquecer(indice: &IndiceLocal, instalacao: &Instalacao, oferta: &OfertaGuardada) {
    indice.esquecer_link_lido(
        instalacao,
        chave(&oferta.geracao, &oferta.unidade, &oferta.documento),
        &oferta.url,
    );
}
