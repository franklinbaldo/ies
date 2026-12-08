use std::num::NonZeroU32;

use iesei::andamentos::{self, Historico, Linha};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::unidade_painel::{self, Quadro};

use super::{CENARIO, Modo, NUP, ORIGEM, com_bancada, estado};

const DOC: &str = "0000108";
const CONTEUDO: &str = "Despacho sintético para a conferência HIT";

#[test]
fn jornada_hit_segue_os_comandos_da_saida_padrao_ate_o_documento() {
    let ((), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, instalacao) = estado(Modo::Desconhecida);
            unidade_painel::guardar(
                &banco,
                &instalacao,
                CENARIO,
                "TESTE",
                &[Quadro {
                    titulo: "Controle de prazos".into(),
                    rotulo: "Tipo".into(),
                    colunas: vec!["Processos".into()],
                    linhas: vec![],
                }],
            )
            .unwrap();
            andamentos::guardar(
                &banco,
                &instalacao,
                CENARIO,
                "10",
                &Historico {
                    total_declarado: 2,
                    linhas: vec![
                        Linha {
                            ocorrido_em: "30/11/2026 17:00".into(),
                            unidade: "TESTE".into(),
                            usuario: "operador".into(),
                            descricao: "Processo gerado".into(),
                        },
                        Linha {
                            ocorrido_em: "01/12/2026 09:23".into(),
                            unidade: "TESTE".into(),
                            usuario: "operador".into(),
                            descricao: "Processo recebido na unidade".into(),
                        },
                    ],
                },
            )
            .unwrap();
            documento_versoes::guardar(
                &mut banco,
                CENARIO,
                &DocumentoSimulado {
                    instalacao: instalacao.clone(),
                    id_documento: "42".into(),
                    id_procedimento: "10".into(),
                    numero_processo: NUP.into(),
                    numero: DOC.into(),
                    tipo: "Despacho".into(),
                    revisoes: vec![Revisao {
                        versao: NonZeroU32::MIN,
                        usuario: "operador".into(),
                        unidade: "TESTE".into(),
                        modificacao: "01/12/2026".into(),
                        html_corpo: format!("<p>{CONTEUDO}</p>"),
                    }],
                },
            )
            .unwrap();
            (banco, instalacao)
        },
        |chamar| {
            let texto = |args: &[&str]| {
                let saida = chamar(args);
                assert!(
                    saida.status.success(),
                    "{args:?}: {}",
                    String::from_utf8_lossy(&saida.stderr)
                );
                String::from_utf8(saida.stdout).unwrap()
            };
            let painel = texto(&["unidade", "painel"]);
            assert!(painel.contains(ORIGEM), "{painel}");
            assert!(painel.contains("ies unidade recebidos"), "{painel}");
            let caixa = texto(&["unidade", "recebidos"]);
            assert!(caixa.contains(&format!("ies processo {NUP}")), "{caixa}");
            let gerados = texto(&["unidade", "gerados"]);
            assert!(gerados.contains("Caixa vazia"), "{gerados}");

            let processo = texto(&["processo", NUP, "--sem-propriedades", "--sem-marcadores"]);
            assert!(processo.contains("Aberto em: TESTE"), "{processo}");
            assert!(
                processo.contains(
                    "Último andamento lido: 01/12/2026 09:23 · TESTE · Processo recebido na unidade"
                ),
                "{processo}"
            );
            assert!(processo.contains("--andamentos-completos"), "{processo}");
            assert!(
                processo.contains(&format!("ies documento {DOC} --processo {NUP}")),
                "{processo}"
            );
            let documento = texto(&["documento", DOC, "--processo", NUP]);
            assert!(documento.contains(CONTEUDO), "{documento}");
        },
    );
    assert!(
        eventos
            .iter()
            .any(|evento| evento == "GET documento_visualizar")
    );
    assert!(
        eventos
            .iter()
            .any(|evento| evento == "GET procedimento_consultar_historico")
    );
}
