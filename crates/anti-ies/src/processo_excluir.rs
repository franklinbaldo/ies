//! Exclusão de um processo vazio, pela ação observada no PEN1.
use crate::{Estado, Resposta, parametro_unico};
use iesei::{instalacao::Instalacao, processo_excluido};
use rusqlite::Connection;

pub(crate) fn oferecer(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<bool, Estado> {
    processo_excluido::oferecido(banco, instalacao, cenario, id, unidade)
        .map_err(|_| Estado::DadosInsuficientes)
}

pub(crate) fn complementar_tela(
    mut resposta: Resposta,
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET"
        || resposta.estado != Estado::Ok
        || parametro_unico(alvo, "id_documento").is_some()
    {
        return resposta;
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento").filter(|id| decimal(id)) else {
        return resposta;
    };
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return resposta;
    };
    if !matches!(
        oferecer(banco, instalacao, cenario, id, controle.unidade.as_str()),
        Ok(true)
    ) {
        return resposta;
    }
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let script = format!(
        "<script>\nfunction excluirProcesso(){{\n  if (confirm('Confirma a exclusão do processo?')){{\n    location.href = 'controlador.php?acao=procedimento_excluir&acao_origem=arvore_visualizar&id_procedimento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={hash}';\n  }}\n}}\n</script></head>"
    );
    resposta.corpo = resposta.corpo.replacen("</head>", &script, 1);
    resposta
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento").filter(|id| decimal(id)) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if parametro_unico(alvo, "acao_origem") != Some("arvore_visualizar")
        || parametro_unico(alvo, "infra_sistema") != Some("100000100")
        || parametro_unico(alvo, "infra_unidade_atual") != Some("110000001")
        || parametro_unico(alvo, "infra_hash") != Some(crate::protocolo_sintetico::INFRA_HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match processo_excluido::excluir(banco, instalacao, cenario, id, controle.unidade.as_str()) {
        Ok(true) => Resposta::html("<html><body></body></html>".to_owned()),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn decimal(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}
