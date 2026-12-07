use super::*;
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_avancada_documental::{Criterios, guardar_zero};
use iesei::pesquisa_processo::{Orgao, registrar_orgaos};

const POST: &str = include_str!("../fixtures/pesquisa-avancada-go-documentos-gerados.form");

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    registrar_orgaos(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        &[
            Orgao {
                id: "0".into(),
                nome: "Todos".into(),
                selecionado: true,
            },
            Orgao {
                id: "28".into(),
                nome: "ABC".into(),
                selecionado: false,
            },
        ],
    )
    .unwrap();
    guardar_zero(
        banco,
        Escopo {
            instalacao,
            cenario: CENARIO,
            unidade: &unidade,
        },
        Criterios {
            orgaos: &["28"],
            q: "contrato",
            de: "01/12/2026",
            ate: "06/12/2026",
            restringe: true,
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
}

pub(super) fn verificar_wire(cabecalho: &str, corpo: &[u8]) {
    assert!(cabecalho.starts_with("POST /sei/controlador.php?"));
    assert!(cabecalho.contains("acao=protocolo_pesquisar"));
    assert_eq!(
        avancada::filtro_efetivo(corpo),
        avancada::filtro_efetivo(POST.as_bytes())
    );
}

#[test]
fn pesquisa_avancada_goias_cli_documentos_gerados_zero() {
    let pasta = Pasta::nova();
    let saida = executar_com_estado(
        &pasta,
        &[
            "--json",
            "documento",
            "buscar",
            "--texto",
            "contrato",
            "--tipo-documental",
            "gerados",
            "--orgao-gerador",
            "ABC",
            "--restringir-orgao",
            "--tipo-data",
            "geracao",
            "--de",
            "01/12/2026",
            "--ate",
            "06/12/2026",
        ],
        EstadoDeBusca::AvancadaDocumental,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["total_declarado"], 0);
}
