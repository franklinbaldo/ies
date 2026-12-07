//! R479: receptor sintético de conclusão individual; candidato após #958.
//! Contrato do formulário REDUZIDO da bancada, não os 20 pares da fixture UnB.
//! Publicação da oferta e filtro ficam na rota de listagem; POST separado.
use crate::{Estado, Resposta, protocolo_sintetico::INFRA_HASH};
use iesei::{blocos, instalacao::Instalacao};
use rusqlite::Connection;

pub(crate) const ACAO: &str = "bloco_assinatura_concluir_sintetico";
const LISTA: &str = "bloco_assinatura_listar";
const ORIGEM: &str = "https://sei.test/sei";
const FIXOS: [(&str, &str); 11] = [
    ("hdnInfraTipoPagina", "1"),
    ("hdnInfraPaginaAtual", "0"),
    ("hdnMeusBlocos", "T"),
    ("hdnInfraItensSelecionados", ""),
    ("txtPalavrasPesquisaBloco", ""),
    ("selGrupoBloco", ""),
    ("selUnidadeGeradora", ""),
    ("chkSinEstadoGerado", "on"),
    ("chkSinEstadoDisponibilizado", "on"),
    ("chkSinEstadoRecebido", "on"),
    ("chkSinEstadoRetornado", "on"),
];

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

pub(super) fn numero_do_pedido(corpo: &str) -> Option<&str> {
    let pares = crate::processo_envio::pares(corpo)?;
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    if pares.len() != FIXOS.len() + 1
        || !FIXOS
            .iter()
            .all(|(nome, valor)| campo(nome) == Some(*valor))
    {
        return None;
    }
    // Somente dígitos ASCII literais, como produz o formulário sintético.
    // Não normalizar 007 para 7, nem aceitar seleção coletiva.
    campo("hdnInfraItemId").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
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
    let Some(numero) = numero_do_pedido(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match blocos::concluir_gerado(banco, instalacao, cenario, numero) {
        Ok(true) => {
            Resposta::redirecionar(format!("controlador.php?acao={LISTA}&acao_origem={ACAO}"))
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn corpo(numero: &str) -> String {
        let mut pares = FIXOS
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>();
        pares.push(format!("hdnInfraItemId={numero}"));
        pares.join("&")
    }

    #[test]
    fn contrato_singular_preserva_id_lexical() {
        assert_eq!(numero_do_pedido(&corpo("007")), Some("007"));
        assert_eq!(numero_do_pedido(&corpo("7")), Some("7"));
        for id in ["", "7.0", "%30%30%37", "7+0", "-7"] {
            assert_eq!(numero_do_pedido(&corpo(id)), None);
        }
        for extra in [
            "&hdnInfraItemId=7",
            "&chkInfraItem007=on",
            "&sbmPesquisar=Pesquisar",
        ] {
            assert_eq!(numero_do_pedido(&(corpo("007") + extra)), None);
        }
        assert_eq!(
            numero_do_pedido(
                &corpo("007").replace("hdnInfraItensSelecionados=", "hdnInfraItensSelecionados=7")
            ),
            None
        );
    }

    #[test]
    fn consulta_sintetica_nao_carrega_id_nem_acao_alternativa() {
        let alvo =
            format!("/sei/controlador.php?acao={ACAO}&acao_origem={LISTA}&infra_hash={INFRA_HASH}");
        assert!(consulta_valida(&alvo));
        assert!(!consulta_valida(&(alvo.clone() + "&id_bloco=7")));
        assert!(!consulta_valida(&alvo.replace(LISTA, ACAO)));
        assert!(!consulta_valida(&alvo.replace("/sei/", "/outra/")));
    }

    #[test]
    fn rota_conclui_so_o_alvo_lexical_e_nao_repete_escrita() {
        use iesei::blocos::{Linha, Pagina, Tipo, guardar, ler};
        let mut banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        let original = Pagina {
            tipo: Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            linhas: ["007", "7"]
                .into_iter()
                .map(|numero| Linha {
                    numero: numero.into(),
                    estado: "Gerado".into(),
                    descricao: format!("Bloco {numero}"),
                })
                .collect(),
        };
        guardar(&mut banco, &origem, "u", &original).unwrap();
        guardar(&mut banco, &origem, "v", &original).unwrap();
        let alvo =
            format!("/sei/controlador.php?acao={ACAO}&acao_origem={LISTA}&infra_hash={INFRA_HASH}");
        let pedido = corpo("007");
        let chamar = |metodo, dados: &str| {
            crate::rotas::responder(metodo, &alvo, dados.as_bytes(), &banco, &origem, "u")
        };
        assert_eq!(chamar("GET", "").estado, Estado::MetodoNaoPermitido);
        let coletivo = pedido.replace("hdnInfraItensSelecionados=", "hdnInfraItensSelecionados=7");
        assert_eq!(chamar("POST", &coletivo).estado, Estado::RequisicaoInvalida);
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(original.clone())
        );
        let resposta = chamar("POST", &pedido);
        assert_eq!(
            resposta.localizacao.as_deref(),
            Some(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem=bloco_assinatura_concluir_sintetico"
            )
        );
        let mut esperado = original.clone();
        "Concluído".clone_into(&mut esperado.linhas[0].estado);
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado.clone())
        );
        assert_eq!(
            ler(&banco, &origem, "v", Tipo::Assinatura).unwrap(),
            Some(original)
        );
        assert_eq!(chamar("POST", &pedido).estado, Estado::DadosInsuficientes);
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado)
        );
    }
}
