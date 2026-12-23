//! Cancelamento de Reabertura Programada agendada via `reabertura_programada_listar` + `reabertura_programada_excluir`.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao_com_action,
    enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::legenda::Legenda;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::processo::NumeroProcesso;
use crate::tela_html::arvore;
use crate::transporte;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::unidade_reaberturas::{
    FORMULARIO, PAGINAR, Reabertura, abrir_lista_via, garantir_aba, ler_pagina, link_da_lista,
};
use anyhow::{Context, ensure};
use serde::Serialize;

const EXCLUIR_REABERTURA: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ReaberturaProgramadaExcluir,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroCancelarReabertura {
    OrigemNaoAutorizada,
    ExclusaoNaoOferecida,
    AcaoDeExclusaoInvalida,
    ReaberturaAmbigua,
    RecusaExplicitaDoSei,
    ReleituraFalhou(#[source] anyhow::Error),
    CancelamentoNaoConfirmado,
}

enum DesfechoCancelamento {
    Ausente {
        confirmado: bool,
    },
    Previa {
        id_reabertura: String,
        data_programada: String,
    },
    Cancelada {
        id_reabertura: String,
        data_programada: String,
    },
}

impl Serialize for DesfechoCancelamento {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        match self {
            Self::Ausente { confirmado } => {
                let mut map = serializer.serialize_map(Some(4))?;
                map.serialize_entry("encontrada", &false)?;
                map.serialize_entry("ja_estava", &true)?;
                map.serialize_entry("confirmado", confirmado)?;
                map.serialize_entry("alterado", &false)?;
                map.end()
            }
            Self::Previa {
                id_reabertura,
                data_programada,
            } => {
                let mut map = serializer.serialize_map(Some(6))?;
                map.serialize_entry("id_reabertura", id_reabertura)?;
                map.serialize_entry("data_programada", data_programada)?;
                map.serialize_entry("encontrada", &true)?;
                map.serialize_entry("ja_estava", &false)?;
                map.serialize_entry("confirmado", &false)?;
                map.serialize_entry("alterado", &false)?;
                map.end()
            }
            Self::Cancelada {
                id_reabertura,
                data_programada,
            } => {
                let mut map = serializer.serialize_map(Some(6))?;
                map.serialize_entry("id_reabertura", id_reabertura)?;
                map.serialize_entry("data_programada", data_programada)?;
                map.serialize_entry("encontrada", &true)?;
                map.serialize_entry("ja_estava", &false)?;
                map.serialize_entry("confirmado", &true)?;
                map.serialize_entry("alterado", &true)?;
                map.end()
            }
        }
    }
}

#[derive(Serialize)]
struct ReciboCancelamento {
    numero: String,
    unidade: String,
    #[serde(flatten)]
    desfecho: DesfechoCancelamento,
    origem: &'static str,
    requisicoes: usize,
}

fn action_de_exclusao(html: &str) -> Result<String, ErroCancelarReabertura> {
    let prefixo = "controlador.php?acao=reabertura_programada_excluir";
    let mut encontradas: Vec<&str> = Vec::new();
    for (inicio, _) in html.match_indices(prefixo) {
        let (_, resto) = html.split_at(inicio);
        let fim = resto
            .find(['\'', '"', ' ', '<', '>', '\n'])
            .ok_or(ErroCancelarReabertura::AcaoDeExclusaoInvalida)?;
        let (url, _) = resto.split_at(fim);
        if !encontradas.contains(&url) {
            encontradas.push(url);
        }
    }
    let url = match encontradas.as_slice() {
        [] => return Err(ErroCancelarReabertura::ExclusaoNaoOferecida),
        [unico] => *unico,
        [_, ..] => return Err(ErroCancelarReabertura::AcaoDeExclusaoInvalida),
    };
    let consulta = url
        .strip_prefix(prefixo)
        .ok_or(ErroCancelarReabertura::AcaoDeExclusaoInvalida)?;
    if !(consulta.is_empty() || consulta.starts_with('&')) {
        return Err(ErroCancelarReabertura::AcaoDeExclusaoInvalida);
    }
    let hash = url
        .rsplit_once("&infra_hash=")
        .ok_or(ErroCancelarReabertura::AcaoDeExclusaoInvalida)?
        .1;
    if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(url.to_owned())
    } else {
        Err(ErroCancelarReabertura::AcaoDeExclusaoInvalida)
    }
}

fn link_excluir_publicado_na_linha(
    html: &crate::tela_html::HtmlServido,
    id: &str,
    nup: &str,
) -> bool {
    let prefixo = format!("acaoExcluir('{id}','{nup}'");
    let dom = arvore(html);
    dom.elementos("a").any(|ancora| {
        ancora
            .atributo("onclick")
            .is_some_and(|onclick| onclick.trim_start().starts_with(&prefixo))
    })
}

