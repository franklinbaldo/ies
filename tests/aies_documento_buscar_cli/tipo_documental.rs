//! Hipótese sintética: identidade da coorte inclui gerados/externos.
use super::*;

const Q: &str = "escopo";
const ZERO: &str = "zero por escopo";

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for (tipo, numero, posicoes) in [
        ("gerados", 1u32, [1, 2]),
        ("gerados", 2, [3, 4]),
        ("externos", 1, [5, 6]),
        ("ambos", 1, [7, 8]),
    ] {
        let inicio = u64::from(numero - 1) * 2 + 1;
        pesquisa_documento::registrar_pagina(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                termo: "",
                q: Q,
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: tipo,
                descricao: "",
                observacao: "",
            },
            &PaginaObservada {
                pagina: numero,
                inicio,
                fim: inicio + 1,
                total_declarado: 4,
                linhas: posicoes
                    .into_iter()
                    .map(|posicao| LinhaPaginada {
                        id_documento: (3000 + posicao).to_string(),
                        rotulo: format!("Despacho {posicao}"),
                        unidade: Some("TESTE".into()),
                        inclusao: Some("12/10/2026".into()),
                        id_anexo: None,
                    })
                    .collect(),
            },
        )
        .unwrap();
    }
    pesquisa_documento::registrar_sem_resultado(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios {
            termo: "",
            q: ZERO,
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "gerados",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
}

fn busca(termo: &'static str, q: &'static str, tipo: &'static str, pagina: Option<&str>) -> Output {
    let pasta = Pasta::nova();
    let mut args = vec!["--json", "documento", "buscar", "--tipo-documental", tipo];
    if !termo.is_empty() {
        args.push(termo);
    }
    if !q.is_empty() {
        args.extend(["--texto", q]);
    }
    if let Some(pagina) = pagina {
        args.extend(["--pagina", pagina]);
    }
    executar_com_estado(&pasta, &args, EstadoDeBusca::TipoDocumental(termo, q, tipo))
}

#[test]
fn escopos_documentais_isolam_paginas_e_identidades() {
    for (tipo, pagina, inicio, esperados) in [
        ("gerados", None, 1, ["0005001", "0005002"]),
        ("gerados", Some("2"), 3, ["0005003", "0005004"]),
        ("externos", None, 1, ["0005005", "0005006"]),
        ("ambos", None, 1, ["0005007", "0005008"]),
    ] {
        let saida = busca("", Q, tipo, pagina);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["tipo_documental"], tipo);
        assert_eq!(json["resultado"], "lista");
        assert_eq!(json["total_declarado"], 4);
        assert_eq!(json["requisicoes"], if pagina.is_some() { 4 } else { 3 });
        assert_eq!(
            json["faixa_observada"],
            serde_json::json!({"inicio": inicio, "fim": inicio + 1})
        );
        let documentos = json["documentos"].as_array().unwrap();
        assert_eq!(documentos.len(), 2);
        for (documento, esperado) in documentos.iter().zip(esperados) {
            assert_eq!(documento["numero_sei"], esperado);
        }
    }
}

#[test]
fn escopo_zero_nao_autoriza_outro_escopo_ou_protocolo_exato() {
    let zero = busca("", ZERO, "gerados", None);
    assert_eq!(zero.status.code(), Some(0));
    let json: Value = serde_json::from_slice(&zero.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["tipo_documental"], "gerados");
    assert_eq!(json["total_declarado"], 0);
    for (termo, q, tipo, pagina) in [
        ("", ZERO, "externos", None),
        ("", ZERO, "ambos", None),
        ("", Q, "externos", Some("2")),
        ("0005001", "", "gerados", None),
    ] {
        let saida = busca(termo, q, tipo, pagina);
        assert_eq!(saida.status.code(), Some(1));
        assert!(saida.stdout.is_empty());
    }
}
