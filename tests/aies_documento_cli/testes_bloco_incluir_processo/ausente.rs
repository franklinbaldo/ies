//! Hipótese sintética: PEN1 registra seleção/cadastro e releitura, não o
//! corpo POST. O RED passa pela CLI real, não por escrita direta em SQL.
use super::super::testes_ciencia_processo::{FalhaDeInclusao, executar_com_falha_de_inclusao};
use super::oraculo::{confirmacao_causal, observar_ciencias};
use super::*;

const BLOCO_VIZINHO: &str = "3103";

#[test]
fn confirmar_processo_ausente_em_interno_persiste_e_nao_repete() {
    confirmar_ausente_persiste(Tipo::Interno);
}

#[test]
fn confirmar_processo_ausente_em_reuniao_persiste_e_nao_repete() {
    confirmar_ausente_persiste(Tipo::Reuniao);
}

fn preparar_vizinho(pasta: &Pasta, tipo: Tipo) -> (Detalhe, Detalhe) {
    preparar_tipo(pasta, tipo);
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo,
            total: 2,
            faixa: Some((1, 2)),
            linhas: vec![
                LinhaBloco {
                    numero: BLOCO_INTERNO.into(),
                    estado: "Gerado".into(),
                    descricao: "Processos para análise".into(),
                },
                LinhaBloco {
                    numero: BLOCO_VIZINHO.into(),
                    estado: "Gerado".into(),
                    descricao: "Outro bloco".into(),
                },
            ],
        },
    )
    .unwrap();
    let antes = bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO)
        .unwrap()
        .unwrap();
    let mut vizinho = antes.clone();
    vizinho.numero = BLOCO_VIZINHO.into();
    // Pertencimento em outro bloco não certifica a associação pedida.
    vizinho.itens[0].processo = NUP_INTERNO.into();
    bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &vizinho).unwrap();
    (antes, vizinho)
}

fn observar_blocos(pasta: &Pasta, tipo: Tipo) -> [Detalhe; 2] {
    let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    [BLOCO_INTERNO, BLOCO_VIZINHO].map(|numero| {
        bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, numero)
            .unwrap()
            .unwrap()
    })
}

fn confirmar_ausente_persiste(tipo: Tipo) {
    let pasta = Pasta::nova();
    let (antes, vizinho) = preparar_vizinho(&pasta, tipo);
    let args = [
        "--json",
        "bloco",
        "incluir",
        BLOCO_INTERNO,
        "--processo",
        NUP_INTERNO,
    ];
    let (previa, pedidos_previa) = executar_sem_mutacao(&pasta, &args, true);
    assert_eq!(previa.status.code(), Some(0), "{previa:?}");
    assert_eq!(json(&previa)["presente_antes"], false);
    assert!(
        !pedidos_previa
            .iter()
            .any(|pedido| pedido == "GET bloco_assinatura_listar"),
        "a prévia processual não precisa ler assinatura: {pedidos_previa:?}"
    );
    assert_eq!(
        observar_blocos(&pasta, tipo),
        [antes.clone(), vizinho.clone()]
    );

    let mut confirmar = args.to_vec();
    confirmar.push("--confirmar");
    let ciencias = observar_ciencias(&pasta);
    let (saida, pedidos) = executar_com_falha_de_inclusao(&pasta, &confirmar, None);
    assert_eq!(observar_ciencias(&pasta), ciencias);
    eprintln!(
        "tipo={} status={:?} stderr={} trilha={pedidos:?}",
        tipo.nome(),
        saida.status.code(),
        String::from_utf8_lossy(&saida.stderr),
    );
    let estado_pos = observar_blocos(&pasta, tipo);
    eprintln!("A/B após confirmação: {estado_pos:?}");
    assert_eq!(saida.status.code(), Some(0), "{saida:?}");
    let valor = json(&saida);
    assert_eq!(valor["bloco"], BLOCO_INTERNO);
    assert_eq!(valor["tipo_bloco"], tipo.nome());
    assert_eq!(valor["alvo"]["processo"], NUP_INTERNO);
    assert_eq!(valor["presente_antes"], false);
    assert_eq!(valor["presente_depois"], true);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert!(confirmacao_causal(&pedidos), "{pedidos:?}");
    assert!(
        !pedidos
            .iter()
            .any(|pedido| pedido == "GET bloco_assinatura_listar"),
        "a confirmação processual não precisa ler assinatura: {pedidos:?}"
    );

    let [depois, outro] = estado_pos;
    assert_eq!(outro, vizinho);
    assert_eq!(depois.total, antes.total + 1);
    assert_eq!(depois.itens.len(), antes.itens.len() + 1);
    let mut antigos = depois.itens.clone();
    let novos: Vec<_> = antigos
        .iter()
        .filter(|item| item.processo == NUP_INTERNO)
        .collect();
    assert_eq!(novos.len(), 1);
    assert_eq!(novos[0].documento, None);
    antigos.retain(|item| item.processo != NUP_INTERNO);
    assert_eq!(antigos, antes.itens);

    conferir_releitura_e_repeticao(&pasta, tipo, &confirmar, &[depois, outro]);
}

