//! Hipótese sintética: o POST original GO não está disponível.
use super::*;

const A: &str = "Ação + &";
const B: &str = "Acao + &";
const EXATA: &str = "\"Ação + &\"";
const ZERO: &str = "zero explícito";
const DESCONHECIDO: &str = "sem observação";

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    // As identidades 3001..3011 já foram gravadas por preparar_paginas.
    for (termo, q, numero, posicoes) in [
        ("", A, 1u32, [1, 2]),
        ("", A, 2, [3, 4]),
        ("", B, 1, [5, 6]),
        ("", EXATA, 1, [1, 2]),
        ("", EXATA, 2, [3, 4]),
        (TERMO_PAGINADO, A, 1, [7, 8]),
        (TERMO_PAGINADO, A, 2, [9, 10]),
    ] {
        let inicio = u64::from(numero - 1) * 2 + 1;
        let pagina = PaginaObservada {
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
        };
        pesquisa_documento::registrar_pagina(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                termo,
                q,
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            },
            &pagina,
        )
        .unwrap();
    }
    for (termo, q) in [("", ZERO), (TERMO_PAGINADO, B)] {
        pesquisa_documento::registrar_sem_resultado(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                termo,
                q,
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            },
        )
        .unwrap();
    }
}

pub(super) fn verificar_wire(corpo: &[u8], termo: &str, q: &str, tipo: &str, deslocamento: u64) {
    // Oráculo independente do parser anti-IES; não substitui a resposta.
    let campos: Vec<_> = form_urlencoded::parse(corpo).collect();
    let unico = |nome: &str, valor: &str| {
        let encontrados: Vec<_> = campos
            .iter()
            .filter(|(chave, _)| chave.as_ref() == nome)
            .map(|(_, v)| v.as_ref())
            .collect();
        assert_eq!(encontrados, vec![valor], "campo {nome}");
    };
    unico("rdoPesquisarEm", "D");
    unico("txtProtocoloPesquisa", termo);
    if q.is_empty() {
        let textos: Vec<_> = campos
            .iter()
            .filter(|(chave, _)| chave.as_ref() == "q")
            .map(|(_, v)| v.as_ref())
            .collect();
        assert!(textos.is_empty() || textos == [""], "q: {textos:?}");
    } else {
        unico("q", q);
    }
    for (nome, esperado) in [
        ("chkSinDocumentosGerados", tipo != "externos"),
        ("chkSinDocumentosRecebidos", tipo != "gerados"),
    ] {
        let valores: Vec<_> = campos
            .iter()
            .filter(|(chave, _)| chave.as_ref() == nome)
            .map(|(_, v)| v.as_ref())
            .collect();
        if esperado {
            assert_eq!(valores, ["S"], "{nome}");
        } else {
            assert!(valores.is_empty(), "{nome}: {valores:?}");
        }
    }
    unico("selOrgaoPesquisa[]", "0");
    unico("hdnInicio", &deslocamento.to_string());
}

fn busca(q: &'static str, pagina: Option<&str>) -> Output {
    busca_com("", q, pagina)
}

fn busca_com(termo: &'static str, q: &'static str, pagina: Option<&str>) -> Output {
    let pasta = Pasta::nova();
    let mut args = vec!["--json", "documento", "buscar", "--texto", q];
    if !termo.is_empty() {
        args.push(termo);
    }
    if let Some(pagina) = pagina {
        args.extend(["--pagina", pagina]);
    }
    executar_com_estado(&pasta, &args, EstadoDeBusca::TextoDocumental(termo, q))
}

#[test]
fn frase_exata_envia_aspas_no_post_inicial_e_na_pagina() {
    for texto in [A, EXATA] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &[
                "--json",
                "documento",
                "buscar",
                "--texto",
                texto,
                "--frase-exata",
                "--pagina",
                "2",
            ],
            EstadoDeBusca::TextoDocumental("", EXATA),
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["texto"], EXATA);
        assert_eq!(json["faixa_observada"]["inicio"], 3);
        assert_eq!(json["documentos"][0]["numero_sei"], "0005003");
    }
}

