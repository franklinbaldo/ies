//! Prévia processual e releitura independente pela CLI real.
//! Hipótese mínima sobre a cassette PEN1 (41 interações). O confronto
//! semântico original e o ensaio em treinamento permanecem `NOT_RUN`.
use super::*;
use iesei::bloco_detalhe::{self, Detalhe, Item};
use iesei::blocos::{self, Linha as LinhaBloco, Pagina, Tipo};
use iesei::processos::{self, ProcessoSimulado};

const BLOCO_INTERNO: &str = "3102";
const NUP_INTERNO: &str = "00001.000001/2026-01";

#[path = "testes_bloco_incluir_processo/oraculo.rs"]
mod oraculo;
use oraculo::executar_sem_mutacao;

#[path = "testes_bloco_incluir_processo/ausente.rs"]
mod ausente;

fn preparar(pasta: &Pasta) {
    preparar_tipo(pasta, Tipo::Interno);
}

fn preparar_tipo(pasta: &Pasta, tipo: Tipo) {
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "7".into(),
            numero: NUP_INTERNO.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_INTERNO.into(),
                estado: "Gerado".into(),
                descricao: "Processos para análise".into(),
            }],
        },
    )
    .unwrap();
    // A lista do outro tipo é observada vazia, sem colisão de número.
    let outro = if tipo == Tipo::Interno {
        Tipo::Reuniao
    } else {
        Tipo::Interno
    };
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: outro,
            total: 0,
            faixa: None,
            linhas: vec![],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            numero: BLOCO_INTERNO.into(),
            tipo,
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: "00001.000002/2026-02".into(),
                documento: None,
                tipo: None,
                anotacoes: String::new(),
            }],
        },
    )
    .unwrap();
}

#[test]
fn bdd_381_04_previa_sem_inclusao_e_releitura_do_bloco_interno() {
    previa_sem_inclusao_e_releitura(Tipo::Interno);
}

#[test]
fn previa_sem_inclusao_e_releitura_do_bloco_de_reuniao() {
    previa_sem_inclusao_e_releitura(Tipo::Reuniao);
}

fn previa_sem_inclusao_e_releitura(tipo: Tipo) {
    let pasta = Pasta::nova();
    preparar_tipo(&pasta, tipo);
    let (previa, pedidos) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ],
        true,
    );
    assert_eq!(
        previa.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&previa.stdout),
        String::from_utf8_lossy(&previa.stderr),
    );
    let valor = json(&previa);
    assert_eq!(valor["bloco"], BLOCO_INTERNO);
    assert_eq!(valor["tipo_bloco"], tipo.nome());
    assert_eq!(valor["alvo"]["processo"], NUP_INTERNO);
    assert_eq!(valor["presente_antes"], false);
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert_eq!(valor["presente_depois"], false);
    assert_eq!(valor["requisicoes"], pedidos.len());
    assert_eq!(
        pedidos.iter().filter(|p| p.starts_with("POST ")).count(),
        1,
        "apenas o POST da pesquisa de leitura é esperado",
    );
    let (leitura, _) = executar_sem_mutacao(&pasta, &["--json", "bloco", BLOCO_INTERNO], false);
    assert_eq!(
        leitura.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&leitura.stderr),
    );
    let detalhe = json(&leitura);
    assert_eq!(detalhe["bloco"]["tipo"], tipo.nome());
    assert!(
        detalhe["bloco"]["itens"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["processo"] != NUP_INTERNO && item["documento"].is_null())
    );
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let persistido = bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO)
        .unwrap()
        .expect("detalhe observado no mesmo SQLite");
    assert_eq!(persistido.total, 1);
    assert_eq!(persistido.itens.len(), 1);
    assert_eq!(persistido.itens[0].documento, None);
    assert_ne!(persistido.itens[0].processo, NUP_INTERNO);
}

#[test]
fn confirmar_processo_ja_no_bloco_retorna_sucesso_sem_mutacao() {
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        processo_ja_no_bloco(tipo, true);
    }
}

#[test]
fn confirmar_processo_ja_no_bloco_sem_oferta_retorna_sucesso_sem_mutacao() {
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        processo_ja_no_bloco(tipo, false);
    }
}