#[allow(clippy::too_many_arguments)]
fn localizar_agendada(
    instalacao: &Instalacao,
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    mut tela: TelaPaginavel,
    mut legenda: Legenda,
    mut itens: Vec<Reabertura>,
    nup: &str,
    requisicoes: &mut ContagemDeRequisicoes,
) -> anyhow::Result<Option<(TelaPaginavel, Reabertura)>> {
    let mut indice_pagina: usize = 0;
    loop {
        let mut correspondentes = itens.into_iter().filter(|r| r.processo == nup);
        if let Some(alvo) = correspondentes.next() {
            ensure!(
                correspondentes.next().is_none(),
                ErroCancelarReabertura::ReaberturaAmbigua
            );
            return Ok(Some((tela, alvo)));
        }
        let Some(faixa) = &legenda.faixa else {
            return Ok(None);
        };
        if faixa.fim >= legenda.total {
            return Ok(None);
        }
        indice_pagina += 1;
        let proxima = indice_pagina.to_string();
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
            .context("Codificação da tela de reaberturas não reconhecida")?;
        let servida = TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        };
        let envio = crate::formulario_web::derivar_submissao(
            &PAGINAR,
            instalacao,
            &servida,
            Some(unidade),
            &[(PAGINA_ATUAL, &proxima)],
        )?;
        let url = envio.url().to_owned();
        let mut mime = String::new();
        let resposta = enviar_submissao_via(envio, sessao.cookie(), |sub, c| {
            requisicoes.registrar();
            let r = enviar_post(sub, c)?;
            mime.clone_from(&r.resposta.mime);
            Ok(r)
        })?;
        let RespostaDoEnvio::Html(html) = resposta else {
            anyhow::bail!("Paginação de reaberturas redirecionada");
        };
        ensure!(
            crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), unidade)?,
            "Unidade inesperada na paginação de reaberturas"
        );
        let (nova_legenda, novos_itens) = ler_pagina(&html)?;
        tela = TelaPaginavel { url, mime, html };
        legenda = nova_legenda;
        itens = novos_itens;
    }
}

fn imprimir_recibo(json: bool, recibo: &ReciboCancelamento) -> anyhow::Result<()> {
    if json {
        println!("{}", serde_json::to_string(recibo)?);
    } else {
        match &recibo.desfecho {
            DesfechoCancelamento::Ausente { .. } => {
                println!(
                    "Nenhuma reabertura programada agendada para {} em {}. Nenhuma alteração. {} requisição(ões).",
                    recibo.numero, recibo.unidade, recibo.requisicoes
                );
            }
            DesfechoCancelamento::Previa {
                id_reabertura,
                data_programada,
            } => {
                println!(
                    "Prévia: cancelar reabertura programada {} ({}, ID {}) em {}. Use --confirmar. {} requisição(ões).",
                    recibo.numero,
                    data_programada,
                    id_reabertura,
                    recibo.unidade,
                    recibo.requisicoes
                );
            }
            DesfechoCancelamento::Cancelada {
                id_reabertura,
                data_programada,
            } => {
                println!(
                    "Reabertura programada {} ({}, ID {}) cancelada em {}. {} requisição(ões).",
                    recibo.numero,
                    data_programada,
                    id_reabertura,
                    recibo.unidade,
                    recibo.requisicoes
                );
            }
        }
    }
    Ok(())
}