fn conferir_releitura_e_repeticao(
    pasta: &Pasta,
    tipo: Tipo,
    confirmar: &[&str],
    esperado: &[Detalhe; 2],
) {
    let (leitura, _) = executar_sem_mutacao(pasta, &["--json", "bloco", BLOCO_INTERNO], false);
    assert_eq!(leitura.status.code(), Some(0), "{leitura:?}");
    let detalhe = json(&leitura);
    assert_eq!(detalhe["bloco"]["tipo"], tipo.nome());
    assert_eq!(
        detalhe["bloco"]["itens"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["processo"] == NUP_INTERNO)
            .count(),
        1,
    );
    let (repeticao, _) = executar_sem_mutacao(pasta, confirmar, false);
    assert_eq!(repeticao.status.code(), Some(0), "{repeticao:?}");
    let repetido = json(&repeticao);
    assert_eq!(repetido["confirmado"], true);
    assert_eq!(repetido["alterado"], false);
    assert_eq!(repetido["presente_antes"], true);
    assert_eq!(repetido["presente_depois"], true);
    assert_eq!(&observar_blocos(pasta, tipo), esperado);
}

#[test]
fn inclusao_503_antes_e_depois_da_persistencia_nao_confirma_nem_repete() {
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        for persistiu in [false, true] {
            let pasta = Pasta::nova();
            let (antes, vizinho) = preparar_vizinho(&pasta, tipo);
            let falha = if persistiu {
                FalhaDeInclusao::DepoisDePersistir
            } else {
                FalhaDeInclusao::AntesDePersistir
            };
            let ciencias = observar_ciencias(&pasta);
            let (saida, pedidos) = executar_com_falha_de_inclusao(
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
                Some(falha),
            );
            assert_eq!(saida.status.code(), Some(1), "{saida:?}");
            assert!(
                String::from_utf8_lossy(&saida.stderr).contains("NaoConfirmado"),
                "{saida:?}",
            );
            assert!(confirmacao_causal(&pedidos), "{pedidos:?}");
            assert_eq!(observar_ciencias(&pasta), ciencias);
            let [depois, outro] = observar_blocos(&pasta, tipo);
            assert_eq!(outro, vizinho);
            if persistiu {
                assert_eq!(depois.total, antes.total + 1);
                let mut antigos = depois.itens.clone();
                antigos.retain(|item| item.processo != NUP_INTERNO);
                assert_eq!(antigos, antes.itens);
                assert_eq!(depois.itens.len(), antes.itens.len() + 1);
            } else {
                assert_eq!(depois, antes);
            }
        }
    }
}

#[test]
fn inclusao_efetiva_tem_testemunho_textual_distinto_do_noop() {
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        let pasta = Pasta::nova();
        preparar_vizinho(&pasta, tipo);
        let args = [
            "bloco",
            "incluir",
            BLOCO_INTERNO,
            "--processo",
            NUP_INTERNO,
            "--confirmar",
        ];
        let ciencias = observar_ciencias(&pasta);
        let (saida, pedidos) = executar_com_falha_de_inclusao(&pasta, &args, None);
        assert_eq!(observar_ciencias(&pasta), ciencias);
        assert_eq!(saida.status.code(), Some(0), "{saida:?}");
        let texto = String::from_utf8_lossy(&saida.stdout);
        assert!(texto.contains("incluído e conferido"), "{texto}");
        assert!(texto.contains(NUP_INTERNO), "{texto}");
        assert!(texto.contains(BLOCO_INTERNO), "{texto}");
        assert!(confirmacao_causal(&pedidos), "{pedidos:?}");
        let (repeticao, _) = executar_sem_mutacao(&pasta, &args, false);
        assert_eq!(repeticao.status.code(), Some(0), "{repeticao:?}");
        let texto = String::from_utf8_lossy(&repeticao.stdout);
        assert!(texto.contains("nenhuma inclusão necessária"), "{texto}");
        assert!(!texto.contains("incluído e conferido"), "{texto}");
    }
}

