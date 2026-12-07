//! Hipótese sintética focal do 302 de NUP exato observado na UnB.
//! Não deduz ausência, pesquisa parcial, permissões ou combinações de filtros.
use super::{avancada, campo_opcional, orgaos};
use crate::{Estado, Resposta};
use iesei::pesquisa_avancada::Escopo;
use rusqlite::Connection;

fn nup_formatado(termo: &str) -> bool {
    termo.len() == 20
        && termo.bytes().enumerate().all(|(i, b)| match i {
            5 => b == b'.',
            17 => b == b'-',
            12 => b == b'/',
            _ => b.is_ascii_digit(),
        })
}

fn neutro(nome: &str, valor: &str, termo: &str) -> bool {
    match nome {
        "rdoPesquisarEm" => valor == "P",
        "txtProtocoloPesquisa" => valor == termo,
        "hdnInicio" => valor == "0",
        "hdnInfraTipoPagina" => valor == "1",
        "sbmPesquisar" => valor == "Pesquisar",
        "selData" => matches!(valor, "" | "I"),
        "chkSinDocumentosGerados"
        | "chkSinDocumentosRecebidos"
        | "chkSinInteressado"
        | "chkSinRemetente"
        | "chkSinDestinatario" => matches!(valor, "" | "S"),
        _ => valor.is_empty(),
    }
}

pub(super) fn responder(corpo: &str, banco: &Connection, escopo: Escopo<'_>) -> Option<Resposta> {
    let Some(termo) = campo_opcional(corpo, "txtProtocoloPesquisa", "") else {
        return Some(Resposta::nova(Estado::RequisicaoInvalida));
    };
    if termo.is_empty() {
        return None;
    }
    Some(buscar(corpo, banco, escopo, &termo).unwrap_or_else(Resposta::nova))
}

fn buscar(
    corpo: &str,
    banco: &Connection,
    escopo: Escopo<'_>,
    termo: &str,
) -> Result<Resposta, Estado> {
    let campos = avancada::ler_campos(corpo)?;
    let inicio = avancada::valor(&campos, "hdnInicio")
        .parse::<u64>()
        .map_err(|_| Estado::RequisicaoInvalida)?;
    if !nup_formatado(termo)
        || inicio != 0
        || avancada::valor(&campos, "sbmPesquisar") != "Pesquisar"
        || !campos
            .iter()
            .all(|(nome, valor)| neutro(nome, valor, termo))
    {
        return Err(Estado::DadosInsuficientes);
    }
    let catalogo = iesei::pesquisa_processo::listar_orgaos(
        banco,
        escopo.instalacao,
        escopo.cenario,
        escopo.unidade,
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    let ids = orgaos::selecionados(corpo, &catalogo)?;
    let padrao: Vec<_> = catalogo.iter().filter(|o| o.selecionado).collect();
    if ids.len() != padrao.len() || padrao.iter().any(|o| !ids.contains(&o.id)) {
        return Err(Estado::DadosInsuficientes);
    }
    // O estado sintético contém processos, mas não o índice real da instalação.
    // Só modelamos um NUP lexical único pertencente à unidade da sessão.
    let processos =
        iesei::documentos_simulados::ids_por_nup(banco, escopo.instalacao, escopo.cenario, termo)
            .map_err(|_| Estado::DadosInsuficientes)?;
    let [id] = processos.as_slice() else {
        return Err(Estado::DadosInsuficientes);
    };
    let processo =
        iesei::documentos_simulados::ler_processo(banco, escopo.instalacao, escopo.cenario, id)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::DadosInsuficientes)?;
    if processo.unidade != escopo.unidade.as_str()
        || id.is_empty()
        || !id.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(Estado::DadosInsuficientes);
    }
    Ok(Resposta::redirecionar(format!(
        "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisar&id_procedimento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )))
}
