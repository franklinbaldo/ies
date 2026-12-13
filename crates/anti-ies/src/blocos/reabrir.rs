//! Reabertura individual de assinatura exclusivamente na bancada sintética.
use crate::{Estado, Resposta, protocolo_sintetico::INFRA_HASH};
use iesei::{
    blocos::{self, Tipo},
    instalacao::Instalacao,
};
use rusqlite::Connection;

pub(crate) const ACAO: &str = "bloco_assinatura_reabrir_sintetico";

fn pedido(alvo: &str) -> Option<(Tipo, &str)> {
    let (caminho, consulta) = alvo.split_once('?')?;
    let pares = crate::processo_envio::pares(consulta)?;
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    if caminho != "/sei/controlador.php"
        || pares.len() != 4
        || campo("acao") != Some(ACAO)
        || campo("infra_hash") != Some(INFRA_HASH)
    {
        return None;
    }
    let tipo = campo("acao_origem").and_then(Tipo::da_acao)?;
    let numero =
        campo("id_bloco").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))?;
    Some((tipo, numero))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if !corpo.is_empty() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some((tipo, numero)) = pedido(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match blocos::reabrir_concluido_tipo(banco, instalacao, cenario, tipo, numero) {
        Ok(true) => Resposta::redirecionar(format!(
            "controlador.php?acao={}&acao_origem={ACAO}",
            tipo.acao()
        )),
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use iesei::blocos::{Linha, Pagina, Tipo, guardar, ler};

    const LISTA: &str = "bloco_assinatura_listar";

    fn alvo(numero: &str) -> String {
        format!(
            "/sei/controlador.php?acao={ACAO}&acao_origem={LISTA}&id_bloco={numero}&infra_hash={INFRA_HASH}"
        )
    }

    #[test]
    fn rota_reabre_apenas_id_lexical_concluido_e_nao_repete() {
        let mut banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let original = Pagina {
            tipo: Tipo::Assinatura,
            total: 3,
            faixa: Some((1, 3)),
            linhas: [("007", "Concluído"), ("7", "Concluído"), ("8", "Gerado")]
                .into_iter()
                .map(|(numero, estado)| Linha {
                    numero: numero.into(),
                    estado: estado.into(),
                    descricao: format!("Bloco {numero}"),
                })
                .collect(),
        };
        guardar(&mut banco, &origem, "u", &original).unwrap();
        guardar(&mut banco, &origem, "v", &original).unwrap();
        let pedido = alvo("007");
        let chamar = |metodo: &str, url: &str, dados: &[u8]| {
            crate::rotas::responder(metodo, url, dados, &banco, &origem, "u")
        };
        assert_eq!(
            chamar("POST", &pedido, b"").estado,
            Estado::MetodoNaoPermitido
        );
        assert_eq!(
            chamar("GET", &(pedido.clone() + "&id_bloco=7"), b"").estado,
            Estado::RequisicaoInvalida
        );
        assert_eq!(
            chamar("GET", &pedido, b"id_bloco=7").estado,
            Estado::RequisicaoInvalida
        );
        assert_eq!(
            chamar("GET", &alvo("8"), b"").estado,
            Estado::DadosInsuficientes
        );
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(original.clone())
        );
        let resposta = chamar("GET", &pedido, b"");
        assert_eq!(
            resposta.localizacao.as_deref(),
            Some(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem=bloco_assinatura_reabrir_sintetico"
            )
        );
        let mut esperado = original.clone();
        "Gerado".clone_into(&mut esperado.linhas[0].estado);
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado.clone())
        );
        assert_eq!(
            ler(&banco, &origem, "v", Tipo::Assinatura).unwrap(),
            Some(original)
        );
        assert_eq!(
            chamar("GET", &pedido, b"").estado,
            Estado::DadosInsuficientes
        );
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado)
        );
    }
}
