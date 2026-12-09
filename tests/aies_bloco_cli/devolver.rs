use super::fluxo::executar_devolucao_aquecida;
use super::{Cenario, executar_fluxo, json};

#[test]
fn listar_reduz_pedidos_da_previa_e_da_confirmacao_de_devolucao() {
    for (cenario, sem_controle) in [
        (Cenario::DevolverPrevia, 1),
        (Cenario::DevolverConfirmar, 5),
    ] {
        let (antes, pedidos_antes) = executar_fluxo(cenario);
        let (depois, pedidos_depois) = executar_devolucao_aquecida(cenario);
        for saida in [&antes, &depois] {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        assert_eq!(json(&antes), json(&depois));
        assert_eq!(pedidos_depois.len(), sem_controle);
        let acoes = |pedidos: Vec<String>| {
            pedidos
                .into_iter()
                .filter_map(|pedido| {
                    let (metodo, alvo) = pedido.split_once(' ')?;
                    let acao = alvo.split('?').nth(1)?.split('&').next()?;
                    (acao != "acao=procedimento_controlar").then(|| format!("{metodo} {acao}"))
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(acoes(pedidos_antes), acoes(pedidos_depois));
    }
}

#[test]
fn devolver_previa_recebido_na_unidade_sem_escrita() {
    let (saida, pedidos) = executar_fluxo(Cenario::DevolverPrevia);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["bloco"]["numero"], "2195");
    assert_eq!(valor["bloco"]["estado"], "Recebido");
    assert_eq!(valor["alterado"], false);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn devolver_previa_recusa_bloco_gerado() {
    let (saida, pedidos) = executar_fluxo(Cenario::DevolverGerado);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("EstadoNaoRecebido"));
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn devolver_confirmacao_cli_preserva_outro_destinatario() {
    conferir_cli(Cenario::DevolverConfirmar);
}

#[test]
fn devolver_ultimo_destinatario_cli_retorna_geradora() {
    conferir_cli(Cenario::DevolverUltimo);
}

fn conferir_cli(cenario: Cenario) {
    let (saida, pedidos) = executar_fluxo(cenario);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["bloco"]["numero"], "2195");
    assert_eq!(valor["alterado"], true);
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains("acao=bloco_assinatura_devolver_sintetico"));
    assert!(posts[0].contains("id_bloco=2195"));
    assert!(!valor.to_string().contains("infra_hash"));
}

#[test]
fn devolver_confirmacao_sem_vinculo_recusa_sem_post() {
    let (saida, pedidos) = executar_fluxo(Cenario::DevolverSemVinculo);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

use super::{
    CENARIO, Connection, ControleResumido, Instalacao, Linha, LinhaBloco, ORIGEM, Pagina,
    TabelaObservada, Tipo, UnidadeExibida, banco_cassettes, bloco_detalhe, blocos,
};

const GERADORA: &str = "geradora";
const OUTRA: &str = "outra";
const NUMERO: &str = "2195";

pub(super) fn preparar_multiunidade(banco: &mut Connection, instalacao: &Instalacao, ultimo: bool) {
    banco.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco
        .execute(
            "UPDATE sim_bloco_linha SET estado='Recebido'
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            rusqlite::params![ORIGEM, CENARIO, NUMERO],
        )
        .unwrap();
    let detalhe = bloco_detalhe::ler(banco, instalacao, CENARIO, Tipo::Assinatura, NUMERO)
        .unwrap()
        .unwrap();
    for (cenario, unidade, estado) in [
        (GERADORA, "GERADORA", "Disponibilizado"),
        (OUTRA, "OUTRA", "Recebido"),
    ] {
        banco_cassettes::guardar(
            banco,
            cenario,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova(unidade).unwrap(),
                recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        blocos::guardar(
            banco,
            instalacao,
            cenario,
            &Pagina {
                tipo: Tipo::Assinatura,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![LinhaBloco {
                    numero: NUMERO.into(),
                    estado: estado.into(),
                    descricao: "Despachos de teste".into(),
                }],
            },
        )
        .unwrap();
        bloco_detalhe::guardar(banco, instalacao, cenario, &detalhe).unwrap();
    }
    banco
        .execute(
            "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,?2,'assinatura',?3,'1')",
            rusqlite::params![ORIGEM, GERADORA, NUMERO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO sim_bloco_geradora_sintetica VALUES(?1,?2,'assinatura',?3,'GERADORA')",
            rusqlite::params![ORIGEM, GERADORA, NUMERO],
        )
        .unwrap();
    for (pos, id, receptor, unidade) in [(0, "10", CENARIO, "TESTE"), (1, "20", OUTRA, "OUTRA")] {
        banco
            .execute(
                "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,?2,'assinatura',?3,?4,?5,?6)",
                rusqlite::params![ORIGEM, GERADORA, NUMERO, pos, id, unidade],
            )
            .unwrap();
        banco.execute(
            "INSERT INTO sim_bloco_vinculo_sintetico(origem,gerador,receptor,tipo,numero,destino)
             VALUES(?1,?2,?3,'assinatura',?4,?5)",
            rusqlite::params![ORIGEM, GERADORA, receptor, NUMERO, id],
        ).unwrap();
    }
    if ultimo {
        assert!(blocos::devolver_vinculado(banco, instalacao, OUTRA, NUMERO).unwrap());
    }
}

pub(super) fn conferir_multiunidade(
    banco: &Connection,
    instalacao: &Instalacao,
    ultimo: bool,
    membros_antes: &super::Detalhe,
) {
    let lista = |cenario| {
        blocos::ler(banco, instalacao, cenario, Tipo::Assinatura)
            .unwrap()
            .unwrap()
    };
    let detalhe =
        |cenario| bloco_detalhe::ler(banco, instalacao, cenario, Tipo::Assinatura, NUMERO).unwrap();
    let receptora = lista(CENARIO);
    assert_eq!(receptora.total, 1);
    assert_eq!(receptora.faixa, Some((1, 1)));
    assert_eq!(
        receptora.linhas,
        vec![LinhaBloco {
            numero: "2196".into(),
            estado: "Disponibilizado".into(),
            descricao: "Assinaturas pendentes".into(),
        }]
    );
    assert_eq!(detalhe(CENARIO), None);
    let geradora = lista(GERADORA);
    assert_eq!(geradora.total, 1);
    assert_eq!(geradora.linhas[0].numero, NUMERO);
    assert_eq!(
        geradora.linhas[0].estado,
        if ultimo {
            "Retornado"
        } else {
            "Disponibilizado"
        }
    );
    assert_eq!(detalhe(GERADORA).as_ref(), Some(membros_antes));
    if ultimo {
        assert_eq!(lista(OUTRA).total, 0);
        assert_eq!(detalhe(OUTRA), None);
    } else {
        assert_eq!(lista(OUTRA).linhas[0].estado, "Recebido");
        assert_eq!(detalhe(OUTRA).as_ref(), Some(membros_antes));
    }
    let retornados: i64 = banco
        .query_row(
            "SELECT count(*) FROM sim_bloco_vinculo_sintetico WHERE retornado=1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(retornados, if ultimo { 2 } else { 1 });
    let reserva: i64 = banco
        .query_row(
            "SELECT count(*) FROM sim_bloco_numero_retirado
         WHERE (origem,cenario,tipo,numero)=(?1,?2,'assinatura',?3)",
            rusqlite::params![ORIGEM, CENARIO, NUMERO],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reserva, 1);
}