fn processo_ja_no_bloco(tipo: Tipo, com_oferta: bool) {
    let pasta = Pasta::nova();
    preparar_tipo(&pasta, tipo);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let mut detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO)
        .unwrap()
        .unwrap();
    detalhe.itens[0].processo = NUP_INTERNO.into();
    bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &detalhe).unwrap();
    if !com_oferta {
        let mut processo = processos::ler(&banco, &instalacao, CENARIO, "7")
            .unwrap()
            .unwrap();
        processo.aberto_em.clear();
        processos::guardar(&mut banco, &instalacao, CENARIO, &processo).unwrap();
    }

    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, pedidos) = executar_sem_mutacao(&pasta, &args, false);
        assert!(
            pedidos
                .iter()
                .any(|p| p == "GET rel_bloco_protocolo_listar"),
            "{pedidos:?}",
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={}",
            String::from_utf8_lossy(&saida.stderr),
        );
        let valor = json(&saida);
        assert_eq!(valor["bloco"], BLOCO_INTERNO);
        assert_eq!(valor["tipo_bloco"], tipo.nome());
        assert_eq!(valor["alvo"]["processo"], NUP_INTERNO);
        assert_eq!(valor["confirmado"], confirmar);
        assert_eq!(valor["alterado"], false);
        assert_eq!(valor["presente_antes"], true);
        assert_eq!(valor["presente_depois"], true);
        assert_eq!(
            bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO).unwrap(),
            Some(detalhe.clone()),
        );
    }
}

#[test]
fn pertencimento_no_bloco_independe_de_processo_disponivel_na_arvore() {
    // O segundo NUP consta do detalhe, mas nao do cadastro de processos.
    let nup = "00001.000002/2026-02";
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        let pasta = Pasta::nova();
        preparar_tipo(&pasta, tipo);
        let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
        let quantidade = || {
            banco
                .query_row(
                    "SELECT COUNT(*) FROM sim_processo WHERE nup = ?1",
                    [nup],
                    |linha| linha.get::<_, i64>(0),
                )
                .unwrap()
        };
        assert_eq!(quantidade(), 0);
        for confirmar in [false, true] {
            let mut args = vec![
                "--json",
                "bloco",
                "incluir",
                BLOCO_INTERNO,
                "--processo",
                nup,
            ];
            if confirmar {
                args.push("--confirmar");
            }
            let (saida, pedidos) = executar_sem_mutacao(&pasta, &args, false);
            assert_eq!(saida.status.code(), Some(0), "{saida:?}");
            let valor = json(&saida);
            assert_eq!(valor["bloco"], BLOCO_INTERNO);
            assert_eq!(valor["tipo_bloco"], tipo.nome());
            assert_eq!(valor["alvo"]["processo"], nup);
            assert_eq!(valor["presente_antes"], true);
            assert_eq!(valor["presente_depois"], true);
            assert_eq!(valor["confirmado"], confirmar);
            assert_eq!(valor["alterado"], false);
            assert!(
                pedidos
                    .iter()
                    .any(|p| p == "GET rel_bloco_protocolo_listar"),
                "{pedidos:?}",
            );
            assert_eq!(quantidade(), 0);
        }
    }
}

#[test]
fn detalhe_parcial_so_comprova_pertencimento_quando_contem_nup_exato() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let mut detalhe =
        bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Interno, BLOCO_INTERNO)
            .unwrap()
            .unwrap();
    detalhe.total = 2;
    for presente in [false, true] {
        if presente {
            detalhe.itens[0].processo = NUP_INTERNO.into();
        }
        bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &detalhe).unwrap();
        for confirmar in [false, true] {
            let mut args = vec![
                "--json",
                "bloco",
                "incluir",
                BLOCO_INTERNO,
                "--processo",
                NUP_INTERNO,
            ];
            if confirmar {
                args.push("--confirmar");
            }
            let (saida, pedidos) = executar_sem_mutacao(&pasta, &args, false);
            assert!(
                pedidos
                    .iter()
                    .any(|p| p == "GET rel_bloco_protocolo_listar"),
                "{pedidos:?}",
            );
            if presente {
                assert_eq!(saida.status.code(), Some(0), "{saida:?}");
                let valor = json(&saida);
                assert_eq!(valor["confirmado"], confirmar);
                assert_eq!(valor["presente_antes"], true);
                assert_eq!(valor["presente_depois"], true);
                assert_eq!(valor["alterado"], false);
            } else {
                assert_eq!(saida.status.code(), Some(1));
                assert!(
                    String::from_utf8_lossy(&saida.stderr).contains("PertencimentoNaoComprovado"),
                    "{saida:?}",
                );
            }
        }
    }
}

