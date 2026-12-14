use super::*;
use iesei::criacao_processo::AssuntoDoProcesso;

#[test]
fn propriedades_projetam_lista_vazia_e_identidades_lexicais_em_ordem() {
    let mut criado = Criado {
        id_procedimento: "91".to_owned(),
        nup: "00000.000001/2026-01".to_owned(),
        id_tipo: "12".to_owned(),
        tipo: "Ensaio".to_owned(),
        especificacao: "Cadastro".to_owned(),
        assuntos: Vec::new(),
        interessados: Vec::new(),
        observacoes: String::new(),
        nivel: 0,
        hipotese_id: None,
        hipotese_nome: None,
        prioridade_id: None,
        prioridade_nome: None,
    };
    let vazio = propriedades_html(&criado, &[]);
    assert!(
        vazio
            .corpo
            .contains("<select id='selAssuntos' name='selAssuntos' multiple></select>")
    );

    criado.assuntos = [
        ("022", "000.02 - A & B <C>"),
        ("0022", "000.02 - A & B <C>"),
        ("022", "000.02 - A & B <C>"),
    ]
    .map(|(id, rotulo)| AssuntoDoProcesso {
        id: id.to_owned(),
        rotulo: rotulo.to_owned(),
    })
    .to_vec();
    let resposta = propriedades_html(&criado, &[]);
    let esperado = concat!(
        "<select id='selAssuntos' name='selAssuntos' multiple>",
        "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "<option value='0022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
        "</select>"
    );
    assert!(resposta.corpo.contains(esperado));
    assert!(
        resposta
            .corpo
            .contains("<input type='hidden' id='hdnAssuntos' name='hdnAssuntos' value=''>")
    );
}

#[test]
fn remover_assunto_com_fotografia_antiga_preserva_ultimo_id() {
    use iesei::criacao_processo::{TipoDeProcesso, criar, ler_criado, registrar};

    let banco = Connection::open_in_memory().unwrap();
    iesei::banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cenario = "corrida";
    let tipo = TipoDeProcesso {
        id: "12".into(),
        nome: "Ensaio".into(),
        id_assunto: "21".into(),
        assunto: "000.01 - Assunto de Ensaio".into(),
    };
    registrar(&banco, &instalacao, cenario, &tipo).unwrap();
    let criado = criar(&banco, &instalacao, cenario, &tipo.id, "Cadastro", "ORIGEM").unwrap();
    banco
        .execute(
            "UPDATE processo_criado SET nivel=1, hipotese_id='031', hipotese_nome='Base A'
             WHERE id_procedimento=?1",
            [&criado.id_procedimento],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO processo_criado_assunto (id_processo,posicao,id_assunto,assunto)
             SELECT p.id, x.posicao, '022', '000.02 - Sugestão posterior'
             FROM processo_criado p CROSS JOIN (SELECT 1 AS posicao UNION ALL SELECT 2) x
             WHERE p.id_procedimento=?1",
            [&criado.id_procedimento],
        )
        .unwrap();
    let ler = || {
        ler_criado(&banco, &instalacao, cenario, &criado.id_procedimento)
            .unwrap()
            .unwrap()
    };
    let foto = ler();
    let anterior = "21±000.01 - Assunto de Ensaio¥022±000.02 - Sugestão posterior¥022±000.02 - Sugestão posterior";
    let primeira = assuntos::alterar(
        &banco,
        &instalacao,
        cenario,
        &foto,
        anterior,
        "022±000.02 - Sugestão posterior¥022±000.02 - Sugestão posterior",
    );
    assert_eq!(primeira.estado, Estado::Redirecionamento);
    let mut esperado = foto.clone();
    esperado.assuntos.retain(|a| a.id == "022");
    assert_eq!(ler(), esperado);

    let segunda = assuntos::alterar(
        &banco,
        &instalacao,
        cenario,
        &foto,
        anterior,
        "21±000.01 - Assunto de Ensaio",
    );
    assert_eq!(segunda.estado, Estado::RequisicaoInvalida);
    assert_eq!(ler(), esperado);
}

#[test]
fn retirada_assunto_recusa_contagem_desatualizada_sem_mutacao() {
    use iesei::criacao_processo::{TipoDeProcesso, criar, ler_criado, registrar};

    let banco = Connection::open_in_memory().unwrap();
    iesei::banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cenario = "corrida";
    let tipo = TipoDeProcesso {
        id: "12".into(),
        nome: "Ensaio".into(),
        id_assunto: "21".into(),
        assunto: "000.01 - Assunto de Ensaio".into(),
    };
    registrar(&banco, &instalacao, cenario, &tipo).unwrap();
    let criado = criar(&banco, &instalacao, cenario, &tipo.id, "Cadastro", "ORIGEM").unwrap();
    banco
        .execute(
            "UPDATE processo_criado SET nivel=1, hipotese_id='031', hipotese_nome='Base A'
             WHERE id_procedimento=?1",
            [&criado.id_procedimento],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO processo_criado_assunto (id_processo,posicao,id_assunto,assunto)
             SELECT p.id, x.posicao, '022', '000.02 - Sugestão posterior'
             FROM processo_criado p CROSS JOIN (SELECT 1 AS posicao UNION ALL SELECT 2) x
             WHERE p.id_procedimento=?1",
            [&criado.id_procedimento],
        )
        .unwrap();
    let ler = || {
        ler_criado(&banco, &instalacao, cenario, &criado.id_procedimento)
            .unwrap()
            .unwrap()
    };
    let foto = ler();
    let anterior = "21±000.01 - Assunto de Ensaio¥022±000.02 - Sugestão posterior¥022±000.02 - Sugestão posterior";
    banco
        .execute(
            "DELETE FROM processo_criado_assunto WHERE posicao=2
             AND id_processo IN (SELECT id FROM processo_criado WHERE id_procedimento=?1)",
            [&criado.id_procedimento],
        )
        .unwrap();
    let antes = ler();
    let pedido = "21±000.01 - Assunto de Ensaio";
    let resposta = assuntos::alterar(&banco, &instalacao, cenario, &foto, anterior, pedido);
    assert_eq!(resposta.estado, Estado::RequisicaoInvalida);
    assert_eq!(ler(), antes);
    let anterior = "21±000.01 - Assunto de Ensaio¥022±000.02 - Sugestão posterior";
    let resposta = assuntos::alterar(&banco, &instalacao, cenario, &antes, anterior, pedido);
    assert_eq!(resposta.estado, Estado::Redirecionamento);
    let mut esperado = antes;
    esperado.assuntos.retain(|a| a.id != "022");
    assert_eq!(ler(), esperado);
}
