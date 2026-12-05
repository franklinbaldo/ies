//! Formulário de retorno exclusivamente sintético. Não reproduz o POST original.
use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::{blocos, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior};

const ORIGEM: &str = "https://sei.test/sei";
pub(crate) const ACAO: &str = "bloco_assinatura_devolver_sintetico";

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
        && campo("sbmDevolverBloco").as_deref() == Some("Devolver")
}

fn pagina(numero: &str) -> String {
    let numero = escapar(numero);
    format!(
        "<html><body><form id='frmBlocoDevolverSintetico' method='post' action='controlador.php?acao={ACAO}&amp;acao_origem={ACAO}&amp;id_bloco={numero}&amp;infra_hash={INFRA_HASH}'>\
         <input type='hidden' name='hdnIdBloco' value='{numero}'>\
         <button type='submit' name='sbmDevolverBloco' value='Devolver'>Devolver</button></form></body></html>"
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
        return match blocos::devolver_vinculado(banco, instalacao, cenario, numero) {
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
    if !matches!(
        blocos::devolucao_oferecida(&tx, instalacao, cenario, numero),
        Ok(true)
    ) || tx.commit().is_err()
    {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    Resposta::html(pagina(numero))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consulta_e_formulario_preservam_identidade_lexical() {
        let alvo = format!(
            "/sei/controlador.php?acao={ACAO}&acao_origem={ACAO}&id_bloco=007&infra_hash={INFRA_HASH}"
        );
        assert_eq!(numero_da_consulta(&alvo, true), Some("007"));
        assert_eq!(numero_da_consulta(&alvo, false), None);
        assert_eq!(numero_da_consulta(&(alvo + "&id_bloco=7"), true), None);
        assert!(pedido("hdnIdBloco=007&sbmDevolverBloco=Devolver", "007"));
        assert!(!pedido("hdnIdBloco=7&sbmDevolverBloco=Devolver", "007"));
        assert!(!pedido(
            "hdnIdBloco=007&sbmDevolverBloco=Devolver&x=1",
            "007"
        ));
    }
}
