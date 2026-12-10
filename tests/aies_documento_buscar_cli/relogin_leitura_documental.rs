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
                "{}; trilha={trilha:?}",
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
            let controle_extra = usize::from(sem_indice);
            assert_eq!(valor["requisicoes"], 9 + controle_extra, "{trilha:?}");
            if sem_indice {
                assert_eq!(trilha.acoes[5], "procedimento_controlar");
            }
            assert_eq!(trilha.pedidos_por_etapa, [1, 4, 4 + controle_extra]);
            assert_eq!(
                &trilha.acoes[5 + controle_extra..8 + controle_extra],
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
