//! #877: preservação cadastral na confirmação sintética; não replay original.
use super::*;

const OBS_MISTA_BRUTA: &str = "\r\nLinha A\rLinha B\nLinha C &amp; <D> + %\r\n";
const OBS_MISTA_LIDA: &str = "\nLinha A\nLinha B\nLinha C &amp; <D> + %\n";
const NOVA_PRESERVACAO: &str = "Especificação preservando cadastro";

fn banco_perfil_preservacao(observacao: bool, interessado: bool) -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_cadastro();
    let observacao = if observacao { OBS_MISTA_BRUTA } else { "" };
    banco
        .execute(
            "UPDATE processo_criado SET observacoes=?1 WHERE id_procedimento='91'",
            [observacao],
        )
        .unwrap();
    if !interessado {
        banco
            .execute(
                "DELETE FROM processo_criado_interessado WHERE id_processo=(
                     SELECT id FROM processo_criado WHERE id_procedimento='91'
                 )",
                [],
            )
            .unwrap();
    }
    (banco, instalacao)
}

fn foto_preservacao(
    banco: &Connection,
    instalacao: &Instalacao,
) -> (Cadastro, Vec<(String, String, i64)>) {
    let mut consulta = banco
        .prepare("SELECT id_procedimento, id_tipo, nivel FROM processo_criado ORDER BY id")
        .unwrap();
    let tipos = consulta
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    (fotografar(banco, instalacao), tipos)
}

fn conferir_semeadura(
    antes: &Cadastro,
    tipos: &[(String, String, i64)],
    tem_observacao: bool,
    tem_interessado: bool,
) {
    // Contraprova da semeadura: não aceitar sucesso com fixture vazia.
    let bruto = if tem_observacao { OBS_MISTA_BRUTA } else { "" };
    let semeadura_observacoes = antes.observacoes
        == [
            ("91".to_owned(), bruto.to_owned()),
            ("92".to_owned(), "Sentinela".to_owned()),
        ];
    assert!(semeadura_observacoes);
    let mut interessados = Vec::new();
    if tem_interessado {
        interessados.extend([
            ("91".to_owned(), 0, "021".to_owned(), NOME.to_owned()),
            ("91".to_owned(), 1, "21".to_owned(), NOME.to_owned()),
            ("91".to_owned(), 2, "021".to_owned(), NOME.to_owned()),
            ("91".to_owned(), 3, "020".to_owned(), DISTINTA.to_owned()),
        ]);
    }
    interessados.push((
        "92".to_owned(),
        0,
        "022".to_owned(),
        "Entidade sentinela".to_owned(),
    ));
    let semeadura_interessados = antes.interessados == interessados;
    assert!(semeadura_interessados);
    let semeadura_tipos = tipos
        == [
            ("91".to_owned(), "12".to_owned(), 0),
            ("92".to_owned(), "12".to_owned(), 0),
        ];
    assert!(semeadura_tipos);
    let semeadura_especificacao = antes.anterior.processos[0].2 == ANTERIOR;
    assert!(semeadura_especificacao);
}

fn conferir_releitura(
    leitura: Option<std::process::Output>,
    tem_observacao: bool,
    tem_interessado: bool,
) {
    let leitura = leitura.expect("releitura independente");
    assert_eq!(leitura.status.code(), Some(0));
    let valor: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    let props = &valor["propriedades"];
    let identidade_relida = valor["numero"] == NUP;
    assert!(identidade_relida);
    let especificacao_relida = props["especificacao"] == NOVA_PRESERVACAO;
    assert!(especificacao_relida);
    let tipo_e_nivel_preservados = props["tipo"] == TIPO && props["nivel_de_acesso"] == "publico";
    assert!(tipo_e_nivel_preservados);
    let data_preservada = props["data_de_geracao"] == "01/01/2026";
    assert!(data_preservada);
    let assuntos_preservados = props["assuntos"]
        == serde_json::json!([
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"}
        ]);
    assert!(assuntos_preservados);
    let observacao = if tem_observacao { OBS_MISTA_LIDA } else { "" };
    let observacoes_relidas = props["observacoes"] == observacao;
    assert!(observacoes_relidas);
    let nomes: &[&str] = if tem_interessado {
        &[NOME, NOME, NOME, DISTINTA]
    } else {
        &[]
    };
    let interessados_relidos = props["interessados"] == serde_json::json!(nomes);
    assert!(interessados_relidos);
}

