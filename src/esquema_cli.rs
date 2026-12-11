//! Ajuda por substantivo e contrato de comandos derivados da superfície Clap.
use crate::Cli;
use clap::CommandFactory;
use serde_json::json;

pub(crate) fn show_noun_help(noun: &str) {
    let mut root = Cli::command();
    if let Some(command) = root.find_subcommand_mut(noun) {
        let _ = command.print_help();
        println!();
    }
}

pub(crate) fn mostrar_esquema(json_mode: bool) {
    let mut comandos: Vec<_> = Cli::command()
        .get_subcommands()
        .map(|c| c.get_name().to_owned())
        .collect();
    comandos.sort();
    if json_mode {
        println!(
            "{}",
            json!({"comandos": comandos, "versao": env!("CARGO_PKG_VERSION")})
        );
    } else {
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
}
