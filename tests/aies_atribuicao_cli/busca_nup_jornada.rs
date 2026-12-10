//! Busca processual exata seguida de prévia e confirmação da atribuição.
use super::*;

#[derive(Debug)]
struct Medicao {
    indice: ModoDoIndice,
    busca_ok: bool,
    busca: u64,
    resultado: String,
    processo: String,
    previa_ok: bool,
    previa: u64,
    confirmacao_ok: bool,
    confirmado: bool,
    confirmacao: u64,
    total: usize,
    eventos: Vec<String>,
    unidades: usize,
    estado: String,
}

#[test]
fn busca_nup_reaproveita_oferta_na_previa_e_confirmacao_de_atribuicao() {
    let medicoes: Vec<_> = [ModoDoIndice::Desligado, ModoDoIndice::Vazio]
        .into_iter()
        .map(|indice| {
            let (busca, previa, confirmacao, eventos, unidades, estado) =
                executar_jornada_com_busca_nup(indice);
            let json_busca: serde_json::Value =
                serde_json::from_slice(&busca.stdout).unwrap_or_default();
            let json_previa: serde_json::Value =
                serde_json::from_slice(&previa.stdout).unwrap_or_default();
            let json_confirmacao: serde_json::Value =
                serde_json::from_slice(&confirmacao.stdout).unwrap_or_default();
            Medicao {
                indice,
                busca_ok: busca.status.success(),
                busca: json_busca["requisicoes"].as_u64().unwrap_or_default(),
                resultado: json_busca["resultado"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                processo: json_busca["processo"]["id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                previa_ok: previa.status.success(),
                previa: json_previa["requisicoes"].as_u64().unwrap_or_default(),
                confirmacao_ok: confirmacao.status.success(),
                confirmado: json_confirmacao["confirmado"].as_bool().unwrap_or_default(),
                confirmacao: json_confirmacao["requisicoes"].as_u64().unwrap_or_default(),
                total: eventos.len(),
                eventos,
                unidades,
                estado,
            }
        })
        .collect();

    for medida in &medicoes {
        println!(
            "{:?}: busca={} ({}; ID {}), prévia={}, confirmação={} (confirmado={}), total={}",
            medida.indice,
            medida.busca,
            medida.resultado,
            medida.processo,
            medida.previa,
            medida.confirmacao,
            medida.confirmado,
            medida.total,
        );
        assert!(
            medida.busca_ok && medida.previa_ok && medida.confirmacao_ok,
            "{:?}: {:?}",
            medida.indice,
            medida.eventos
        );
        assert_eq!(medida.busca, 3, "{:?}", medida.eventos);
        assert_eq!(medida.resultado, "processo_unico", "{:?}", medida.eventos);
        assert_eq!(medida.processo, "10", "{:?}", medida.eventos);
        assert!(medida.confirmado, "{:?}", medida.eventos);
        assert_eq!(medida.unidades, 1, "{:?}", medida.eventos);
        assert_eq!(medida.estado, "aluno2", "{:?}", medida.eventos);
        assert_eq!(
            medida
                .eventos
                .iter()
                .filter(|evento| evento.as_str() == "POST protocolo_pesquisar")
                .count(),
            1,
            "uma busca pelo NUP: {:?}",
            medida.eventos
        );
        assert_eq!(
            medida
                .eventos
                .iter()
                .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
                .count(),
            1,
            "um POST mutador: {:?}",
            medida.eventos
        );
        let inicio_confirmacao = 3 + medida.previa as usize;
        assert_eq!(
            medida.eventos[inicio_confirmacao + medida.confirmacao as usize - 1],
            "GET procedimento_visualizar",
            "a releitura da árvore após o POST deve ser independente: {:?}",
            medida.eventos
        );
        assert_eq!(
            medida.total,
            3 + medida.previa as usize + medida.confirmacao as usize,
            "{:?}",
            medida.eventos
        );
    }

    let observados: Vec<_> = medicoes
        .iter()
        .map(|medida| {
            (
                medida.indice,
                medida.busca,
                medida.previa,
                medida.confirmacao,
                medida.total,
            )
        })
        .collect();
    assert_eq!(
        observados,
        [
            (ModoDoIndice::Desligado, 3, 5, 7, 15),
            (ModoDoIndice::Vazio, 3, 4, 5, 12),
        ],
        "busca, prévia, confirmação e total com trilhas observadas: {medicoes:#?}"
    );
}

