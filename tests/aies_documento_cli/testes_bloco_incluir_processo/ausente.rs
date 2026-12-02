//! Hipótese sintética: PEN1 registra seleção/cadastro e releitura, não o
//! corpo POST. O RED passa pela CLI real, não por escrita direta em SQL.
use super::super::testes_ciencia_processo::executar_ciencia_processo;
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
    let (previa, _) = executar_sem_mutacao(&pasta, &args, true);
    assert_eq!(previa.status.code(), Some(0), "{previa:?}");
    assert_eq!(json(&previa)["presente_antes"], false);
    assert_eq!(
        observar_blocos(&pasta, tipo),
        [antes.clone(), vizinho.clone()]
    );

    let mut confirmar = args.to_vec();
    confirmar.push("--confirmar");
    let (saida, pedidos) = executar_ciencia_processo(&pasta, &confirmar);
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
    let mutacoes: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, p)| p.as_str() == "POST rel_bloco_protocolo_cadastrar")
        .collect();
    assert_eq!(mutacoes.len(), 1, "{pedidos:?}");
    assert!(
        pedidos[mutacoes[0].0 + 1..]
            .iter()
            .any(|p| p == "GET rel_bloco_protocolo_listar"),
        "{pedidos:?}",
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

    conferir_releitura_e_repeticao(&pasta, tipo, &confirmar, [depois, outro]);
}

fn conferir_releitura_e_repeticao(
    pasta: &Pasta,
    tipo: Tipo,
    confirmar: &[&str],
    esperado: [Detalhe; 2],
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
    assert_eq!(observar_blocos(pasta, tipo), esperado);
}