#[test]
fn confirmacao_processual_rele_lista_e_detalhe_com_e_sem_indice() {
    let args = [
        "--json",
        "bloco",
        "incluir",
        BLOCO_INTERNO,
        "--processo",
        NUP_INTERNO,
        "--confirmar",
    ];
    let lista = "GET bloco_interno_listar";
    let detalhe = "GET rel_bloco_protocolo_listar 3102";
    let post = "POST rel_bloco_protocolo_cadastrar";
    let mut totais = Vec::new();
    for reusar in [false, true] {
        let pasta = Pasta::nova();
        let (antes, vizinho) = preparar_vizinho(&pasta, Tipo::Interno);
        let (saida, pedidos) = super::super::testes_ciencia_processo::executar_rastreando(
            &pasta,
            &args,
            None,
            Some(reusar),
        );
        assert!(saida.status.success(), "{saida:?}; {pedidos:?}");
        let recibo = json(&saida);
        assert_eq!(recibo["alterado"], true);
        assert_eq!(recibo["requisicoes"], pedidos.len());
        assert_eq!(pedidos.iter().filter(|pedido| *pedido == post).count(), 1);
        let releitura = vec![post, lista, detalhe];
        assert_eq!(
            pedidos[pedidos.len() - releitura.len()..]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            releitura
        );
        let [depois, outro] = observar_blocos(&pasta, Tipo::Interno);
        assert_eq!(outro, vizinho);
        assert_eq!(depois.total, antes.total + 1);
        assert_eq!(
            depois
                .itens
                .iter()
                .filter(|item| item.processo == NUP_INTERNO)
                .count(),
            1
        );
        totais.push(pedidos.len());
    }
    assert_eq!(totais, [12, 12]);
}

#[test]
fn previa_e_confirmacao_medem_reuso_na_inclusao_processual() {
    let previa = [
        "--json",
        "bloco",
        "incluir",
        BLOCO_INTERNO,
        "--processo",
        NUP_INTERNO,
    ];
    let confirmar = [previa.as_slice(), &["--confirmar"]].concat();
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        let medir = |indice| {
            let pasta = Pasta::nova();
            let (antes, vizinho) = preparar_vizinho(&pasta, tipo);
            let (prevista, trilha_previa) =
                super::super::testes_ciencia_processo::executar_rastreando(
                    &pasta,
                    &previa,
                    None,
                    Some(indice),
                );
            assert!(prevista.status.success(), "{prevista:?}; {trilha_previa:?}");
            let prevista = json(&prevista);
            assert_eq!(prevista["presente_antes"], false);
            assert_eq!(prevista["requisicoes"], trilha_previa.len());
            assert_eq!(
                trilha_previa
                    .iter()
                    .filter(|acao| *acao == "GET procedimento_controlar")
                    .count(),
                1,
                "o Controle autenticado da resolução também abre o processo: {trilha_previa:?}"
            );
            assert!(
                !trilha_previa
                    .iter()
                    .any(|acao| acao == "POST rel_bloco_protocolo_cadastrar")
            );
            assert_eq!(
                observar_blocos(&pasta, tipo),
                [antes.clone(), vizinho.clone()]
            );

            let (incluida, trilha_confirmacao) =
                super::super::testes_ciencia_processo::executar_rastreando(
                    &pasta,
                    &confirmar,
                    None,
                    Some(indice),
                );
            assert!(
                incluida.status.success(),
                "{incluida:?}; {trilha_confirmacao:?}"
            );
            let incluida = json(&incluida);
            assert_eq!(incluida["requisicoes"], trilha_confirmacao.len());
            assert_eq!(incluida["confirmado"], true);
            assert_eq!(incluida["alterado"], true);
            assert_eq!(incluida["presente_antes"], false);
            assert_eq!(incluida["presente_depois"], true);
            assert!(
                confirmacao_causal(&trilha_confirmacao),
                "{trilha_confirmacao:?}"
            );
            assert_eq!(
                trilha_confirmacao
                    .iter()
                    .filter(|acao| *acao == "GET procedimento_controlar")
                    .count(),
                if indice { 0 } else { 1 },
                "a abertura e a releitura pós-POST reutilizam ofertas da mesma sessão/unidade: {trilha_confirmacao:?}"
            );
            let [depois, outro] = observar_blocos(&pasta, tipo);
            assert_eq!(outro, vizinho);
            assert_eq!(depois.total, antes.total + 1);
            assert_eq!(
                depois
                    .itens
                    .iter()
                    .filter(|item| item.processo == NUP_INTERNO)
                    .count(),
                1
            );
            eprintln!(
                "tipo={} indice={indice} previa={} confirmacao={} GETs/POSTs: {trilha_previa:?} {trilha_confirmacao:?}",
                tipo.nome(),
                trilha_previa.len(),
                trilha_confirmacao.len()
            );
            (trilha_previa.len(), trilha_confirmacao.len())
        };
        assert_eq!(medir(false), (7, 12), "{tipo:?}");
        assert_eq!(medir(true), (7, 10), "{tipo:?}");
    }
}
