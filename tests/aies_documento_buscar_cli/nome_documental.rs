//! Hipótese sintética: coortes independentes por nome na árvore, não replay live.
use super::*;

const Q: &str = "Ação + &";

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for (termo, q, nome_na_arvore, numero, posicoes) in [
        ("", "", "007", 1u32, [5, 6]),
        ("", "", "007", 2, [3, 4]),
        ("", "", "7", 1, [7, 8]),
        (TERMO_PAGINADO, Q, "12/2026", 1, [1, 2]),
        (TERMO_PAGINADO, Q, "12/2026", 2, [3, 4]),
        ("", "", "é +&", 1, [9, 10]),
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
                nome_na_arvore,
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            },
            &pagina,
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
            q: "",
            numero_proprio: "",
            nome_na_arvore: "0",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
}

pub(super) fn verificar_nome(corpo: &[u8], esperado: &str) {
    // Parser independente do anti-IES: não infere a identidade pelo resultado.
    let campos: Vec<_> = form_urlencoded::parse(corpo).collect();
    let valores: Vec<_> = campos
        .iter()
        .filter(|(chave, _)| chave.as_ref() == "txtNomeArvoreDocumentoPesquisa")
        .map(|(_, valor)| valor.as_ref())
        .collect();
    if esperado.is_empty() {
        assert!(valores.is_empty() || valores == [""], "nome: {valores:?}");
    } else {
        assert_eq!(valores, [esperado]);
    }
}

fn busca(
    termo: &'static str,
    q: &'static str,
    numero: &'static str,
    pagina: Option<&str>,
) -> Output {
    let pasta = Pasta::nova();
    let mut args = vec!["--json", "documento", "buscar", "--nome-na-arvore", numero];
    if !termo.is_empty() {
        args.push(termo);
    }
    if !q.is_empty() {
        args.extend(["--texto", q]);
    }
    if let Some(pagina) = pagina {
        args.extend(["--pagina", pagina]);
    }
    executar_com_estado(
        &pasta,
        &args,
        EstadoDeBusca::NomeDocumental(termo, q, numero),
    )
}

#[test]
fn nome_na_arvore_isola_identidades_e_paginacao() {
    for (termo, q, numero, pagina, inicio, esperados) in [
        ("", "", "007", None, 1, ["0005005", "0005006"]),
        ("", "", "007", Some("2"), 3, ["0005003", "0005004"]),
        ("", "", "7", None, 1, ["0005007", "0005008"]),
        (
            TERMO_PAGINADO,
            Q,
            "12/2026",
            None,
            1,
            ["0005001", "0005002"],
        ),
        (
            TERMO_PAGINADO,
            Q,
            "12/2026",
            Some("2"),
            3,
            ["0005003", "0005004"],
        ),
        ("", "", "é +&", None, 1, ["0005009", "0005010"]),
    ] {
        let saida = busca(termo, q, numero, pagina);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["resultado"], "lista");
        assert_eq!(json["termo"], termo);
        assert_eq!(json["nome_na_arvore"], numero);
        if q.is_empty() {
            assert!(json.get("texto").is_none());
        } else {
            assert_eq!(json["texto"], q);
        }
        assert_eq!(json["total_declarado"], 4);
        assert_eq!(
            json["faixa_observada"],
            serde_json::json!({"inicio": inicio, "fim": inicio + 1})
        );
        assert_eq!(json["requisicoes"], if pagina.is_some() { 4 } else { 3 });
        let documentos = json["documentos"].as_array().unwrap();
        assert_eq!(documentos.len(), 2);
        for (documento, esperado) in documentos.iter().zip(esperados) {
            assert_eq!(documento["numero_sei"], esperado);
        }
    }
}

#[test]
fn nome_na_arvore_zero_nao_e_desconhecido_ou_fallback() {
    let zero = busca("", "", "0", None);
    assert_eq!(zero.status.code(), Some(0));
    let json: Value = serde_json::from_slice(&zero.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["nome_na_arvore"], "0");
    assert_eq!(json["total_declarado"], 0);
    assert!(json["documentos"].as_array().unwrap().is_empty());
    for (termo, q, numero, pagina) in [
        ("", "", "0007", None),
        ("", "", "7", Some("2")),
        ("0005001", "", "007", None),
        (TERMO_PAGINADO, Q, "007", None),
    ] {
        let saida = busca(termo, q, numero, pagina);
        assert_eq!(saida.status.code(), Some(1));
        assert_eq!(saida.stdout, b"");
    }
}

#[test]
fn nome_na_arvore_humano_preserva_zeros() {
    let pasta = Pasta::nova();
    let saida = executar_com_estado(
        &pasta,
        &["documento", "buscar", "--nome-na-arvore", "007"],
        EstadoDeBusca::NomeDocumental("", "", "007"),
    );
    assert_eq!(saida.status.code(), Some(0));
    assert!(
        String::from_utf8(saida.stdout)
            .unwrap()
            .contains("Nome na árvore: \"007\"")
    );
}
