//! CLI Web de blocos: GET da lista publicada e, para bloco N, GET detalhe.
//! Paginação interna com um POST de formulário observado, sem JS, retry ou restauração.
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ErroBloco, TipoBloco};
use crate::bloco_detalhe::{self};
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::erro_web::ErroCaixa;
use crate::formulario_web::ErroSubmissaoFormulario;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Bloco, BlocoAcao, Cli};
use serde_json::{Value, json};
mod abertura;
pub(crate) use abertura::conferir_escopo_da_lista;
mod acao_inline;
mod anotar;
mod assinar;
mod busca_paginada;
mod cancelar_disponibilizacao;
mod concluir;
pub(crate) mod criar;
mod destinos;
mod devolver;
mod disponibilizar;
mod documentos;
mod excluir;
mod filtros;
mod paginacao;
mod reabrir;
mod resolucao;
mod retirar;
pub(crate) use resolucao::{ler_bloco_por_numero_via_tipos, ler_detalhe_da_lista_via};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum FalhaLeitura {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] ErroCaixa),
    Bloco(#[from] ErroBloco),
    Detalhe(#[source] crate::bloco_detalhe::ErroBlocoDetalhe),
    Submissao(#[from] ErroSubmissaoFormulario),
    UnidadeInesperada,
    HtmlDeBlocosInvalido,
    IdentidadeDoBlocoAmbigua,
    FiltroDeBlocoNaoOferecido,
    GrupoDeBlocoNaoEncontrado,
    GrupoDeBlocoAmbiguo,
    #[error("{0}")]
    Destino(String),
    #[error("nao_confirmado")]
    NaoConfirmado,
}
/// Lista ou detalhe de bloco, já tipados.
pub(crate) enum Leitura {
    Lista(crate::bloco::ListaDeBlocos),
    Detalhe(bloco_detalhe::BlocoDetalhado),
}

/// O que a leitura de blocos observou.
pub(crate) struct Lido {
    pub(crate) unidade: String,
    pub(crate) requisicoes: usize,
    pub(crate) leitura: Leitura,
    pub(crate) url_lista: Option<String>,
    pub(crate) controle: Option<crate::transporte::envio_post::TelaDoControle>,
    #[allow(dead_code)]
    escopo_criacao: bool,
}

/// Saída JSON da leitura com transporte injetável.
fn ler_via<V: EnvioDoControle>(
    abertura: abertura::Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    numero: Option<&str>,
    pagina: Option<u32>,
) -> Result<Value, FalhaLeitura> {
    let Lido {
        unidade,
        requisicoes,
        leitura,
        ..
    } = ler_tipado(abertura, unidade_esperada, tipo, numero, pagina)?;
    Ok(match leitura {
        Leitura::Detalhe(detalhe) => {
            json!({"unidade":unidade,"origem":"web","requisicoes":requisicoes,"bloco":detalhe})
        }
        Leitura::Lista(lista) => {
            json!({"unidade":unidade,"origem":"web","requisicoes":requisicoes,"lista":lista})
        }
    })
}

pub(crate) fn ler_detalhe_tipado_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    numero: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<Lido, FalhaLeitura> {
    ler_tipado(
        abertura::Abertura::nova(sessao, colheita, envio),
        unidade_esperada,
        tipo,
        Some(numero),
        None,
    )
}

fn ler_tipado<V: EnvioDoControle>(
    mut abertura: abertura::Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    numero: Option<&str>,
    pagina: Option<u32>,
) -> Result<Lido, FalhaLeitura> {
    let (unidade, lista) = abertura.lista(tipo, unidade_esperada)?;
    let escopo_criacao = bloco::escopo_criacao(&lista.tela.html);
    let url_lista = abertura::conferir_escopo(&lista.tela, &lista.tela.html, tipo, &unidade)
        .map(|()| lista.tela.url.clone());
    let tela = &lista.tela;
    let nova_pagina = if let Some(pagina) = pagina {
        let sessao = abertura.sessao;
        let requisicoes = &mut abertura.requisicoes;
        paginacao::ler_pagina_solicitada(
            &lista,
            tipo,
            pagina,
            &unidade,
            sessao,
            abertura.envio,
            requisicoes,
        )?
    } else {
        None
    };
    let lista = nova_pagina.unwrap_or(lista.lista);
    if let Some(numero) = numero {
        let href = lista.href_do_bloco(numero)?;
        let url = bloco::resolver_link(
            &tela.instalacao,
            &tela.url,
            href,
            AcaoDoSei::RelBlocoProtocoloListar,
            Some(numero),
        )?;
        let (html, _) = abertura.get(&tela.instalacao, &url)?;
        let estado = lista
            .lista
            .itens
            .iter()
            .find(|b| b.numero == numero)
            .ok_or(FalhaLeitura::Bloco(ErroBloco::BlocoNaoEncontradoNaPagina))?
            .estado;
        let detalhe = bloco_detalhe::ler_detalhe(&html, numero, tipo, estado)
            .map_err(crate::bloco_cli::FalhaLeitura::Detalhe)?;
        return Ok(Lido {
            unidade,
            requisicoes: abertura.requisicoes,
            leitura: Leitura::Detalhe(detalhe),
            url_lista,
            controle: None,
            escopo_criacao: false,
        });
    }
    Ok(Lido {
        unidade,
        requisicoes: abertura.requisicoes,
        leitura: Leitura::Lista(lista.lista),
        url_lista,
        controle: None,
        escopo_criacao,
    })
}
fn ler_todas_via<V: EnvioDoControle>(
    mut abertura: abertura::Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
) -> Result<Value, FalhaLeitura> {
    let (unidade, aberta) = abertura.lista(tipo, unidade_esperada)?;
    let sessao = abertura.sessao;
    let requisicoes = &mut abertura.requisicoes;
    let lista =
        paginacao::ler_todas_paginas(aberta, tipo, &unidade, sessao, abertura.envio, requisicoes)?;
    let total_req = *requisicoes;
    Ok(json!({"unidade":unidade,"origem":"web","requisicoes":total_req,"lista":lista}))
}

#[expect(
    clippy::indexing_slicing,
    reason = "serde_json::Value: leitura ausente dá Null e a escrita é em objeto json! local; projeção de saída a substituir em #733"
)]
fn executar_leitura(
    cli: &Cli,
    tipo: TipoBloco,
    filtro_tipo: Option<TipoBloco>,
    numero: Option<&str>,
    filtros: &filtros::FiltrosLista<'_>,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut envio = EnvioHttps;
    let abertura = abertura::Abertura::nova(&sessao, &colheita, &mut envio);
    let valor = if let Some(numero) = numero {
        let lido = if let Some(especifico) = filtro_tipo {
            resolucao::ler_bloco_por_numero_tipos_alcance(
                abertura,
                cli.unidade.as_deref(),
                numero,
                &[especifico],
                pagina,
                todas,
            )?
        } else {
            resolucao::ler_bloco_por_numero_alcance(
                abertura,
                cli.unidade.as_deref(),
                numero,
                pagina,
                todas,
            )?
        };
        let Leitura::Detalhe(mut detalhe) = lido.leitura else {
            return Err(FalhaLeitura::HtmlDeBlocosInvalido.into());
        };
        if let Some(instalacao) = crate::instalacao::Instalacao::interpretar(sessao.origem()) {
            let links = crate::indice_local::LinksPublicos::novos(&indice, &instalacao);
            for item in &mut detalhe.itens {
                if let Some(processo) = &item.id_procedimento
                    && (item.documento.is_none() || item.id_documento.is_some())
                {
                    item.url = links.url(processo, item.id_documento.as_deref());
                }
            }
        }
        json!({"unidade":lido.unidade,"origem":"web","requisicoes":lido.requisicoes,"bloco":detalhe})
    } else if !filtros.vazio() {
        filtros::listar_com_filtros(
            abertura,
            cli.unidade.as_deref(),
            tipo,
            filtros,
            pagina,
            todas,
        )?
    } else if todas {
        ler_todas_via(abertura, cli.unidade.as_deref(), tipo)?
    } else {
        ler_via(abertura, cli.unidade.as_deref(), tipo, numero, pagina)?
    };
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else if let Some(bloco) = valor.get("bloco") {
        println!(
            "IES: bloco {} ({}) — {} item(ns) observados; {} GET(s).",
            bloco["numero"],
            bloco["tipo"].as_str().unwrap_or("não identificado"),
            bloco["itens"].as_array().map_or(0, Vec::len),
            valor["requisicoes"]
        );
    } else {
        println!(
            "IES: blocos {}: {} na página observada de {} declarados; {} requisição(ões).",
            tipo.rotulo(),
            valor["lista"]["itens"].as_array().map_or(0, Vec::len),
            valor["lista"]["total_declarado"],
            valor["requisicoes"]
        );
        if let Some(itens) = valor["lista"]["itens"].as_array() {
            for item in itens {
                println!(
                    "{} | {} | {}",
                    item["numero"], item["estado"], item["descricao"]
                );
            }
        }
    }
    Ok(())
}
pub(crate) fn executar(cli: &Cli, bloco: &Bloco) -> anyhow::Result<()> {
    match (&bloco.numero, &bloco.acao) {
        (
            None,
            Some(BlocoAcao::Criar {
                tipo,
                descricao,
                grupo,
                para,
                confirmar,
            }),
        ) => criar::executar(
            cli,
            *tipo,
            descricao,
            criar::OpcoesCriacao {
                grupo: grupo.as_deref(),
                para: para.as_slice(),
            },
            *confirmar,
        ),
        (
            None,
            Some(BlocoAcao::Alterar {
                bloco,
                tipo,
                para,
                retirar_para,
                descricao,
                grupo,
                confirmar,
            }),
        ) => destinos::executar(
            cli,
            &bloco.to_string(),
            destinos::PedidoAlteracao {
                tipo: *tipo,
                para: para.as_slice(),
                retirar_para: retirar_para.as_slice(),
                descricao: descricao.as_deref(),
                grupo: grupo.as_deref(),
            },
            *confirmar,
        ),
        (
            None,
            Some(BlocoAcao::Disponibilizar {
                bloco,
                tipo,
                confirmar,
            }),
        ) => disponibilizar::executar(cli, *tipo, *bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::CancelarDisponibilizacao {
                bloco,
                tipo,
                confirmar,
            }),
        ) => cancelar_disponibilizacao::executar(cli, *tipo, bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::Devolver {
                bloco,
                tipo,
                confirmar,
            }),
        ) => devolver::executar(cli, *tipo, bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::Concluir {
                bloco,
                tipo,
                confirmar,
            }),
        ) => concluir::executar(cli, *tipo, bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::Reabrir {
                bloco,
                tipo,
                confirmar,
            }),
        ) => reabrir::executar(cli, *tipo, bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::Excluir {
                bloco,
                tipo,
                confirmar,
            }),
        ) => excluir::executar(cli, *tipo, bloco, *confirmar),
        (
            None,
            Some(BlocoAcao::Anotar {
                bloco,
                tipo,
                documento,
                processo,
                texto,
                confirmar,
            }),
        ) => anotar::executar(
            cli,
            *tipo,
            bloco,
            documento.as_ref().map(|d| d.as_str()),
            processo.as_ref().map(|p| p.as_str()),
            texto,
            *confirmar,
        ),
        (
            None,
            Some(BlocoAcao::Retirar {
                bloco,
                tipo,
                documento,
                processo,
                confirmar,
            }),
        ) => retirar::executar(
            cli,
            *tipo,
            bloco,
            documento.as_ref().map(|d| d.as_str()),
            processo.as_ref().map(|p| p.as_str()),
            *confirmar,
        ),
        (
            None,
            Some(BlocoAcao::Assinar {
                bloco,
                documentos,
                cargo,
                confirmar,
            }),
        ) => assinar::executar(cli, bloco, documentos, cargo.as_deref(), *confirmar),
        (
            None,
            Some(BlocoAcao::Listar {
                tipo,
                estados,
                grupo,
                palavras,
                prioridade,
                revisao,
                comentario,
                pagina,
                todas,
            }),
        ) => executar_leitura(
            cli,
            *tipo,
            None,
            None,
            &filtros::FiltrosLista {
                estados,
                grupo: grupo.as_deref(),
                palavras: palavras.as_deref(),
                prioridade: *prioridade,
                revisao: *revisao,
                comentario: *comentario,
            },
            *pagina,
            *todas,
        ),
        (
            None,
            Some(BlocoAcao::Incluir {
                bloco,
                documento,
                processo,
                confirmar,
            }),
        ) => crate::bloco_incluir_cli::executar(
            cli,
            &bloco.to_string(),
            documento.as_ref(),
            processo.as_deref(),
            *confirmar,
        ),
        (Some(numero), None) => executar_leitura(
            cli,
            bloco.tipo.unwrap_or(TipoBloco::Assinatura),
            bloco.tipo,
            Some(&numero.to_string()),
            &filtros::FiltrosLista {
                estados: &[],
                grupo: None,
                palavras: None,
                prioridade: false,
                revisao: false,
                comentario: false,
            },
            bloco.pagina,
            bloco.todas,
        ),
        (None, None) => {
            crate::esquema_cli::show_noun_help("bloco");
            Ok(())
        }
        (Some(_), Some(_)) => Err(UsoDoBloco::NumeroComSubcomando.into()),
    }
}

