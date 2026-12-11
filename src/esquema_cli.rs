//! Ajuda por substantivo e contrato de comandos derivados da superfície Clap.
use crate::Cli;
use clap::CommandFactory;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum EfeitoDoComando {
    Leitura,
    Escrita,
    LeituraOuEscrita,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ModoConfirmacao {
    FlagConfirmar,
    ArquivoPrevia,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct OperacaoDoEsquema {
    comando: String,
    efeito: EfeitoDoComando,
    #[serde(skip_serializing_if = "Option::is_none")]
    confirmacao: Option<ModoConfirmacao>,
    opcoes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    conflitos: Vec<[String; 2]>,
}

pub(crate) fn show_noun_help(noun: &str) {
    let mut root = Cli::command();
    if let Some(command) = root.find_subcommand_mut(noun) {
        let _ = command.print_help();
        println!();
    }
}

fn rotulo_do_argumento(arg: &clap::Arg) -> Option<String> {
    if arg.is_global_set() || arg.is_hide_set() {
        return None;
    }
    if let Some(nome) = arg.get_long() {
        if matches!(nome, "help" | "version" | "json" | "unidade") {
            return None;
        }
        return Some(format!("--{nome}"));
    }
    if let Some(curto) = arg.get_short() {
        return Some(format!("-{curto}"));
    }
    if arg.is_positional() {
        let nome = arg
            .get_value_names()
            .and_then(|nomes| nomes.first())
            .map_or_else(|| arg.get_id().as_str(), clap::builder::Str::as_str);
        return Some(format!("<{nome}>"));
    }
    None
}

fn registrar_conflito(pares: &mut BTreeSet<[String; 2]>, a: String, b: String) {
    if a == b {
        return;
    }
    let par = if a < b { [a, b] } else { [b, a] };
    pares.insert(par);
}

fn expandir_grupo(
    cmd: &clap::Command,
    id: &clap::Id,
    visitados: &mut HashSet<String>,
    saida: &mut Vec<String>,
) {
    if let Some(arg) = cmd.get_arguments().find(|arg| arg.get_id() == id) {
        if let Some(rotulo) = rotulo_do_argumento(arg) {
            saida.push(rotulo);
        }
        return;
    }
    if !visitados.insert(id.as_str().to_owned()) {
        return;
    }
    if let Some(grupo) = cmd.get_groups().find(|grupo| grupo.get_id() == id) {
        for membro in grupo.get_args() {
            expandir_grupo(cmd, membro, visitados, saida);
        }
    }
}

fn conflitos_do_comando(cmd: &clap::Command) -> Vec<[String; 2]> {
    let mut pares = BTreeSet::new();
    let visiveis: Vec<String> = cmd
        .get_arguments()
        .filter_map(rotulo_do_argumento)
        .collect();

    for arg in cmd.get_arguments() {
        let Some(origem) = rotulo_do_argumento(arg) else {
            continue;
        };
        for outro in cmd.get_arg_conflicts_with(arg) {
            if let Some(alvo) = rotulo_do_argumento(outro) {
                registrar_conflito(&mut pares, origem.clone(), alvo);
            }
        }
        if arg.is_exclusive_set() {
            for outro in &visiveis {
                registrar_conflito(&mut pares, origem.clone(), outro.clone());
            }
        }
    }

    for grupo in cmd.get_groups() {
        if grupo.clone().is_multiple() {
            continue;
        }
        let mut membros = Vec::new();
        let mut visitados = HashSet::new();
        for id in grupo.get_args() {
            expandir_grupo(cmd, id, &mut visitados, &mut membros);
        }
        let mut resto = membros.as_slice();
        while let Some((primeiro, outros)) = resto.split_first() {
            for segundo in outros {
                registrar_conflito(&mut pares, primeiro.clone(), segundo.clone());
            }
            resto = outros;
        }
    }

    pares.into_iter().collect()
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
        Some(ModoConfirmacao::FlagConfirmar)
    } else if opcoes.iter().any(|o| o == "--confirmar-previa") {
        Some(ModoConfirmacao::ArquivoPrevia)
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
        EfeitoDoComando::LeituraOuEscrita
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
        EfeitoDoComando::Escrita
    } else {
        EfeitoDoComando::Leitura
    };
    let conflitos = conflitos_do_comando(cmd);
    OperacaoDoEsquema {
        comando,
        efeito,
        confirmacao,
        opcoes,
        conflitos,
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

fn operacoes_do_esquema() -> Vec<OperacaoDoEsquema> {
    let mut raiz = Cli::command();
    raiz.build();
    let mut operacoes = Vec::new();
    coletar_operacoes(&raiz, "ies", &mut operacoes);
    operacoes.sort_by(|a, b| a.comando.cmp(&b.comando));
    operacoes
}

fn esquema_json() -> serde_json::Value {
    let raiz = Cli::command();
    let mut comandos: Vec<_> = raiz
        .get_subcommands()
        .filter(|c| c.get_name() != "help")
        .map(|c| c.get_name().to_owned())
        .collect();
    comandos.sort();
    let operacoes = operacoes_do_esquema();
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
        assert_eq!(concluir["opcoes"], json!(["--confirmar"]));

        let grupo_alterar = achar("ies grupo-envio alterar");
        assert_eq!(grupo_alterar["efeito"], "escrita");
        assert_eq!(grupo_alterar["confirmacao"], "arquivo_previa");

        let colunas = achar("ies unidade colunas");
        assert_eq!(colunas["efeito"], "leitura_ou_escrita");
        assert_eq!(colunas["confirmacao"], "flag_confirmar");

        let processo = achar("ies processo");
        assert_eq!(processo["efeito"], "leitura");
        assert!(processo.get("confirmacao").is_none());

        let login = achar("ies login");
        assert_eq!(login["efeito"], "escrita");
    }

    #[test]
    fn enums_de_efeito_e_confirmacao_serializam_com_strings_canonicas() {
        assert_eq!(json!(EfeitoDoComando::Leitura), json!("leitura"));
        assert_eq!(json!(EfeitoDoComando::Escrita), json!("escrita"));
        assert_eq!(
            json!(EfeitoDoComando::LeituraOuEscrita),
            json!("leitura_ou_escrita")
        );
        assert_eq!(
            json!(ModoConfirmacao::FlagConfirmar),
            json!("flag_confirmar")
        );
        assert_eq!(
            json!(ModoConfirmacao::ArquivoPrevia),
            json!("arquivo_previa")
        );
    }

    #[test]
    fn esquema_expoe_conflitos_declarados_no_clap_de_forma_ordenada() {
        let valor = esquema_json();
        let operacoes = valor["operacoes"].as_array().unwrap();
        let achar = |cmd: &str| {
            operacoes
                .iter()
                .find(|op| op["comando"] == cmd)
                .unwrap_or_else(|| panic!("operacao ausente: {cmd}"))
        };

        assert!(achar("ies processo concluir").get("conflitos").is_none());
        assert_eq!(
            achar("ies processo")["conflitos"],
            json!([
                ["--andamentos-completos", "--sem-andamentos"],
                ["--ids-propriedades", "--sem-propriedades"],
            ])
        );
        assert_eq!(
            achar("ies documento incluir-externo")["conflitos"],
            json!([["--confirmar", "--consultar-sei"]])
        );
        assert_eq!(
            achar("ies documento criar")["conflitos"],
            json!([
                ["--confirmar", "--modelo"],
                ["--confirmar", "--texto-padrao"],
                ["--modelo", "--texto-padrao"],
            ])
        );
        assert_eq!(
            achar("ies documento salvar")["conflitos"],
            json!([
                ["--confirmar", "--listar-copias"],
                ["--listar-copias", "--versao"],
                ["--listar-copias", "--vincular-referencias"],
            ])
        );
        assert_eq!(
            achar("ies status")["conflitos"],
            json!([
                ["--verificar-arquivos", "--verificar-controle-web"],
                ["--verificar-arquivos", "--verificar-sessao-local"],
                ["--verificar-controle-web", "--verificar-sessao-local"],
            ])
        );
        assert_eq!(
            achar("ies processo ponto-de-controle")["conflitos"],
            json!([["--ponto", "--retirar"]])
        );
        assert_eq!(
            achar("ies bloco incluir")["conflitos"],
            json!([["--documento", "--processo"]])
        );
        assert_eq!(
            achar("ies unidade listar-processos")["conflitos"],
            json!([["--pagina", "--todas"]])
        );
        assert_eq!(
            achar("ies documento buscar")["conflitos"],
            json!([["--continuar", "<TERMO>"]])
        );

        let busca_processo = achar("ies processo buscar");
        assert_eq!(
            busca_processo["conflitos"],
            json!([["--contato", "--interessado"], ["--continuar", "<TERMO>"],])
        );
        assert!(
            !busca_processo["opcoes"]
                .as_array()
                .unwrap()
                .contains(&json!("--com-continuacao"))
        );

        let alterar = achar("ies processo alterar");
        let conflitos_alterar = alterar["conflitos"].as_array().unwrap();
        assert!(conflitos_alterar.contains(&json!(["--especificacao", "--incluir-assunto"])));
        assert!(conflitos_alterar.contains(&json!(["--incluir-assunto", "--incluir-interessado"])));
        assert!(conflitos_alterar.contains(&json!(["--observacao", "--tipo"])));
        assert!(!conflitos_alterar.contains(&json!(["--especificacao", "--observacao"])));
        assert!(!conflitos_alterar.contains(&json!(["--especificacao", "--tipo"])));
    }

    #[test]
    fn paridade_total_das_operacoes_e_exclusoes_no_clap() {
        use clap::Parser;

        let operacoes = operacoes_do_esquema();
        assert!(!operacoes.is_empty());

        let mut anteriores = String::new();
        for op in &operacoes {
            assert!(
                op.comando > anteriores,
                "operacoes devem estar estritamente ordenadas: {} <= {}",
                op.comando,
                anteriores
            );
            anteriores = op.comando.clone();

            let mut opcoes_ordenadas = op.opcoes.clone();
            opcoes_ordenadas.sort();
            opcoes_ordenadas.dedup();
            assert_eq!(op.opcoes, opcoes_ordenadas, "{}", op.comando);
            for proibida in [
                "--json",
                "--unidade",
                "--help",
                "--version",
                "--com-continuacao",
            ] {
                assert!(
                    !op.opcoes.iter().any(|o| o == proibida),
                    "{} expos {proibida}",
                    op.comando
                );
            }
            for [a, b] in &op.conflitos {
                assert!(a < b, "par fora de ordem em {}: [{a}, {b}]", op.comando);
                if a.starts_with("--") {
                    assert!(op.opcoes.contains(a), "{} falta {a} em opcoes", op.comando);
                }
                if b.starts_with("--") {
                    assert!(op.opcoes.contains(b), "{} falta {b} em opcoes", op.comando);
                }
            }
            match (op.efeito, op.confirmacao) {
                (EfeitoDoComando::Leitura, Some(_)) => {
                    panic!("leitura nao deve exigir confirmacao: {}", op.comando)
                }
                (EfeitoDoComando::Escrita, None) => {
                    assert!(
                        matches!(
                            op.comando.as_str(),
                            "ies setup"
                                | "ies wizard"
                                | "ies login"
                                | "ies credenciais salvar"
                                | "ies credenciais excluir"
                        ),
                        "escrita sem confirmacao inesperada: {}",
                        op.comando
                    );
                }
                (EfeitoDoComando::LeituraOuEscrita, confirmacao) => {
                    assert_eq!(
                        confirmacao,
                        Some(ModoConfirmacao::FlagConfirmar),
                        "leitura_ou_escrita sem --confirmar: {}",
                        op.comando
                    );
                }
                _ => {}
            }
        }

        // Confirma que os comandos principais dual-mode / grupo-envio / bloco / usuario estão presentes.
        for esperado in [
            "ies bloco",
            "ies bloco listar",
            "ies documento",
            "ies documento salvar",
            "ies grupo-envio listar",
            "ies grupo-envio obter",
            "ies grupo-envio criar",
            "ies grupo-envio alterar",
            "ies grupo-envio excluir",
            "ies processo",
            "ies processo anotar",
            "ies processo prazo",
            "ies unidade colunas",
            "ies usuario listar-acessos",
            "ies usuario listar-pesquisas-salvas",
            "ies usuario listar-unidades",
        ] {
            assert!(
                operacoes.iter().any(|op| op.comando == esperado),
                "comando ausente em operacoes: {esperado}"
            );
        }

        // Confirma no parser do Clap que conflitos expostos (incluindo ArgGroups) falham por conflito.
        let casos_conflitantes: &[&[&str]] = &[
            &[
                "ies",
                "status",
                "--verificar-arquivos",
                "--verificar-controle-web",
            ],
            &[
                "ies",
                "processo",
                "--sem-andamentos",
                "--andamentos-completos",
                "0064.001060/2023-08",
            ],
            &[
                "ies",
                "processo",
                "--ids-propriedades",
                "--sem-propriedades",
                "0064.001060/2023-08",
            ],
            &[
                "ies",
                "processo",
                "ponto-de-controle",
                "0064.001060/2023-08",
                "--ponto",
                "A",
                "--retirar",
            ],
            &[
                "ies",
                "processo",
                "alterar",
                "0064.001060/2023-08",
                "--incluir-assunto",
                "10",
                "--incluir-interessado",
                "Maria",
            ],
            &[
                "ies",
                "bloco",
                "incluir",
                "1",
                "--documento",
                "0000001",
                "--processo",
                "0064.001060/2023-08",
            ],
            &[
                "ies",
                "documento",
                "criar",
                "--processo",
                "0064.001060/2023-08",
                "--tipo",
                "Oficio",
                "--modelo",
                "1",
                "--texto-padrao",
                "X",
            ],
            &[
                "ies",
                "documento",
                "incluir-externo",
                "--processo",
                "0064.001060/2023-08",
                "--arquivo",
                "a.pdf",
                "--tipo",
                "Oficio",
                "--consultar-sei",
                "--confirmar",
            ],
            &[
                "ies",
                "unidade",
                "listar-processos",
                "--pagina",
                "1",
                "--todas",
            ],
        ];
        for argv in casos_conflitantes {
            let err = Cli::try_parse_from(*argv).unwrap_err();
            assert_eq!(
                err.kind(),
                clap::error::ErrorKind::ArgumentConflict,
                "esperado ArgumentConflict para {argv:?}: {err}"
            );
        }
        assert!(
            Cli::try_parse_from([
                "ies",
                "processo",
                "alterar",
                "0064.001060/2023-08",
                "--especificacao",
                "E",
                "--observacao",
                "O",
            ])
            .is_ok()
        );
    }
}
