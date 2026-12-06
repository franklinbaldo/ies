//! Reabertura sintética: forma variável observada em UFRJ/GO, GET único.
//! A oferta é restrita à origem conhecida e ao usuário explícito no cenário.
use crate::processo_envio::unidade_da_sessao;
use crate::{Estado, Resposta, parametro_unico};
use iesei::conclusoes;
use iesei::instalacao::Instalacao;
use iesei::processos;
use rusqlite::Connection;

fn consulta_exata(alvo: &str, acao: &str, id: &str) -> bool {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    alvo.split_once('?').is_some_and(|(_, consulta)| {
        consulta == format!("acao={acao}&id_procedimento={id}&infra_hash={hash}")
    })
}

fn id_da_rota(alvo: &str) -> Option<&str> {
    parametro_unico(alvo, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
}

/// Acrescenta somente ao nó raiz publicado; não substitui as outras telas.
pub(crate) fn complementar_tela(
    mut resposta: Resposta,
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Some(id) = id_da_rota(alvo) else {
        return resposta;
    };
    if metodo != "GET"
        || resposta.estado != Estado::Ok
        || !consulta_exata(alvo, "arvore_visualizar", id)
    {
        return resposta;
    }
    let Ok(Some(processo)) = processos::ler(banco, origem, cenario, id) else {
        return resposta;
    };
    let unidade = match unidade_da_sessao(banco, origem, cenario, &processo) {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    match conclusoes::pode_reabrir(banco, origem, cenario, id, &unidade) {
        Ok(true) => {
            let hash = crate::protocolo_sintetico::INFRA_HASH;
            let script = format!(
                "<script>\nvar linkReabrirProcesso = 'controlador.php?acao=procedimento_reabrir&id_procedimento={id}&infra_hash={hash}';\n</script></head>"
            );
            resposta.corpo = resposta.corpo.replacen("</head>", &script, 1);
            resposta
        }
        Ok(false) => resposta,
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// GET mutador exclusivamente no simulador; não aceita URL inventada.
pub(crate) fn reabrir(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = id_da_rota(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if !consulta_exata(alvo, "procedimento_reabrir", id) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(processo)) = processos::ler(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = match unidade_da_sessao(banco, origem, cenario, &processo) {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    match conclusoes::reabrir(banco, origem, cenario, id, &unidade) {
        Ok(true) => Resposta::html("<html><head></head><body></body></html>".to_owned()),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
