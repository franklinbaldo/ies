//! Hipótese sintética: o POST original GO não está disponível.
use super::*;

const A: &str = "Ação + &";
const B: &str = "Acao + &";
const ZERO: &str = "zero explícito";
const DESCONHECIDO: &str = "sem observação";

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    // As identidades 3001..3011 já foram gravadas por preparar_paginas.
    for (q, numero, posicoes) in [(A, 1u32, [1, 2]), (A, 2, [3, 4]), (B, 1, [5, 6])] {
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
            Criterios { termo: "", q },
            &pagina,
        )
        .unwrap();
    }
    pesquisa_documento::registrar_sem_resultado(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios { termo: "", q: ZERO },
    )
    .unwrap();
}

pub(super) fn verificar_wire(corpo: &[u8], q: &str, deslocamento: u64) {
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
    unico("txtProtocoloPesquisa", "");
    unico("q", q);
    unico("chkSinDocumentosGerados", "S");
    unico("chkSinDocumentosRecebidos", "S");
    unico("selOrgaoPesquisa[]", "0");
    unico("hdnInicio", &deslocamento.to_string());
}

fn busca(q: &'static str, pagina: Option<&str>) -> Output {
    let pasta = Pasta::nova();
    let mut args = vec!["--json", "documento", "buscar", "--texto", q];
    if let Some(pagina) = pagina {
        args.extend(["--pagina", pagina]);
    }
    executar_com_estado(&pasta, &args, EstadoDeBusca::TextoDocumental(q))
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
        EstadoDeBusca::TextoDocumental(ZERO),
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
        assert!(saida.stdout.is_empty());
    }
}
