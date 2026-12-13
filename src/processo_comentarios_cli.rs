//! Lista comentários publicados na barra de um processo, sem POST mutador.
use crate::configuracao;
use crate::indice_local::IndiceLocal;
use crate::processo_comentarios::VisaoDosComentarios;
use crate::processo_comentarios_web;
use crate::processo_obter::SessaoDoProcesso;
use crate::relogin_cli;
use crate::transporte;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use serde_json::json;

pub(crate) fn tentar_ler(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::Comentarios {
                numero,
                todos,
                pagina,
                todas,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let nup = numero.clone();
    let opcoes = processo_comentarios_web::OpcoesDeComentarios {
        todos: *todos,
        alcance: crate::paginacao_infra::AlcanceDaLista::de_opcoes(*pagina, *todas),
    };
    Some((|| {
        let arquivos = configuracao::arquivos_de_acesso()?;
        let indice = IndiceLocal::da_configuracao(&arquivos);
        let buscar = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
            let referencias = transporte::sessao::ReferenciasDaSessao::ler(
                &arquivos.url_controle,
                &arquivos.origem,
                &arquivos.cookie,
            )
            .map_err(|erro| {
                crate::processo_comentarios_web::ErroProcessoComentarios::Transporte(erro)
            })?;
            let controle_do_relogin =
                relogin_cli::tela_do_proprio_relogin(&referencias, controle_login);
            let sessao = SessaoDoProcesso {
                url_do_controle: referencias.url_do_controle(),
                origem: referencias.origem(),
                cookie: referencias.cookie(),
            };
            processo_comentarios_web::ler_com_opcoes(
                &sessao,
                &nup,
                cli.unidade.as_deref(),
                &indice,
                opcoes,
                &mut EnvioHttps,
                controle_do_relogin,
            )
        };
        let (mut resultado, nota) = relogin_cli::ler_reusando_controle(
            &arquivos,
            &indice,
            cli.unidade.as_deref(),
            crate::processo_comentarios_web::ErroProcessoComentarios::sessao_encerrada,
            || buscar(None),
            |relogado| match relogado {
                crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                    Some(buscar(Some(&controle)))
                }
                crate::sessao_login::Relogado::GeracaoJaTrocada => None,
            },
        )
        .map_err(relogin_cli::subir)?;
        resultado.requisicoes = relogin_cli::somar(resultado.requisicoes, nota.as_ref());
        relogin_cli::avisar(cli.json, nota.as_ref());
        {
            if cli.json {
                let itens: Vec<_> = resultado
                    .itens
                    .iter()
                    .map(|c| {
                        json!({
                            "id": c.id, "data_hora": c.data_hora, "unidade": c.unidade,
                            "usuario": c.usuario, "texto": c.texto,
                            "protocolo": c.protocolo, "tipo": c.tipo,
                        })
                    })
                    .collect();
                let mut valor = json!({
                    "nup": resultado.numero,
                    "id_procedimento": resultado.id_procedimento,
                    "visao": match resultado.visao {
                        VisaoDosComentarios::Processo => "P",
                        VisaoDosComentarios::Todos => "T",
                        VisaoDosComentarios::Protocolo => "A",
                    },
                    "total": resultado.total_declarado,
                    "comentarios": itens,
                    "lista_completa": resultado.lista_completa,
                    "origem": "web",
                    "requisicoes": resultado.requisicoes,
                });
                if let Some(faixa) = resultado.faixa_observada {
                    valor["faixa_observada"] = json!({
                        "inicio": faixa.inicio,
                        "fim": faixa.fim,
                    });
                }
                if let Some(pagina) = resultado.pagina_atual {
                    valor["pagina"] = json!(pagina);
                }
                relogin_cli::anotar(&mut valor, nota.as_ref());
                crate::indice_local::anexar_avisos(&mut valor, &indice);
                println!("{valor}");
            } else {
                println!(
                    "Comentários do processo {} ({} registros):",
                    resultado.numero, resultado.total_declarado
                );
                for item in &resultado.itens {
                    let alvo = match (&item.protocolo, &item.tipo) {
                        (Some(p), Some(t)) => format!(" [{p} — {t}]"),
                        (Some(p), None) => format!(" [{p}]"),
                        _ => String::new(),
                    };
                    println!(
                        "{} | {} | {} | {}{} | {}",
                        item.id, item.data_hora, item.unidade, item.usuario, alvo, item.texto
                    );
                }
            }
        }
        Ok(())
    })())
}
