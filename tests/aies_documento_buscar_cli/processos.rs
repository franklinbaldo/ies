//! E2E sintético, sem alegação de paridade externa.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_processo::{
    Criterios, Pagina, registrar_pagina, registrar_sem_resultado, registrar_tipo,
};

pub(super) fn preparar_paginas(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    registrar_tipo(banco, instalacao, CENARIO, &unidade, "73", "Administrativo").unwrap();
    let criterios = Criterios {
        tipo_id: "73",
        de: "01/01/2026",
        ate: "31/01/2026",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    for n in 1..=5 {
        registrar_processo(
            banco,
            instalacao,
            CENARIO,
            &Processo {
                id: n.to_string(),
                nup: format!("00002.{n:06}/2026-00"),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
    }
    for pagina in [
        Pagina {
            numero: 1,
            inicio: 1,
            fim: 2,
            total: 6,
            ids: vec!["1".into(), "2".into()],
        },
        Pagina {
            numero: 2,
            inicio: 3,
            fim: 4,
            total: 6,
            ids: vec!["3".into()],
        },
    ] {
        registrar_pagina(banco, instalacao, CENARIO, &unidade, criterios, &pagina).unwrap();
        registrar_pagina(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                descricao: "  Contrato & revisão  ",
                observacao: "Nota",
                ..criterios
            },
            &pagina,
        )
        .unwrap();
    }
    registrar_pagina(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios {
            descricao: "  Contrato & revisão  ",
            observacao: "Nota",
            ..criterios
        },
        &Pagina {
            numero: 3,
            inicio: 5,
            fim: 6,
            total: 6,
            ids: vec!["4".into(), "5".into()],
        },
    )
    .unwrap();
    registrar_pagina(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios {
            descricao: "Pesquisa intercalada",
            ..criterios
        },
        &Pagina {
            numero: 1,
            inicio: 1,
            fim: 2,
            total: 3,
            ids: vec!["4".into(), "5".into()],
        },
    )
    .unwrap();
}

#[test]
fn processo_por_tipo_e_periodo_lista_pagina_parcial() {
    for (pagina, codigo) in [("2", 0), ("3", 1)] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &[
                "--json",
                "processo",
                "buscar",
                "--tipo",
                "Administrativo",
                "--de",
                "01/01/2026",
                "--ate",
                "31/01/2026",
                "--pagina",
                pagina,
            ],
            EstadoDeBusca::PaginasProcessuais,
        );
        assert_eq!(
            saida.status.code(),
            Some(codigo),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if codigo == 0 {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["resultado"], "lista");
            assert_eq!(json["termo"], "");
            assert_eq!(json["total_declarado"], 6);
            assert_eq!(json["faixa_observada"]["inicio"], 3);
            assert_eq!(json["faixa_observada"]["fim"], 4);
            assert_eq!(json["linhas_ausentes_da_faixa"], 1);
            assert_eq!(json["processos"].as_array().unwrap().len(), 1);
            assert_eq!(json["processos"][0]["numero"], "00002.000003/2026-00");
        } else {
            assert_eq!(saida.stdout.as_slice(), b"");
        }
    }
}

pub(super) fn preparar_coorte_contraditoria(
    banco: &mut Connection,
    instalacao: &Instalacao,
    zero_primeiro: bool,
) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    registrar_tipo(banco, instalacao, CENARIO, &unidade, "73", "Administrativo").unwrap();
    let criterios = Criterios {
        tipo_id: "73",
        de: "01/01/2026",
        ate: "31/01/2026",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    if zero_primeiro {
        registrar_sem_resultado(banco, instalacao, CENARIO, &unidade, criterios).unwrap();
    }
    registrar_pagina(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        criterios,
        &Pagina {
            numero: 2,
            inicio: 3,
            fim: 4,
            total: 4,
            ids: vec![],
        },
    )
    .unwrap();
    if !zero_primeiro {
        registrar_sem_resultado(banco, instalacao, CENARIO, &unidade, criterios).unwrap();
    }
}

