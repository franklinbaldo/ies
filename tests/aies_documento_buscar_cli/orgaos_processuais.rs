//! E2E sintético de órgãos explícitos, sem alegação de replay original.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_processo::{
    Criterios, CriteriosComOrgaos, Orgao, Pagina, registrar_orgaos, registrar_pagina_com_orgaos,
    registrar_tipo,
};

const A: &[&str] = &["2", "01"];
const B: &[&str] = &["2", "1"];

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let catalogo = [
        ("0", "Padrao"),
        ("2", "Comum"),
        ("01", "Alfa"),
        ("1", "Beta"),
    ]
    .map(|(id, nome)| Orgao {
        id: id.into(),
        nome: nome.into(),
        selecionado: id == "0",
    });
    registrar_orgaos(banco, instalacao, CENARIO, &unidade, &catalogo).unwrap();
    registrar_tipo(banco, instalacao, CENARIO, &unidade, "73", "Administrativo").unwrap();
    for (orgaos, primeiro, tipo_id) in [
        (A, 11u32, "73"),
        (B, 21u32, "73"),
        (A, 31u32, ""),
        (B, 41u32, ""),
    ] {
        let base = Criterios {
            tipo_id,
            de: "",
            ate: "",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        };
        for pagina in 1..=2u32 {
            let inicio = u64::from(pagina - 1) * 2 + 1;
            let ids = [primeiro + 2 * (pagina - 1), primeiro + 2 * (pagina - 1) + 1].map(|n| {
                let id = n.to_string();
                registrar_processo(
                    banco,
                    instalacao,
                    CENARIO,
                    &Processo {
                        id: id.clone(),
                        nup: format!("00009.{n:06}/2026-00"),
                        unidade: "TESTE".into(),
                    },
                )
                .unwrap();
                id
            });
            registrar_pagina_com_orgaos(
                banco,
                instalacao,
                CENARIO,
                &unidade,
                CriteriosComOrgaos { base, orgaos },
                &Pagina {
                    numero: pagina,
                    inicio,
                    fim: inicio + 1,
                    total: 4,
                    ids: ids.into(),
                },
            )
            .unwrap();
        }
    }
}

pub(super) fn verificar_wire(alfa: bool, com_tipo: bool, indice: u32, cab: &str, corpo: &[u8]) {
    if indice < 2 {
        return;
    }
    assert!(cab.starts_with("POST /sei/controlador.php?"));
    assert!(cab.contains("acao=protocolo_pesquisar"));
    let campos = form_urlencoded::parse(corpo).collect::<Vec<_>>();
    let valores = |nome: &str| {
        campos
            .iter()
            .filter(|(k, _)| k.as_ref() == nome)
            .map(|(_, v)| v.as_ref())
            .collect::<Vec<_>>()
    };
    assert_eq!(valores("rdoPesquisarEm"), ["P"]);
    assert_eq!(valores("selOrgaoPesquisa[]"), if alfa { A } else { B });
    let tipos = valores("selTipoProcedimentoPesquisa");
    if com_tipo {
        assert_eq!(tipos, ["73"]);
    } else {
        assert!(tipos.len() <= 1 && tipos.iter().all(|v| v.is_empty()));
    }
    assert_eq!(valores("txtProtocoloPesquisa"), [""]);
    // Nenhum outro critério não vazio pode mascarar a seleção isolada.
    for campo in [
        "txtDataInicio",
        "txtDataFim",
        "txtDescricaoPesquisa",
        "txtObservacaoPesquisa",
        "txtContato",
        "hdnIdContato",
        "txtUnidade",
        "hdnIdUnidade",
        "txtAssunto",
        "hdnIdAssunto",
        "txtAssinante",
        "hdnIdAssinante",
        "selSeriePesquisa",
        "txtNumeroDocumentoPesquisa",
        "txtNomeArvoreDocumentoPesquisa",
        "txtDinValorInicio",
        "txtDinValorFim",
        "txtUsuarioGerador1",
        "hdnIdUsuarioGerador1",
        "txtUsuarioGerador2",
        "hdnIdUsuarioGerador2",
        "txtUsuarioGerador3",
        "hdnIdUsuarioGerador3",
        "q",
    ] {
        let vs = valores(campo);
        assert!(
            vs.len() <= 1 && vs.iter().all(|v| v.is_empty()),
            "{campo}: {vs:?}"
        );
    }
    assert_eq!(valores("hdnInicio"), [if indice == 2 { "0" } else { "2" }]);
    if indice == 2 {
        assert_eq!(valores("sbmPesquisar"), ["Pesquisar"]);
    } else {
        assert!(valores("sbmPesquisar").is_empty());
    }
}

fn conferir(com_tipo: bool) {
    for (alfa, nome, primeiro) in [(true, "Alfa", 11u32), (false, "1", 21u32)] {
        let primeiro = if com_tipo { primeiro } else { primeiro + 20 };
        for pagina in 1..=2u32 {
            let pasta = Pasta::nova();
            let numero = pagina.to_string();
            // Ordem dos argumentos contrária ao catálogo; um nome e um ID.
            let mut args = vec!["--json", "processo", "buscar"];
            if com_tipo {
                args.extend(["--tipo", "Administrativo"]);
            }
            args.extend([
                "--orgao-gerador",
                nome,
                "--orgao-gerador",
                "2",
                "--pagina",
                &numero,
            ]);
            let saida = executar_com_estado(
                &pasta,
                &args,
                EstadoDeBusca::OrgaosProcessuais { alfa, com_tipo },
            );
            assert_eq!(
                saida.status.code(),
                Some(0),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            let inicio = (pagina - 1) * 2 + 1;
            assert_eq!(json["resultado"], "lista");
            assert_eq!(json["termo"], "");
            assert_eq!(json["unidade"], "TESTE");
            assert_eq!(json["origem"], "web");
            assert_eq!(json["total_declarado"], 4);
            assert_eq!(json["requisicoes"], if pagina == 1 { 3 } else { 4 });
            assert_eq!(json["faixa_observada"]["inicio"], inicio);
            assert_eq!(json["faixa_observada"]["fim"], inicio + 1);
            assert_eq!(json["linhas_ausentes_da_faixa"], 0);
            let processos = json["processos"].as_array().unwrap();
            assert_eq!(processos.len(), 2);
            for (i, processo) in (primeiro + inicio - 1..=primeiro + inicio).zip(processos) {
                assert_eq!(processo["numero"], format!("00009.{i:06}/2026-00"));
            }
        }
    }
}

#[test]
fn orgaos_explicitos_com_tipo_preservam_nups_e_paginacao() {
    conferir(true);
}

#[test]
fn orgaos_explicitos_sem_outro_criterio_preservam_nups_e_paginacao() {
    conferir(false);
}
