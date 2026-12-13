use super::*;
use clap::Parser;

fn parse(args: &[&str]) -> Result<AlterarArgs, clap::Error> {
    #[derive(clap::Parser)]
    struct Wrap {
        #[command(flatten)]
        args: AlterarArgs,
    }
    Wrap::try_parse_from(std::iter::once("alterar").chain(args.iter().copied())).map(|w| w.args)
}

fn detalhes_exemplo() -> Detalhes {
    Detalhes {
        id: "007".to_owned(),
        nome: "Equipe Atual".to_owned(),
        descricao: "Descrição Atual".to_owned(),
        emails: consulta::enderecos("1±um@example.test±Um¥2±dois@example.test±Dois").unwrap(),
    }
}

#[test]
fn exige_ao_menos_um_campo_para_alterar() {
    assert!(parse(&["007"]).is_err());
}

#[test]
fn membro_conflita_com_adicionar_e_remover() {
    assert!(parse(&["007", "--membro", "a@b.test=A", "--adicionar", "c@d.test=C"]).is_err());
    assert!(
        parse(&[
            "007",
            "--membro",
            "a@b.test=A",
            "--remover",
            "um@example.test"
        ])
        .is_err()
    );
}

#[test]
fn rejeita_nome_em_branco_e_emails_duplicados() {
    let vazio = parse(&["007", "--nome", "   "]).unwrap();
    assert!(validar_entrada(&vazio).is_err());

    let dup_membro = parse(&[
        "007",
        "--membro",
        "A@example.test=Um",
        "--membro",
        "a@example.test=Dois",
    ])
    .unwrap();
    assert!(validar_entrada(&dup_membro).is_err());

    let dup_add = parse(&[
        "007",
        "--adicionar",
        "novo@example.test=Um",
        "--adicionar",
        "NOVO@example.test=Dois",
    ])
    .unwrap();
    assert!(validar_entrada(&dup_add).is_err());

    let dup_rem = parse(&[
        "007",
        "--remover",
        "um@example.test",
        "--remover",
        "UM@example.test",
    ])
    .unwrap();
    assert!(validar_entrada(&dup_rem).is_err());
}

#[test]
fn alteracao_parcial_preserva_campos_omitidos() {
    let atual = detalhes_exemplo();

    let so_nome = parse(&["007", "--nome", "  Novo Nome  "]).unwrap();
    let res = resolver_dados(&so_nome, &atual).unwrap();
    assert_eq!(res.nome, "Novo Nome");
    assert_eq!(res.descricao, "Descrição Atual");
    assert_eq!(res.membros.len(), 2);

    let so_desc = parse(&["007", "--descricao", ""]).unwrap();
    let res = resolver_dados(&so_desc, &atual).unwrap();
    assert_eq!(res.nome, "Equipe Atual");
    assert_eq!(res.descricao, "");
    assert_eq!(res.membros.len(), 2);

    let add = parse(&["007", "--adicionar", "tres@example.test=Três"]).unwrap();
    let res = resolver_dados(&add, &atual).unwrap();
    assert_eq!(res.nome, "Equipe Atual");
    assert_eq!(res.descricao, "Descrição Atual");
    assert_eq!(res.membros.len(), 3);
    assert_eq!(res.membros[2].email, "tres@example.test");

    let rem = parse(&["007", "--remover", "UM@example.test"]).unwrap();
    let res = resolver_dados(&rem, &atual).unwrap();
    assert_eq!(res.membros.len(), 1);
    assert_eq!(res.membros[0].email, "dois@example.test");

    let substituir = parse(&[
        "007",
        "--remover",
        "um@example.test",
        "--adicionar",
        "um@example.test=Atualizado",
    ])
    .unwrap();
    let res = resolver_dados(&substituir, &atual).unwrap();
    assert_eq!(res.membros.len(), 2);
    assert_eq!(res.membros[1].descricao, "Atualizado");
}

#[test]
fn rejeita_ausente_repetido_e_no_op() {
    let atual = detalhes_exemplo();

    let ausente = parse(&["007", "--remover", "nao@example.test"]).unwrap();
    assert!(
        resolver_dados(&ausente, &atual)
            .unwrap_err()
            .to_string()
            .contains("ausente")
    );

    let presente = parse(&["007", "--adicionar", "UM@example.test=Outro"]).unwrap();
    assert!(
        resolver_dados(&presente, &atual)
            .unwrap_err()
            .to_string()
            .contains("já presente")
    );

    let noop = parse(&["007", "--nome", "Equipe Atual"]).unwrap();
    assert!(
        resolver_dados(&noop, &atual)
            .unwrap_err()
            .to_string()
            .contains("Nenhuma alteração efetiva")
    );
}

#[test]
fn membros_equivalentes_aceita_reordenacao_do_sei() {
    let atuais = consulta::enderecos(
        "18±um@example.test±Um¥20±tres@example.test±Tres¥19±dois@example.test±Dois",
    )
    .unwrap();
    let pedidos = vec![
        Membro {
            email: "um@example.test".into(),
            descricao: "Um".into(),
        },
        Membro {
            email: "dois@example.test".into(),
            descricao: "Dois".into(),
        },
        Membro {
            email: "tres@example.test".into(),
            descricao: "Tres".into(),
        },
    ];
    assert!(membros_equivalentes(&pedidos, &atuais));
}