#[test]
fn processo_recusa_coorte_contraditoria_antes_de_paginar() {
    for zero_primeiro in [true, false] {
        for pagina in ["1", "2"] {
            let pasta = Pasta::nova();
            let saida = executar_com_estado(
                &pasta,
                &[
                    "--json",
                    "processo",
                    "buscar",
                    "--tipo",
                    "Administrativo",
                    "--de",
                    "01/01/2026",
                    "--ate",
                    "31/01/2026",
                    "--pagina",
                    pagina,
                ],
                EstadoDeBusca::CoorteProcessualContraditoria(zero_primeiro),
            );
            assert_eq!(
                saida.status.code(),
                Some(1),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            assert_eq!(saida.stdout.as_slice(), b"");
        }
    }
}

#[test]
fn processo_textual_persistido_preserva_chave_na_paginacao() {
    let pasta = Pasta::nova();
    let saida = executar_com_estado(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "  Contrato & revisão  ",
            "--observacao",
            "Nota",
            "--pagina",
            "2",
        ],
        EstadoDeBusca::PaginasProcessuais,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "lista");
    assert_eq!(json["faixa_observada"]["inicio"], 3);
    assert_eq!(json["processos"][0]["numero"], "00002.000003/2026-00");
}

#[test]
fn token_da_pesquisa_processual_retoma_a_pagina_com_os_mesmos_filtros() {
    let pasta = Pasta::nova_com_indice();
    let estado = EstadoDeBusca::PaginasProcessuais;
    let primeira = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "  Contrato & revisão  ",
            "--observacao",
            "Nota",
        ],
        estado,
        3,
        Abertura::DoControle,
    );
    assert!(primeira.status.success(), "{:?}", primeira.stderr);
    let dados: Value = serde_json::from_slice(&primeira.stdout).unwrap();
    let token = dados["continuacao"]
        .as_str()
        .unwrap_or_else(|| panic!("Token ausente na primeira página: {dados}"));
    assert_eq!(dados["proxima_pagina"], 2);

    // Uma pesquisa distinta intercala a sessão e compartilha o índice local.
    // A retomada de A ainda deve consumir a oferta e preservar seus critérios.
    let intercalada = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "Pesquisa intercalada",
        ],
        estado,
        2,
        Abertura::DoControle,
    );
    assert!(intercalada.status.success(), "{:?}", intercalada.stderr);
    let intercalada: Value = serde_json::from_slice(&intercalada.stdout).unwrap();
    assert_eq!(intercalada["resultado"], "lista");
    assert_eq!(intercalada["faixa_observada"]["inicio"], 1);
    assert_eq!(
        intercalada["processos"][0]["numero"],
        "00002.000004/2026-00"
    );
    let outro_token = intercalada["continuacao"]
        .as_str()
        .unwrap_or_else(|| panic!("Token ausente na busca intercalada: {intercalada}"));
    assert_ne!(outro_token, token);

    let segunda = executar_requisicoes(
        &pasta,
        &["--json", "processo", "buscar", "--continuar", token],
        estado,
        1,
        Abertura::DoIndice,
    );
    assert!(segunda.status.success(), "{:?}", segunda.stderr);
    let dados: Value = serde_json::from_slice(&segunda.stdout).unwrap();
    assert_eq!(dados["faixa_observada"]["inicio"], 3);
    assert_eq!(dados["processos"][0]["numero"], "00002.000003/2026-00");
    assert_eq!(dados["continuacao"], token);
    assert_eq!(dados["proxima_pagina"], 3);
    assert_eq!(dados["requisicoes"], 1);

    let baseline = executar_requisicoes(
        &Pasta::nova_com_indice(),
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "  Contrato & revisão  ",
            "--observacao",
            "Nota",
            "--pagina",
            "2",
        ],
        estado,
        4,
        Abertura::DoControle,
    );
    assert!(baseline.status.success(), "{:?}", baseline.stderr);
    let baseline: Value = serde_json::from_slice(&baseline.stdout).unwrap();
    assert_eq!(dados["faixa_observada"], baseline["faixa_observada"]);
    assert_eq!(dados["total_declarado"], baseline["total_declarado"]);
    assert_eq!(dados["processos"], baseline["processos"]);

    let terceira = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--continuar",
            token,
            "--pagina",
            "3",
        ],
        estado,
        1,
        Abertura::DoIndice,
    );
    assert!(terceira.status.success(), "{:?}", terceira.stderr);
    let dados: Value = serde_json::from_slice(&terceira.stdout).unwrap();
    assert_eq!(dados["requisicoes"], 1);
    assert_eq!(dados["faixa_observada"]["inicio"], 5);
    assert_eq!(dados["processos"][0]["numero"], "00002.000004/2026-00");
    assert!(dados.get("continuacao").is_none());
    assert!(dados.get("proxima_pagina").is_none());
}