fn conferir_preservacao(
    preparar: fn() -> (Connection, Instalacao),
    tem_observacao: bool,
    tem_interessado: bool,
) {
    let (saida, leitura, (pedidos, pedidos_releitura), (mut antes, tipos), depois) =
        executar_em_bancada_com_fases(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--especificacao",
                NOVA_PRESERVACAO,
                "--confirmar",
            ],
            true,
            false,
            preparar,
            foto_preservacao,
            |_, _| {},
        );

    let posts = pedidos
        .iter()
        .chain(&pedidos_releitura)
        .filter(|p| p.starts_with("POST "))
        .count();
    let post = pedidos
        .iter()
        .position(|p| p == "POST procedimento_alterar 302");
    let get_pre = post.map_or_else(
        || pedidos.iter().any(|p| p == "GET procedimento_alterar 200"),
        |i| {
            pedidos[..i]
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        },
    );
    let get_posterior = post.is_some_and(|i| {
        pedidos[i + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    });
    let get_releitura = pedidos_releitura
        .iter()
        .any(|p| p == "GET procedimento_alterar 200");
    let guarda = String::from_utf8_lossy(&saida.stderr).contains("CadastroForaDoPerfilSintetico");
    let foto_igual = antes == depois.0 && tipos == depois.1;
    let delta = depois.0.total_changes - antes.total_changes;
    eprintln!(
        "preservacao observacao={tem_observacao} interessados={tem_interessado} exit={:?} stdout_vazio={} guarda={guarda} foto_igual={foto_igual} delta={delta} posts={posts} post302={} get_pre={get_pre} get_pos={get_posterior} get_indep={get_releitura} releitura={}",
        saida.status.code(),
        saida.stdout.is_empty(),
        post.is_some(),
        leitura.is_some(),
    );

    conferir_semeadura(&antes, &tipos, tem_observacao, tem_interessado);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "confirmação do perfil sintético"
    );
    assert_eq!(posts, 1);
    assert!(post.is_some());
    assert!(get_pre && get_posterior && get_releitura);

    let resultado: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    let identidade_resultado = resultado["numero"] == NUP && resultado["id_procedimento"] == "91";
    assert!(identidade_resultado);
    let confirmacao_alterada = resultado["confirmado"] == true && resultado["alterado"] == true;
    assert!(confirmacao_alterada);
    let alteracao_necessaria = resultado["alteracao_necessaria"] == true;
    assert!(alteracao_necessaria);
    let sem_reconciliacao = resultado["reconciliado_por_leitura"] == false;
    assert!(sem_reconciliacao);
    let especificacao_anterior_correta = resultado["especificacao_anterior"] == ANTERIOR;
    assert!(especificacao_anterior_correta);
    let especificacao_pedida_correta = resultado["especificacao_pedida"] == NOVA_PRESERVACAO;
    assert!(especificacao_pedida_correta);

    conferir_releitura(leitura, tem_observacao, tem_interessado);

    NOVA_PRESERVACAO.clone_into(&mut antes.anterior.processos[0].2);
    antes.total_changes += 1;
    let cadastro_preservado = (antes, tipos) == depois;
    assert!(cadastro_preservado, "somente a especificação pode mudar");
}

#[test]
fn confirma_preservando_so_observacao() {
    conferir_preservacao(|| banco_perfil_preservacao(true, false), true, false);
}

#[test]
fn confirma_preservando_so_interessados() {
    conferir_preservacao(|| banco_perfil_preservacao(false, true), false, true);
}

#[test]
fn confirma_preservando_observacao_e_interessados() {
    conferir_preservacao(|| banco_perfil_preservacao(true, true), true, true);
}

#[test]
fn confirma_preservando_controle_vazio() {
    conferir_preservacao(|| banco_perfil_preservacao(false, false), false, false);
}
