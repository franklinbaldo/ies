//! Oferta e efeito sintético da exclusão documental pelo GET do nó.
use crate::processo_envio::{campo_unico, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, documento_arvore, parametro_unico};
use iesei::documentos_simulados::exclusao;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(crate) const ACAO: &str = "documento_excluir";
pub(crate) const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";

fn endereco(processo: &str, documento: &str) -> String {
    format!(
        "controlador.php?acao={ACAO}&acao_origem=arvore_visualizar&id_procedimento={processo}&id_documento={documento}&atualizar_arvore=1&{CONTEXTO}&infra_hash={INFRA_HASH}"
    )
}

fn identidade(alvo: &str) -> Option<(&str, &str)> {
    let processo = parametro_unico(alvo, "id_procedimento")?;
    let documento = parametro_unico(alvo, "id_documento")?;
    [processo, documento]
        .iter()
        .all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .then_some((processo, documento))
}

pub(crate) fn botao(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> Result<&'static str, Estado> {
    if exclusao::oferecida(banco, origem, cenario, processo, documento)
        .map_err(|_| Estado::DadosInsuficientes)?
    {
        Ok(r#"<a onclick="excluirDocumento();"><img title="Excluir Documento"></a>"#)
    } else {
        Ok("")
    }
}

pub(crate) fn complementar_no(
    mut resposta: Resposta,
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && metodo == "GET"
        && let Some((processo, documento)) = identidade(alvo)
        && documento_arvore::lista_visivel(banco, origem, cenario, processo) == Ok(true)
        && botao(banco, origem, cenario, processo, documento).is_ok_and(|oferta| !oferta.is_empty())
    {
        let href = endereco(processo, documento);
        let script = format!(
            "<script>\nfunction excluirDocumento(){{\nif (confirm('Confirma exclusão do documento?')){{\nlocation.href = '{href}';\n}}\n}}\n</script></body>"
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &script, 1);
    }
    resposta
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((processo, documento)) = identidade(alvo).filter(|_| corpo.is_empty()) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(campos) = alvo.split_once('?').and_then(|(_, query)| pares(query)) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let esperado = endereco(processo, documento);
    let (_, query_esperada) = esperado
        .split_once('?')
        .expect("endereço sintético com consulta");
    let esperados = pares(query_esperada).expect("parâmetros sintéticos válidos");
    if campos.len() != esperados.len()
        || !esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match documento_arvore::lista_visivel(banco, origem, cenario, processo) {
        Ok(true) => {}
        Ok(false) => return Resposta::nova(Estado::AcessoNegado),
        Err(estado) => return Resposta::nova(estado),
    }
    match exclusao::aplicar(banco, origem, cenario, processo, documento) {
        Ok(true) => Resposta::html(
            "<html><body><script>parent.location.reload();</script></body></html>".into(),
        ),
        Ok(false) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