#[test]
fn processo_textual_persistido_nao_herda_coorte_vizinha() {
    let pasta = Pasta::nova();
    let saida = executar_com_estado(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "  Contrato & revisão  ",
            "--observacao",
            "Outra",
        ],
        EstadoDeBusca::PaginasProcessuais,
    );
    assert_eq!(
        saida.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(saida.stdout.is_empty());
}

#[test]
fn processo_recusa_totais_positivos_contraditorios_antes_de_paginar() {
    for pagina in ["1", "2"] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &[
                "--json",
                "processo",
                "buscar",
                "--tipo",
                "Administrativo",
                "--de",
                "01/01/2026",
                "--ate",
                "31/01/2026",
                "--pagina",
                pagina,
            ],
            EstadoDeBusca::TotaisProcessuaisContraditorios,
        );
        assert_eq!(
            saida.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(saida.stdout.is_empty());
    }
}

#[test]
fn processo_buscar_nup_exato_retorna_identidade_sem_seguir_302() {
    let pasta = Pasta::nova();
    let termo = "00002.000001/2026-00";
    let saida = executar_com_estado(
        &pasta,
        &["--json", "processo", "buscar", termo],
        EstadoDeBusca::PaginasProcessuais,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "processo_unico");
    assert_eq!(json["processo"]["id"], "1");
    assert_eq!(json["termo"], termo);
    assert_eq!(json["unidade"], "TESTE");
    assert_eq!(json["requisicoes"], 3);
    assert!(json["processo"].get("numero").is_none());
}

#[test]
fn busca_exata_de_processo_reusa_o_redirecionamento_ao_abrir_a_arvore() {
    let nup = "00002.000001/2026-00";
    for termo in [nup, "00002000001202600"] {
        conferir_busca_exata_seguida_de_abertura(termo, nup);
    }
}

fn conferir_busca_exata_seguida_de_abertura(termo: &str, nup: &str) {
    let estado = EstadoDeBusca::PaginasProcessuais;
    for (indice, custo) in [(false, 4), (true, 2)] {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let busca = executar_requisicoes(
            &pasta,
            &["--json", "processo", "buscar", termo],
            estado,
            3,
            modo,
        );
        let busca = json_com_requisicoes(&busca, 3);
        assert_eq!(busca["resultado"], "processo_unico");
        assert_eq!(busca["termo"], termo);
        assert_eq!(busca["processo"]["id"], "1");
        assert!(busca["processo"].get("numero").is_none());

        let aberto = executar_requisicoes(
            &pasta,
            &[
                "--json",
                "processo",
                nup,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
            ],
            estado,
            custo,
            modo,
        );
        let aberto = json_com_requisicoes(&aberto, custo);
        assert_eq!(aberto["numero"], nup);
        assert_eq!(aberto["id_procedimento"], "1");
        assert_eq!(
            aberto["resolvido_por"],
            if indice {
                "indice_trabalhar"
            } else {
                "pesquisa_rapida"
            },
        );
    }
}

fn json_com_requisicoes(saida: &Output, requisicoes: u32) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr),
    );
    assert!(!String::from_utf8_lossy(&saida.stdout).contains("infra_hash"));
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["requisicoes"], requisicoes);
    json
}

#[test]
fn processo_buscar_nup_nao_deduz_zero_nem_ignora_filtros() {
    for args in [
        vec!["--json", "processo", "buscar", "00002.000099/2026-00"],
        vec!["--json", "processo", "buscar", "00002"],
        vec![
            "--json",
            "processo",
            "buscar",
            "00002.000001/2026-00",
            "--descricao",
            "Outra",
        ],
    ] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(&pasta, &args, EstadoDeBusca::PaginasProcessuais);
        assert_eq!(
            saida.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(saida.stdout.is_empty());
    }
}
