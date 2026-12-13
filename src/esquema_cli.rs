//! Ajuda por substantivo e contrato de comandos derivados da superfície Clap.
use crate::Cli;
use clap::CommandFactory;
use serde::Serialize;
use serde_json::json;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct OperacaoDoEsquema {
    comando: String,
    efeito: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    confirmacao: Option<&'static str>,
    opcoes: Vec<String>,
}

pub(crate) fn show_noun_help(noun: &str) {
    let mut root = Cli::command();
    if let Some(command) = root.find_subcommand_mut(noun) {
        let _ = command.print_help();
        println!();
    }
}

fn operacao_do_comando(comando: String, cmd: &clap::Command) -> OperacaoDoEsquema {
    let mut opcoes: Vec<String> = cmd
        .get_arguments()
        .filter(|arg| !arg.is_global_set() && !arg.is_hide_set())
        .filter_map(|arg| arg.get_long())
        .filter(|nome| !matches!(*nome, "help" | "version" | "json" | "unidade"))
        .map(|nome| format!("--{nome}"))
        .collect();
    opcoes.sort();
    opcoes.dedup();
    let confirmacao = if opcoes.iter().any(|o| o == "--confirmar") {
        Some("flag_confirmar")
    } else if opcoes.iter().any(|o| o == "--confirmar-previa") {
        Some("arquivo_previa")
    } else {
        None
    };
    let efeito = if matches!(
        comando.as_str(),
        "ies unidade colunas"
            | "ies processo anotar"
            | "ies processo prazo"
            | "ies documento salvar"
    ) {
        "leitura_ou_escrita"
    } else if confirmacao.is_some()
        || matches!(
            comando.as_str(),
            "ies setup"
                | "ies wizard"
                | "ies login"
                | "ies credenciais salvar"
                | "ies credenciais excluir"
        )
    {
        "escrita"
    } else {
        "leitura"
    };
    OperacaoDoEsquema {
        comando,
        efeito,
        confirmacao,
        opcoes,
    }
}

fn coletar_operacoes(cmd: &clap::Command, prefixo: &str, saida: &mut Vec<OperacaoDoEsquema>) {
    for sub in cmd.get_subcommands().filter(|c| c.get_name() != "help") {
        let caminho = format!("{prefixo} {}", sub.get_name());
        let subs: Vec<_> = sub
            .get_subcommands()
            .filter(|c| c.get_name() != "help")
            .collect();
        if subs.is_empty() || sub.get_positionals().next().is_some() {
            saida.push(operacao_do_comando(caminho.clone(), sub));
        }
        if !subs.is_empty() {
            coletar_operacoes(sub, &caminho, saida);
        }
    }
}

fn esquema_json() -> serde_json::Value {
    let raiz = Cli::command();
    let mut comandos: Vec<_> = raiz
        .get_subcommands()
        .filter(|c| c.get_name() != "help")
        .map(|c| c.get_name().to_owned())
        .collect();
    comandos.sort();
    let mut operacoes = Vec::new();
    coletar_operacoes(&raiz, "ies", &mut operacoes);
    operacoes.sort_by(|a, b| a.comando.cmp(&b.comando));
    json!({
        "comandos": comandos,
        "operacoes": operacoes,
        "versao": env!("CARGO_PKG_VERSION"),
    })
}

pub(crate) fn mostrar_esquema(json_mode: bool) {
    if json_mode {
        println!("{}", esquema_json());
    } else {
        let mut comandos: Vec<_> = Cli::command()
            .get_subcommands()
            .filter(|c| c.get_name() != "help")
            .map(|c| c.get_name().to_owned())
            .collect();
        comandos.sort();
        println!("Comandos do IES: {}", comandos.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caminhos(comando: &clap::Command, prefixo: &str, saida: &mut Vec<String>) {
        for subcomando in comando.get_subcommands() {
            let caminho = format!("{prefixo} {}", subcomando.get_name());
            caminhos(subcomando, &caminho, saida);
            saida.push(caminho);
        }
    }

    #[test]
    fn inventario_de_estados_cobre_os_comandos_canonicos() {
        let inventario = include_str!("../docs/arquitetura/inventario-de-estados-da-cli.md");
        let mut registrados: Vec<_> = inventario
            .lines()
            .filter_map(|linha| linha.split('|').nth(1))
            .filter(|coluna| coluna.trim_start().starts_with("`ies "))
            .flat_map(|comandos| comandos.split('`').skip(1).step_by(2))
            .map(str::to_owned)
            .collect();
        registrados.sort();
        let mut declarados = Vec::new();
        caminhos(&Cli::command(), "ies", &mut declarados);
        declarados.sort();
        assert_eq!(registrados, declarados);
    }

    #[test]
    fn esquema_json_expoe_operacoes_efeito_e_confirmacao() {
        let valor = esquema_json();
        let operacoes = valor["operacoes"].as_array().unwrap();
        let achar = |cmd: &str| {
            operacoes
                .iter()
                .find(|op| op["comando"] == cmd)
                .unwrap_or_else(|| panic!("operacao ausente: {cmd}"))
        };
        let concluir = achar("ies processo concluir");
        assert_eq!(concluir["efeito"], "escrita");
        assert_eq!(concluir["confirmacao"], "flag_confirmar");
        assert_eq!(
            concluir["opcoes"],
            json!([
                "--confirmar",
                "--reabrir-ate",
                "--reabrir-dias",
                "--reabrir-dias-uteis"
            ])
        );

        let grupo_alterar = achar("ies grupo-envio alterar");
        assert_eq!(grupo_alterar["efeito"], "escrita");
        assert_eq!(grupo_alterar["confirmacao"], "flag_confirmar");

        let colunas = achar("ies unidade colunas");
        assert_eq!(colunas["efeito"], "leitura_ou_escrita");
        assert_eq!(colunas["confirmacao"], "flag_confirmar");

        let processo = achar("ies processo");
        assert_eq!(processo["efeito"], "leitura");
        assert!(processo.get("confirmacao").is_none());

        let login = achar("ies login");
        assert_eq!(login["efeito"], "escrita");
    }
}