#[test]
fn coortes_textuais_com_mesmo_total_preservam_identidades_e_pagina() {
    for (q, pagina, inicio, numeros, nups) in [
        (
            A,
            None,
            1,
            ["0005001", "0005002"],
            ["00002.000001/2026-00", "00002.000002/2026-00"],
        ),
        (
            A,
            Some("2"),
            3,
            ["0005003", "0005004"],
            ["00002.000003/2026-00", "00002.000004/2026-00"],
        ),
        (
            B,
            None,
            1,
            ["0005005", "0005006"],
            ["00002.000005/2026-00", "00002.000006/2026-00"],
        ),
    ] {
        let saida = busca(q, pagina);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["resultado"], "lista");
        assert_eq!(json["termo"], "");
        assert_eq!(json["texto"], q);
        assert_eq!(json["unidade"], "TESTE");
        assert_eq!(json["origem"], "web");
        assert_eq!(json["total_declarado"], 4);
        assert_eq!(
            json["faixa_observada"],
            serde_json::json!({"inicio": inicio, "fim": inicio + 1})
        );
        assert_eq!(json["linhas_ausentes_da_faixa"], 0);
        let documentos = json["documentos"].as_array().unwrap();
        assert_eq!(documentos.len(), 2);
        for (i, documento) in documentos.iter().enumerate() {
            assert_eq!(documento["numero_sei"], numeros[i]);
            assert_eq!(documento["processo"], nups[i]);
        }
    }
}

#[test]
fn texto_zero_explicito_nao_e_desconhecido_nem_pagina_ausente() {
    let zero = busca(ZERO, None);
    assert_eq!(zero.status.code(), Some(0));
    let json: Value = serde_json::from_slice(&zero.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["texto"], ZERO);
    assert_eq!(json["total_declarado"], 0);
    assert_eq!(json["documentos"].as_array().unwrap().len(), 0);
    let pasta = Pasta::nova();
    let humana = executar_com_estado(
        &pasta,
        &["documento", "buscar", "--texto", ZERO],
        EstadoDeBusca::TextoDocumental("", ZERO),
    );
    assert_eq!(humana.status.code(), Some(0));
    let exibido = String::from_utf8(humana.stdout).unwrap();
    assert!(exibido.contains(&format!("Texto livre: {ZERO:?}")));
    assert!(exibido.contains("pesquisa em documentos por filtros na unidade TESTE"));
    assert!(!exibido.contains("pesquisa em documentos de \"\""));
    assert!(exibido.contains("não prova inexistência"));
    for (q, pagina) in [(DESCONHECIDO, None), (B, Some("2"))] {
        let saida = busca(q, pagina);
        assert_eq!(saida.status.code(), Some(1));
        assert_eq!(saida.stdout, b"");
    }
}

#[test]
fn texto_e_protocolo_isolam_coorte_pagina_zero_e_desconhecido() {
    for (pagina, inicio, numeros) in [
        (None, 1, ["0005007", "0005008"]),
        (Some("2"), 3, ["0005009", "0005010"]),
    ] {
        let saida = busca_com(TERMO_PAGINADO, A, pagina);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["resultado"], "lista");
        assert_eq!(json["termo"], TERMO_PAGINADO);
        assert_eq!(json["texto"], A);
        assert_eq!(json["total_declarado"], 4);
        assert_eq!(
            json["faixa_observada"],
            serde_json::json!({"inicio": inicio, "fim": inicio + 1})
        );
        let documentos = json["documentos"].as_array().unwrap();
        assert_eq!(documentos.len(), 2);
        for (documento, numero) in documentos.iter().zip(numeros) {
            assert_eq!(documento["numero_sei"], numero);
        }
    }
    let zero = busca_com(TERMO_PAGINADO, B, None);
    assert_eq!(zero.status.code(), Some(0));
    let json: Value = serde_json::from_slice(&zero.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["termo"], TERMO_PAGINADO);
    assert_eq!(json["texto"], B);
    assert_eq!(json["total_declarado"], 0);
    assert_eq!(
        json["documentos"].as_array().unwrap().as_slice(),
        &[] as &[Value]
    );

    // Um número exato conhecido, ou um texto conhecido isoladamente,
    // não autoriza inferir o resultado da combinação não observada.
    let desconhecido = busca_com("0005001", A, None);
    assert_eq!(desconhecido.status.code(), Some(1));
    assert_eq!(desconhecido.stdout, [] as [u8; 0]);
}
