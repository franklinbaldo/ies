//! Exclusão singular de bloco vazio na bancada, não wire externo.
use crate::{Estado, Resposta, protocolo_sintetico::INFRA_HASH};
use iesei::{blocos, instalacao::Instalacao};
use rusqlite::Connection;

const ORIGEM: &str = "https://sei.test/sei";
const LISTA: &str = "bloco_assinatura_listar";
pub(crate) const ACAO: &str = "bloco_assinatura_excluir_sintetico";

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
    match blocos::excluir_vazio(banco, instalacao, cenario, numero) {
        Ok(true) => {
            Resposta::redirecionar(format!("controlador.php?acao={LISTA}&acao_origem={ACAO}"))
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::blocos::{Pagina, Tipo, acrescentar_assinatura, guardar, ler};

    #[test]
    fn oferta_sem_escrita_e_exclusao_singular() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        iesei::banco_cassettes::iniciar(&db).unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        for cenario in ["a", "b"] {
            guardar(
                &mut db,
                &origem,
                cenario,
                &Pagina {
                    tipo: Tipo::Assinatura,
                    total: 0,
                    faixa: None,
                    linhas: vec![],
                },
            )
            .unwrap();
            acrescentar_assinatura(&db, &origem, cenario, "Alvo").unwrap();
        }
        let lista = format!("/sei/controlador.php?acao={LISTA}&infra_hash={INFRA_HASH}");
        let alvo =
            format!("/sei/controlador.php?acao={ACAO}&acao_origem={LISTA}&infra_hash={INFRA_HASH}");
        let corpo = "hdnInfraTipoPagina=1&hdnInfraPaginaAtual=0&hdnMeusBlocos=T&hdnInfraItensSelecionados=&txtPalavrasPesquisaBloco=&selGrupoBloco=&selUnidadeGeradora=&chkSinEstadoGerado=on&chkSinEstadoDisponibilizado=on&chkSinEstadoRecebido=on&chkSinEstadoRetornado=on&hdnInfraItemId=1";
        let chamar = |metodo, rota: &str, dados: &str| {
            crate::rotas::responder(metodo, rota, dados.as_bytes(), &db, &origem, "a")
        };
        let mudancas = db.total_changes();
        let oferta = chamar("GET", &lista, "");
        assert_eq!(oferta.estado, Estado::Ok);
        assert!(oferta.corpo.contains(ACAO));
        assert_eq!(chamar("GET", &alvo, "").estado, Estado::MetodoNaoPermitido);
        assert_eq!(
            chamar("POST", &alvo, &format!("{corpo}&hdnInfraItemId=2")).estado,
            Estado::RequisicaoInvalida
        );
        assert_eq!(db.total_changes(), mudancas);
        let resposta = chamar("POST", &alvo, corpo);
        assert_eq!(
            resposta.localizacao.as_deref(),
            Some(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem=bloco_assinatura_excluir_sintetico"
            )
        );
        let depois = db.total_changes();
        let releitura = chamar("GET", &lista, "");
        assert_eq!(releitura.estado, Estado::Ok);
        assert!(!releitura.corpo.contains(ACAO));
        assert_eq!(
            ler(&db, &origem, "a", Tipo::Assinatura)
                .unwrap()
                .unwrap()
                .total,
            0
        );
        assert_eq!(
            ler(&db, &origem, "b", Tipo::Assinatura)
                .unwrap()
                .unwrap()
                .total,
            1
        );
        assert_eq!(
            chamar("POST", &alvo, corpo).estado,
            Estado::DadosInsuficientes
        );
        assert_eq!(db.total_changes(), depois);
        assert_eq!(
            acrescentar_assinatura(&db, &origem, "a", "Novo").unwrap(),
            "2"
        );
    }
}