pub(crate) fn tentar_cancelar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    let crate::Domain::Processo(crate::cli_processo::Processo {
        acao: Some(crate::cli_processo::ProcessoAcao::CancelarReabertura { numero, confirmar }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(executar(cli, numero, *confirmar))
}

fn executar(cli: &crate::Cli, nup: &NumeroProcesso, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut requisicoes = ContagemDeRequisicoes::default();

    let (instalacao, unidade, tela, legenda, itens) = abrir_lista_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        &colheita,
        |url, c| {
            requisicoes.registrar();
            transporte::get_https(url, c)
        },
    )?;
    let (tela, legenda, itens, _) = garantir_aba(
        &instalacao,
        sessao.cookie(),
        &unidade,
        tela,
        legenda,
        itens,
        false,
        |sub, c| {
            requisicoes.registrar();
            enviar_post(sub, c)
        },
    )?;

    let achado = localizar_agendada(
        &instalacao,
        &sessao,
        &unidade,
        tela,
        legenda,
        itens,
        nup.as_str(),
        &mut requisicoes,
    )?;

    let Some((tela_alvo, alvo)) = achado else {
        let recibo = ReciboCancelamento {
            numero: nup.as_str().to_owned(),
            unidade,
            desfecho: DesfechoCancelamento::Ausente {
                confirmado: confirmar,
            },
            origem: "web",
            requisicoes: requisicoes.total(),
        };
        return imprimir_recibo(cli.json, &recibo);
    };

    ensure!(
        link_excluir_publicado_na_linha(&tela_alvo.html, &alvo.id, nup.as_str()),
        ErroCancelarReabertura::ExclusaoNaoOferecida
    );
    let url_excluir = action_de_exclusao(tela_alvo.html.as_str())?;

    if !confirmar {
        let recibo = ReciboCancelamento {
            numero: nup.as_str().to_owned(),
            unidade,
            desfecho: DesfechoCancelamento::Previa {
                id_reabertura: alvo.id,
                data_programada: alvo.data_programada,
            },
            origem: "web",
            requisicoes: requisicoes.total(),
        };
        return imprimir_recibo(cli.json, &recibo);
    }

    crate::origem_de_treinamento::exigir(
        crate::origem_de_treinamento::Escrita::ProcessoCancelarReabertura,
        sessao.origem(),
    )?;

    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela_alvo.mime)
        .context("Codificação da tela de reaberturas não reconhecida")?;
    let servida = TelaServida {
        url: &tela_alvo.url,
        html: &tela_alvo.html,
        codificacao,
    };
    let submissao = derivar_submissao_com_action(
        &EXCLUIR_REABERTURA,
        &instalacao,
        &servida,
        Some(&unidade),
        &[("hdnInfraItemId", alvo.id.as_str())],
        Some(&url_excluir),
    )?;

    let mut enviou = false;
    let resultado_post = enviar_submissao_via(submissao, sessao.cookie(), |sub, c| {
        enviou = true;
        requisicoes.registrar();
        enviar_post(sub, c)
    });
    match resultado_post {
        Ok(RespostaDoEnvio::Redirecionamento(redir))
            if redir.localizacao().is_some_and(|local| {
                local.contains("acao=reabertura_programada_listar")
                    && local.contains("acao_origem=reabertura_programada_excluir")
            }) => {}
        Ok(RespostaDoEnvio::Html(_) | RespostaDoEnvio::Redirecionamento(_)) => {
            return Err(ErroCancelarReabertura::RecusaExplicitaDoSei.into());
        }
        Err(erro) => {
            if !enviou {
                return Err(erro.into());
            }
            // Falha após POST enviado: verificar por releitura independente abaixo sem retry.
        }
    }

    let ainda_presente = releitura_fresca(&sessao, &unidade, &alvo.id, &mut requisicoes)
        .map_err(ErroCancelarReabertura::ReleituraFalhou)?;
    ensure!(
        !ainda_presente,
        ErroCancelarReabertura::CancelamentoNaoConfirmado
    );

    let recibo = ReciboCancelamento {
        numero: nup.as_str().to_owned(),
        unidade,
        desfecho: DesfechoCancelamento::Cancelada {
            id_reabertura: alvo.id,
            data_programada: alvo.data_programada,
        },
        origem: "web",
        requisicoes: requisicoes.total(),
    };
    imprimir_recibo(cli.json, &recibo)
}

fn releitura_fresca(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    id_excluido: &str,
    requisicoes: &mut ContagemDeRequisicoes,
) -> anyhow::Result<bool> {
    let instalacao = Instalacao::interpretar(sessao.origem())
        .ok_or(ErroCancelarReabertura::OrigemNaoAutorizada)?;
    let controle = crate::transporte::envio_post::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, c| {
            requisicoes.registrar();
            transporte::get_https(url, c)
        },
    )?;
    let unidade_atual = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_atual == unidade,
        "Unidade inesperada na releitura de reaberturas"
    );
    let url = link_da_lista(&controle.html, sessao.origem())?;
    requisicoes.registrar();
    let resposta = transporte::get_https(&url, sessao.cookie().valor()?)?;
    let (html, mime) = decodificar_tela_get(&instalacao, &url, resposta)?;
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), unidade)?,
        "Unidade inesperada na lista de reaberturas relida"
    );
    let (legenda, itens) = ler_pagina(&html)?;
    let (tela, legenda, itens, _) = garantir_aba(
        &instalacao,
        sessao.cookie(),
        unidade,
        TelaPaginavel { url, mime, html },
        legenda,
        itens,
        false,
        |sub, c| {
            requisicoes.registrar();
            enviar_post(sub, c)
        },
    )?;
    let resultado = coletar_alcance(
        &PAGINAR,
        &instalacao,
        sessao.cookie(),
        unidade,
        AlcanceDaLista::Todas,
        tela,
        legenda,
        itens,
        ler_pagina,
        |sub, c| {
            requisicoes.registrar();
            enviar_post(sub, c)
        },
        Some(|r: &Reabertura| r.id.as_str()),
    )?;
    Ok(resultado.itens.iter().any(|r| r.id == id_excluido))
}
