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

fn item_exemplo() -> TextoPadrao {
    TextoPadrao {
        id: "700".to_owned(),
        nome: "Modelo Atual".to_owned(),
        descricao: "Descrição Atual".to_owned(),
        consultas: vec![],
        alteracoes: vec![],
        exclusoes: vec![],
    }
}

#[test]
fn exige_ao_menos_um_campo_para_alterar() {
    assert!(parse(&["700"]).is_err());
}

#[test]
fn rejeita_nome_vazio_ou_conteudo_vazio() {
    let vazio = parse(&["700", "--nome", "   "]).unwrap();
    assert!(validar_entrada(&vazio).is_err());

    let dir = std::env::temp_dir().join(format!("tp-vazio-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("vazio.html");
    std::fs::write(&arq, "   \n").unwrap();
    let arq_vazio = parse(&["700", "--conteudo-arquivo", arq.to_str().unwrap()]).unwrap();
    let err = validar_entrada(&arq_vazio).err().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(err.to_string().contains("conteúdo HTML não vazio"));
}

#[test]
fn alteracao_parcial_preserva_campos_omitidos_e_recusa_no_op() {
    let item = item_exemplo();
    let atual_html = "<p>Corpo Atual</p>";

    let so_nome = validar_entrada(&parse(&["700", "--nome", "  Novo Nome "]).unwrap()).unwrap();
    let res = resolver_dados(&so_nome, &item, atual_html).unwrap();
    assert_eq!(res.nome, "Novo Nome");
    assert_eq!(res.descricao, "Descrição Atual");
    assert_eq!(res.conteudo, atual_html);

    let so_desc = validar_entrada(&parse(&["700", "--descricao", ""]).unwrap()).unwrap();
    let res = resolver_dados(&so_desc, &item, atual_html).unwrap();
    assert_eq!(res.nome, "Modelo Atual");
    assert_eq!(res.descricao, "");
    assert_eq!(res.conteudo, atual_html);

    let noop = validar_entrada(&parse(&["700", "--nome", "Modelo Atual"]).unwrap()).unwrap();
    let err = resolver_dados(&noop, &item, atual_html).unwrap_err();
    assert!(err.to_string().contains("Nenhuma alteração efetiva"));
}
