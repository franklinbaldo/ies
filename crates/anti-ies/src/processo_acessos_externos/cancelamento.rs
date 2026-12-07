//! Modal de cancelamento e seu efeito de bancada.
use super::observacao;
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(crate) const ACAO: &str = "acesso_externo_cancelar";

fn endereco(processo: &str, acesso: &str, post: bool) -> String {
    let (origem, retorno) = if post {
        (ACAO, "")
    } else {
        (
            "acesso_externo_gerenciar",
            "&acao_retorno=acesso_externo_gerenciar",
        )
    };
    format!(
        "controlador.php?acao={ACAO}&acao_origem={origem}{retorno}&arvore=1&id_procedimento={processo}&id_acesso_externo={acesso}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    )
}

pub(super) fn acoes(processo: &str, acesso: &str, vigente: bool) -> String {
    if !vigente {
        return String::new();
    }
    let href = escapar(&endereco(processo, acesso, false));
    format!(
        "<a onclick=\"acaoCancelarDisponibilizacao('{href}');\"><img title='Cancelar Disponibilização'></a>"
    )
}

fn modal(processo: &str, acesso: &str) -> Resposta {
    let destino = escapar(&endereco(processo, acesso, true));
    Resposta::html(format!(
        "<html><body><form id='frmAcessoExternoCancelar' method='post' action='{destino}'>\
         <textarea id='txaMotivo' name='txaMotivo'></textarea>\
         <button type='submit' name='sbmSalvar' value='Salvar'>Salvar</button></form></body></html>"
    ))
}

fn identidade(alvo: &str, post: bool) -> Option<(&str, &str)> {
    let (_, consulta) = alvo.split_once('?')?;
    let campos = pares(consulta)?;
    let decimal = |valor: &&str| !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit());
    let processo = campo_unico(&campos, "id_procedimento").filter(decimal)?;
    let acesso = campo_unico(&campos, "id_acesso_externo").filter(decimal)?;
    let esperado = endereco(processo, acesso, post);
    let (_, consulta_esperada) = esperado.split_once('?')?;
    let esperados = pares(consulta_esperada)?;
    (campos.len() == esperados.len()
        && esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor)))
    .then_some((processo, acesso))
}

fn motivo_publicado(corpo: &str) -> bool {
    let Some(campos) = pares(corpo) else {
        return false;
    };
    campos.len() == 2
        && campo_unico(&campos, "sbmSalvar") == Some("Salvar")
        && campo_unico(&campos, "txaMotivo")
            .and_then(decodificar_formulario)
            .is_some_and(|motivo| !motivo.trim().is_empty())
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((processo, acesso)) = identidade(alvo, metodo == "POST") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (unidade, itens) = match observacao(banco, instalacao, cenario, processo) {
        Ok(observacao) => observacao,
        Err(estado) => return Resposta::nova(estado),
    };
    if !itens
        .iter()
        .any(|item| item.id == acesso && item.cancelada_em.is_empty())
    {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    if metodo == "GET" {
        return if corpo.is_empty() {
            modal(processo, acesso)
        } else {
            Resposta::nova(Estado::RequisicaoInvalida)
        };
    }
    if !motivo_publicado(corpo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match iesei::processo_acessos_externos::cancelar(
        banco, instalacao, cenario, processo, &unidade, acesso,
    ) {
        Ok(true) => {
            Resposta::html("<html><body><script>window.close();</script></body></html>".to_owned())
        }
        Ok(false) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
