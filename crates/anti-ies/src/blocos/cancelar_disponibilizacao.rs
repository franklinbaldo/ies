//! POST singular do formulário da lista sintética, não replay.
use crate::{Estado, Resposta, protocolo_sintetico::INFRA_HASH};
use iesei::{bloco_disponibilizar_sintetico as nucleo, instalacao::Instalacao};
use rusqlite::Connection;

const ORIGEM: &str = "https://sei.test/sei";
const LISTA: &str = "bloco_assinatura_listar";
pub(crate) const ACAO: &str = "bloco_assinatura_cancelar_disponibilizacao_sintetico";

fn consulta_valida(alvo: &str) -> bool {
    let Some((caminho, consulta)) = alvo.split_once('?') else {
        return false;
    };
    let Some(pares) = crate::processo_envio::pares(consulta) else {
        return false;
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    caminho == "/sei/controlador.php"
        && pares.len() == 3
        && campo("acao") == Some(ACAO)
        && campo("acao_origem") == Some(LISTA)
        && campo("infra_hash") == Some(INFRA_HASH)
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if !consulta_valida(alvo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(numero) = super::concluir::numero_do_pedido(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match nucleo::cancelar(banco, instalacao, cenario, numero) {
        Ok(true) => {
            Resposta::redirecionar(format!("controlador.php?acao={LISTA}&acao_origem={ACAO}"))
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}