#[test]
fn confirmar_processo_ausente_em_bloco_nao_gerado_recusa_antes_de_abrir() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Interno,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_INTERNO.into(),
                estado: "Concluído".into(),
                descricao: "Bloco não gerado".into(),
            }],
        },
    )
    .unwrap();
    let (saida, pedidos) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
            "--confirmar",
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("BlocoNaoGerado"),
        "{saida:?}",
    );
    assert!(
        pedidos
            .iter()
            .any(|p| p == "GET rel_bloco_protocolo_listar"),
        "{pedidos:?}",
    );
}

#[test]
fn bdd_381_04_colisao_entre_tipos_nao_escolhe_o_primeiro() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Reuniao,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_INTERNO.into(),
                estado: "Gerado".into(),
                descricao: "Outro tipo com mesmo número".into(),
            }],
        },
    )
    .unwrap();
    let (resultado, _) = executar_sem_mutacao(&pasta, &["--json", "bloco", BLOCO_INTERNO], false);
    assert_eq!(resultado.status.code(), Some(1), "colisão precisa recusar");
    let (db, origem) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let detalhe = bloco_detalhe::ler(&db, &origem, CENARIO, Tipo::Interno, BLOCO_INTERNO)
        .unwrap()
        .expect("estado original preservado");
    assert_eq!(detalhe.itens.len(), 1);
}

#[test]
fn inclusao_processual_ignora_colisao_com_assinatura_mas_nao_entre_tipos_aceitos() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let mut interno =
        bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Interno, BLOCO_INTERNO)
            .unwrap()
            .unwrap();
    interno.itens[0].processo = NUP_INTERNO.into();
    bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &interno).unwrap();
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_INTERNO.into(),
                estado: "Gerado".into(),
                descricao: "Mesmo número, tipo não aceito para processo".into(),
            }],
        },
    )
    .unwrap();

    let (saida, pedidos) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(0), "{saida:?}");
    assert_eq!(json(&saida)["tipo_bloco"], "interno");
    assert!(
        !pedidos.iter().any(|p| p == "GET bloco_assinatura_listar"),
        "lista fora dos tipos aceitos não deve ser lida: {pedidos:?}"
    );

    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Reuniao,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_INTERNO.into(),
                estado: "Gerado".into(),
                descricao: "Colisão entre tipos aceitos".into(),
            }],
        },
    )
    .unwrap();
    let (saida, _) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("IdentidadeDoBlocoAmbigua"),
        "colisão interno/reunião deve continuar recusada: {saida:?}"
    );
}

#[test]
// Número de bloco é sequência única da instalação (UnB, 20/11/2026):
// página não lida de outro tipo não pode esconder o mesmo número.
fn lista_parcial_de_outro_tipo_nao_impede_a_previa() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Reuniao,
            total: 2,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: "9999".into(),
                estado: "Gerado".into(),
                descricao: "Primeira página de reunião".into(),
            }],
        },
    )
    .unwrap();
    let (resultado, _) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ],
        true,
    );
    assert_eq!(
        resultado.status.code(),
        Some(0),
        "lista parcial de outro tipo não bloqueia"
    );
}

#[test]
fn previa_processo_sem_oferta_na_barra_recusa_sem_mutacao() {
    previa_sem_oferta_recusa(Tipo::Interno);
}

#[test]
fn previa_processo_sem_oferta_em_reuniao_recusa_sem_mutacao() {
    previa_sem_oferta_recusa(Tipo::Reuniao);
}

fn previa_sem_oferta_recusa(tipo: Tipo) {
    let pasta = Pasta::nova();
    preparar_tipo(&pasta, tipo);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let mut processo = processos::ler(&banco, &instalacao, CENARIO, "7")
        .unwrap()
        .unwrap();
    processo.aberto_em.clear();
    processos::guardar(&mut banco, &instalacao, CENARIO, &processo).unwrap();
    let antes = bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO).unwrap();
    let (saida, _) = executar_sem_mutacao(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
        ],
        true,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("não oferece inclusão em bloco"),
        "{saida:?}",
    );
    assert_eq!(
        bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO).unwrap(),
        antes,
    );
}
