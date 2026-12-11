use super::*;

#[test]
fn relogin_reusa_controle_para_ler_documento() {
    let nup = "00001.000001/2026-01";
    for com_processo in [false, true] {
        for sem_indice in [false, true] {
            let pasta = Pasta::nova_com_indice();
            let mut args = vec![
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                TERMO_EXATO,
                "--sem-cache",
            ];
            if com_processo {
                args.extend(["--processo", nup]);
            }
            let (saida, trilha) =
                comando_com_relogin(&pasta, &args, EstadoDeBusca::DocumentoExato, sem_indice);
            assert!(
                saida.status.success(),
                "{}; com processo {com_processo}; sem índice {sem_indice}; trilha={trilha:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
            let documento = &valor["documentos"][0];
            assert_eq!(documento["numero"], TERMO_EXATO);
            assert_eq!(documento["id_documento"], "42");
            assert_eq!(documento["processo"]["nup"], nup);
            assert!(
                documento["texto"]
                    .as_str()
                    .unwrap()
                    .contains("Conteúdo de teste")
            );
            assert_eq!(valor["requisicoes"], 9, "{trilha:?}");
            assert_eq!(trilha.pedidos_por_etapa, [1, 4, 4]);
            assert_eq!(
                &trilha.acoes[5..8],
                [
                    "protocolo_pesquisa_rapida",
                    "procedimento_trabalhar",
                    "procedimento_visualizar"
                ]
            );
            assert!(!trilha.a_pos_login);
        }
    }
}

#[test]
fn relogin_reusa_controle_para_listar_versoes() {
    let nup = "00001.000001/2026-01";
    for com_processo in [false, true] {
        for sem_indice in [false, true] {
            let pasta = Pasta::nova_com_indice();
            let mut args = vec![
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                "listar-versoes",
                TERMO_EXATO,
            ];
            if com_processo {
                args.splice(4..4, ["--processo", nup]);
            }
            let (saida, trilha) =
                comando_com_relogin(&pasta, &args, EstadoDeBusca::DocumentoExato, sem_indice);
            assert!(
                saida.status.success(),
                "{}; com processo {com_processo}; sem índice {sem_indice}; trilha={trilha:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(valor["numero"], TERMO_EXATO);
            assert_eq!(valor["processo"], nup);
            assert_eq!(valor["versao_atual"], 1);
            assert_eq!(valor["total"], 1);
            assert_eq!(valor["relogin"], true);
            assert_eq!(valor["requisicoes"], 9, "{trilha:?}");
            assert_eq!(trilha.pedidos_por_etapa, [1, 4, 4]);
            assert_eq!(
                &trilha.acoes[5..],
                [
                    "protocolo_pesquisa_rapida",
                    "procedimento_trabalhar",
                    "procedimento_visualizar",
                    "documento_versao_listar"
                ]
            );
        }
    }
}

pub(super) fn registrar_processo_do_documento(banco: &Connection, instalacao: &Instalacao) {
    use iesei::documentos_simulados::{Processo, registrar_processo};
    registrar_processo(
        banco,
        instalacao,
        CENARIO,
        &Processo {
            id: "7".into(),
            nup: "00001.000001/2026-01".into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
}

#[test]
fn relogin_reusa_controle_para_abrir_processo_por_nup() {
    let nup = "00002.000001/2026-00";
    for sem_indice in [false, true] {
        let pasta = Pasta::nova_com_indice();
        let (saida, trilha) = comando_com_relogin(
            &pasta,
            &[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                nup,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
            ],
            EstadoDeBusca::PaginasProcessuais,
            sem_indice,
        );
        assert!(
            saida.status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["numero"], nup);
        assert_eq!(valor["id_procedimento"], "1");
        assert_eq!(valor["relogin"], true);
        assert_eq!(valor["requisicoes"], 8, "{trilha:?}");
        assert_eq!(trilha.pedidos_por_etapa, [1, 4, 3]);
        assert_eq!(
            &trilha.acoes[5..],
            [
                "protocolo_pesquisa_rapida",
                "procedimento_trabalhar",
                "procedimento_visualizar"
            ]
        );
        assert!(!trilha.a_pos_login);
    }
}

#[test]
fn unidade_atual_aproveita_o_controle_do_proprio_relogin() {
    let pasta = Pasta::nova_com_indice();
    pasta.privado("url.lock", "");
    let (saida, trilha) = comando_com_relogin(
        &pasta,
        &["--json", "--unidade", "TESTE", "unidade", "atual"],
        EstadoDeBusca::DocumentoExato,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr),
    );
    let resultado: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resultado["unidade_exibida"], "TESTE");
    assert_eq!(resultado["relogin"], true);
    assert_eq!(resultado["requisicoes"], 5);
    assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
    assert_eq!(trilha.pedidos_por_etapa, [1, 4, 0]);
    assert!(!trilha.a_pos_login);
}
