//! Offers of fresh group detail links from a validated list.
use super::{Grupo, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal, menciona_acao};
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::transporte::sessao::ReferenciasDaSessao;

pub(super) fn conferir(instalacao: &Instalacao, url_controle: &str, url: &str, id: &str) -> bool {
    let (Some(controle), Some(detalhe), Ok(consulta)) = (
        web::Contexto::do_controle(instalacao, url_controle),
        web::Contexto::do_controle(instalacao, url),
        ConsultaDoControlador::da_url(url.split_once('?').map(|(_, query)| query)),
    ) else {
        return false;
    };
    consulta.sem_chaves_repetidas()
        && consulta.unico("acao") == Ok(AcaoDoSei::GrupoContatoConsultar.como_na_url())
        && consulta.unico("id_grupo_contato") == Ok(id)
        && controle == detalhe
}

pub(super) fn guardar(
    indice: &IndiceLocal,
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    grupos: &[Grupo],
) {
    if unidade.trim().is_empty() {
        return;
    }
    let Some(instalacao) = Instalacao::interpretar(sessao.origem()) else {
        return;
    };
    let (Ok(cookie), Ok(id_unidade), Ok(sistema)) = (
        sessao.cookie().valor(),
        unidade_dos_links(sessao.url_do_controle()),
        id_decimal(sessao.url_do_controle(), "infra_sistema"),
    ) else {
        return;
    };
    let geracao = crate::sessao_login::geracao_da_sessao(cookie);
    let Some(contexto) = web::Contexto::do_controle(&instalacao, sessao.url_do_controle()) else {
        return;
    };
    for grupo in grupos {
        let Ok(consulta) =
            ConsultaDoControlador::da_url(grupo.consulta.split_once('?').map(|(_, query)| query))
        else {
            continue;
        };
        let contexto_link = web::Contexto::do_controle(&instalacao, &grupo.consulta);
        if !consulta.sem_chaves_repetidas()
            || !menciona_acao(&grupo.consulta, AcaoDoSei::GrupoContatoConsultar)
            || consulta.unico("id_grupo_contato") != Ok(grupo.id.as_str())
            || consulta.unico("infra_sistema") != Ok(sistema)
            || consulta.unico("infra_unidade_atual") != Ok(id_unidade.as_str())
            || contexto_link.as_ref() != Some(&contexto)
        {
            continue;
        }
        let chave = ChaveDoLink {
            geracao_sessao: &geracao,
            unidade: &id_unidade,
            acao: AcaoDoSei::GrupoContatoConsultar,
            alvo: &grupo.id,
        };
        indice.guardar_link(&instalacao, chave, &grupo.consulta);
    }
}