/// Combinação de argumentos que o clap não recusa sozinho.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum UsoDoBloco {
    NumeroComSubcomando,
}
#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn cli_aceita_listar_tipo_e_pagina_e_numero() {
        assert!(
            Cli::try_parse_from([
                "ies", "bloco", "listar", "--tipo", "interno", "--pagina", "1"
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "ies",
                "bloco",
                "listar",
                "--estado",
                "gerado",
                "--estado",
                "concluido",
                "--grupo",
                "Contratos",
                "--palavras",
                "urgente",
                "--todas",
            ])
            .is_ok()
        );
        assert!(Cli::try_parse_from(["ies", "bloco", "2195"]).is_ok());
        assert!(Cli::try_parse_from(["ies", "bloco", "2195", "--tipo", "interno"]).is_ok());
        assert!(Cli::try_parse_from(["ies", "bloco", "2195", "--tipo", "reuniao"]).is_ok());
        assert!(Cli::try_parse_from(["ies", "bloco", "--tipo", "interno"]).is_err());
        assert!(Cli::try_parse_from(["ies", "bloco", "listar", "--tipo", "desconhecido"]).is_err());
        assert!(Cli::try_parse_from(["ies", "bloco", "listar", "--pagina", "0"]).is_err());
    }

    #[test]
    fn cli_alterar_distingue_origem_e_destino() {
        let cli = Cli::try_parse_from([
            "ies",
            "--unidade",
            "ORIGEM",
            "bloco",
            "alterar",
            "2195",
            "--para",
            "DESTINO",
        ])
        .expect("parsing da prévia");
        assert_eq!(cli.unidade.as_deref(), Some("ORIGEM"));
        let crate::Domain::Bloco(Bloco {
            numero: None,
            acao:
                Some(BlocoAcao::Alterar {
                    bloco,
                    tipo,
                    para,
                    retirar_para,
                    descricao,
                    grupo,
                    confirmar,
                }),
            ..
        }) = cli.command
        else {
            panic!("subcomando alterar esperado");
        };
        assert_eq!(bloco, 2195);
        assert_eq!(tipo, crate::bloco::TipoBloco::Assinatura);
        assert_eq!(para, ["DESTINO"]);
        assert!(retirar_para.is_empty());
        assert!(descricao.is_none());
        assert!(grupo.is_none());
        assert!(!confirmar);
    }

    #[test]
    fn cli_alterar_exige_destino_mesmo_com_origem() {
        let erro = Cli::try_parse_from(["ies", "--unidade", "ORIGEM", "bloco", "alterar", "2195"])
            .unwrap_err();
        assert_eq!(erro.kind(), clap::error::ErrorKind::MissingRequiredArgument);
        assert!(erro.to_string().contains("--para"));
    }

    #[test]
    fn cli_alterar_aceita_confirmar() {
        let cli = Cli::try_parse_from([
            "ies",
            "--unidade",
            "ORIGEM",
            "bloco",
            "alterar",
            "2195",
            "--para",
            "DESTINO",
            "--confirmar",
        ])
        .expect("parsing da confirmação");
        assert!(matches!(
            cli.command,
            crate::Domain::Bloco(Bloco {
                numero: None,
                acao: Some(BlocoAcao::Alterar {
                    confirmar: true,
                    ..
                }),
                ..
            })
        ));
    }
}

#[cfg(test)]
#[path = "bloco_cli/tests_fluxo.rs"]
mod tests_fluxo;
#[cfg(test)]
mod tests_reuniao;
