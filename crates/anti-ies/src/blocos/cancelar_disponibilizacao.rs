use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::{bloco_disponibilizar_sintetico as nucleo, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior};

const ORIGEM: &str = "https://sei.test/sei";
pub(crate) const ACAO: &str = "bloco_assinatura_cancelar_disponibilizacao_sintetico";

fn numero_da_consulta(alvo: &str, post: bool) -> Option<&str> {
    let (caminho, consulta) = alvo.split_once('?')?;
    if caminho != "/sei/controlador.php" {
        return None;
    }
    let pares = crate::processo_envio::pares(consulta)?;
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    if pares.len() != if post { 4 } else { 3 }
        || campo("acao") != Some(ACAO)
        || campo("infra_hash") != Some(INFRA_HASH)
        || (post && campo("acao_origem") != Some(ACAO))
    {
        return None;
    }
    campo("id_bloco").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn pedido(corpo: &str, numero: &str) -> bool {
    let Some(pares) = crate::processo_envio::pares(corpo) else {
        return false;
    };
    let campo = |nome| {
        crate::processo_envio::campo_unico(&pares, nome)
            .and_then(crate::processo_envio::decodificar_formulario)
    };
    pares.len() == 2
        && campo("hdnIdBloco").as_deref() == Some(numero)
        && campo("sbmCancelarDisponibilizacaoBloco").as_deref() == Some("Cancelar")
}

fn pagina(numero: &str) -> String {
    let numero = escapar(numero);
    format!(
        "<html><body><form id='frmBlocoCancelarDisponibilizacaoSintetico' method='post' action='controlador.php?acao={ACAO}&amp;acao_origem={ACAO}&amp;id_bloco={numero}&amp;infra_hash={INFRA_HASH}'>\
         <input type='hidden' name='hdnIdBloco' value='{numero}'>\
         <button type='submit' name='sbmCancelarDisponibilizacaoBloco' value='Cancelar'>Cancelar</button></form></body></html>"
    )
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
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(numero) = numero_da_consulta(alvo, metodo == "POST") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if metodo == "POST" {
        if !pedido(corpo, numero) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return match nucleo::cancelar(banco, instalacao, cenario, numero) {
            Ok(true) => Resposta::redirecionar(format!(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem={ACAO}"
            )),
            _ => Resposta::nova(Estado::DadosInsuficientes),
        };
    }
    if !corpo.is_empty() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(tx) = Transaction::new_unchecked(banco, TransactionBehavior::Deferred) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(true) = nucleo::geradora_cancelavel(&tx, instalacao, cenario, numero) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if tx.commit().is_err() {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    Resposta::html(pagina(numero))
}
