use clap::CommandFactory;
use std::collections::BTreeSet;

const PARTES: [&str; 8] = [
    include_str!("../docs/performance/matriz-requisicoes.md"),
    include_str!("../docs/performance/matriz-requisicoes-blocos.md"),
    include_str!("../docs/performance/matriz-requisicoes-processos-documentos.md"),
    include_str!("../docs/performance/matriz-requisicoes-processos-situacao.md"),
    include_str!("../docs/performance/matriz-requisicoes-documentos.md"),
    include_str!("../docs/performance/matriz-requisicoes-documentos-edicao.md"),
    include_str!("../docs/performance/matriz-requisicoes-unidades.md"),
    include_str!("../docs/performance/matriz-requisicoes-sessao.md"),
];

fn operacao(dominio: &str, comando: &str) -> String {
    match (dominio, comando) {
        ("cadastro", "listar-tipos-processo") => "cadastro.listar".into(),
        ("credenciais", "salvar" | "status" | "excluir") => "credenciais.cofre".into(),
        ("documento", "incluir-externo") => "documento.incluir-externo".into(),
        ("grupo-envio", "listar") => "unidade.listar_grupos_envio".into(),
        ("marcador", "listar") => "unidade.listar_marcadores".into(),
        ("unidade", "gerados" | "recebidos") => "unidade.listar_processos".into(),
        ("unidade", "retornos") => "unidade.listar_retornos".into(),
        ("unidade", "sobrestados") => "unidade.listar_sobrestados".into(),
        ("login", "") => "sessao.login".into(),
        ("setup", "") => "sessao.setup".into(),
        ("status", "") => "sessao.status".into(),
        ("esquema", "") => "cli.esquema".into(),
        ("wizard", "") => "perfil.criar".into(),
        _ => {
            let verbo = if comando.is_empty() { "obter" } else { comando };
            format!("{}.{}", dominio.replace('-', "_"), verbo.replace('-', "_"))
        }
    }
}

#[test]
fn a_matriz_cobre_os_comandos_declarados_no_clap() {
    let registradas: BTreeSet<_> = PARTES
        .iter()
        .flat_map(|parte| parte.lines())
        .filter_map(|linha| {
            linha
                .strip_prefix("| `")?
                .split_once("` |")
                .map(|(id, _)| id)
        })
        .collect();
    let cli = crate::Cli::command();
    let mut faltam = Vec::new();
    for dominio in cli.get_subcommands() {
        let nome = dominio.get_name();
        // A lista de subcomandos de bloco tem uma verificação em cli_bloco.rs.
        if matches!(nome, "help" | "bloco") {
            continue;
        }
        let mut subcomandos = dominio
            .get_subcommands()
            .map(clap::Command::get_name)
            .filter(|nome| *nome != "help")
            .peekable();
        let tem_leitura_posicional = matches!(nome, "processo" | "documento");
        if subcomandos.peek().is_none() || tem_leitura_posicional {
            let id = operacao(nome, "");
            if !registradas.contains(id.as_str()) {
                faltam.push(id);
            }
        }
        for subcomando in subcomandos {
            let id = operacao(nome, subcomando);
            if !registradas.contains(id.as_str()) {
                faltam.push(id);
            }
        }
    }
    assert!(
        faltam.is_empty(),
        "Comandos sem linha na matriz: {faltam:?}"
    );
}
