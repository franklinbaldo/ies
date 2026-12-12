//! Exclusão singular com confirmação no catálogo publicado pela unidade.
use super::{ACAO, FORM, Grupo, linha_por_id, oculto, unico, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    FalhaNaTentativa, OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, decodificar_atributo,
    derivar_submissao_com_action, localizar_formulario, tentar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioContado, EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use serde::Serialize;

const EXCLUIR: AcaoDoSei = AcaoDoSei::GrupoContatoExcluir;
const ID: &str = "hdnInfraItemId";
const SELECIONADOS: &str = "hdnInfraItensSelecionados";
const CAMPOS: &[&str] = &[
    "hdnInfraTipoPagina",
    "hdnInfraNroItens",
    ID,
    "hdnInfraItens",
    "hdnInfraItensHash",
    SELECIONADOS,
    "hdnInfraSelecoes",
];
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: EXCLUIR,
    formulario: FORM,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: CAMPOS,
    campos_ocultos_reescritos: &[ID],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoContatoExcluidoNaUnidade,
    },
};

pub(super) fn id_lexical(valor: &str) -> Result<String, &'static str> {
    if valor.is_empty() || !valor.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Informe o ID decimal publicado no catálogo");
    }
    Ok(valor.to_owned())
}

pub(super) fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    grupos: &[Grupo],
    id: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    let linha = linha_por_id(form, id).context("LinhaDoGrupoDeContatosAusenteOuAmbigua")?;
    let oferta = unico(linha.elementos("a").filter(|link| {
        link.atributo("onclick")
            .is_some_and(|js| js.contains("acaoExcluir"))
    }))
    .context("ExclusaoIndividualDeGrupoDeContatosNaoOferecida")?;
    let ancora = format!("#ID-{id}");
    let inicio = format!("acaoExcluir('{id}',");
    ensure!(
        oferta.atributo("href") == Some(ancora.as_str())
            && oferta
                .atributo("onclick")
                .and_then(|js| js.strip_prefix(&inicio))
                .is_some_and(|args| args.starts_with('\'') && args.ends_with("');")),
        "IdentidadeDaOfertaDeExclusaoDivergente"
    );
    let ids = grupos
        .iter()
        .map(|g| g.id.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let total = grupos.len().to_string();
    for (nome, valor) in [
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraNroItens", total.as_str()),
        (ID, ""),
        ("hdnInfraItens", ids.as_str()),
        (SELECIONADOS, ""),
        ("hdnInfraSelecoes", "Infra"),
    ] {
        ensure!(
            oculto(form, nome) == Some(valor),
            "SelecaoDaListaDeContatosDivergente"
        );
    }
    ensure!(
        oculto(form, "hdnInfraItensHash")
            .is_some_and(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
            && !form
                .elementos("input")
                .any(|n| n.atributo("type") == Some("checkbox") && n.presente("checked")),
        "SelecaoDaListaDeContatosDivergente"
    );
    let destino = crate::tela_html::javascript::url_de_exclusao_inline(&dom, FORM)
        .context("ActionDaExclusaoIndividualAusente")?;
    let destino = decodificar_atributo(&destino);
    let contexto =
        web::Contexto::do_controle(instalacao, tela.url).context("ContextoDaListaAusente")?;
    let url = contexto
        .conferir_acao(instalacao, &destino, EXCLUIR)
        .context("ActionDaExclusaoDeContatosDivergente")?;
    let s = derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[(ID, id)],
        Some(&destino),
    )?;
    conferir_origem(&url, ACAO)?;
    ensure!(
        s.url() == url && s.nomes_dos_campos() == CAMPOS,
        "FormularioDeExclusaoDeContatosDivergente"
    );
    Ok(s)
}

fn conferir_origem(url: &str, origem: AcaoDoSei) -> anyhow::Result<()> {
    let (_, partes) = url
        .split_once('?')
        .context("ConsultaDeGrupoDeContatosAusente")?;
    let q = ConsultaDoControlador::ler(partes)?;
    ensure!(
        q.acao_de_origem() == Ok(origem.como_na_url())
            && q.valores("id_grupo_contato").next().is_none(),
        "OrigemDaConsultaDeGrupoDeContatosDivergente"
    );
    Ok(())
}

pub(super) fn conferir_aceite(
    instalacao: &Instalacao,
    retorno: &Redirecionamento302,
) -> anyhow::Result<()> {
    let loc = retorno
        .localizacao()
        .context("RetornoDaExclusaoDeContatosAusente")?;
    ensure!(!loc.contains('#'), "RetornoDaExclusaoDeContatosDivergente");
    let consulta = consulta_do_controlador(loc, retorno.url_do_envio())
        .context("RetornoDaExclusaoDeContatosDivergente")?;
    let contexto = web::Contexto::do_controle(instalacao, retorno.url_do_envio())
        .context("ContextoDaExclusaoDeContatosAusente")?;
    let destino = contexto
        .conferir_link(instalacao, &format!("controlador.php?{consulta}"))
        .context("RetornoDaExclusaoDeContatosDivergente")?;
    conferir_origem(&destino, EXCLUIR)
}

pub(super) fn conferir_exclusao(antes: &[Grupo], depois: &[Grupo], id: &str) -> anyhow::Result<()> {
    ensure!(
        antes.len() == depois.len() + 1
            && antes.iter().any(|g| g.id == id)
            && depois.iter().all(|novo| novo.id != id
                && antes
                    .iter()
                    .any(|antigo| antigo.id == novo.id && antigo.nome == novo.nome)),
        "ExclusaoDoGrupoDeContatosNaoConfirmada"
    );
    Ok(())
}

pub(super) struct Pagina {
    pub(super) instalacao: Instalacao,
    pub(super) url: String,
    pub(super) unidade: String,
    pub(super) html: HtmlServido,
    pub(super) codificacao: Option<CodificacaoDaTela>,
    pub(super) grupos: Vec<Grupo>,
}

pub(super) fn abrir(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    transporte: &mut impl EnvioDoControle,
) -> anyhow::Result<Pagina> {
    let cookie = sessao.cookie().valor()?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    if let Some(contexto) = web::Contexto::do_controle(&instalacao, sessao.url_do_controle())
        && let Some((_, pagina)) = colheita.tentar_lista(
            ACAO,
            unidade,
            |url| {
                decodificar_tela_get(&instalacao, url, transporte.get(url, cookie)?)
                    .map(|(html, mime)| (url.to_owned(), html, mime))
            },
            |tela, unidade| ler_pagina(&instalacao, &contexto, unidade, tela).ok(),
        )?
    {
        return Ok(pagina);
    }
    let controle = ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| transporte.get(url, cookie),
    )?;
    colheita.colher(&controle.html, Some(&controle.mime));
    let (unidade, contexto, url) =
        web::menu(&controle.instalacao, &controle.url, &controle.html, unidade)?;
    let (html, mime) = decodificar_tela_get(&instalacao, &url, transporte.get(&url, cookie)?)?;
    ler_pagina(&instalacao, &contexto, &unidade, (url, html, mime))
}

/// Relê a lista na URL assinada que já confirmou a unidade antes da escrita.
/// Se essa oferta não servir mais, redescobre o catálogo pelo caminho normal.
pub(super) fn reler_publicada<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    anterior: &Pagina,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Pagina> {
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let contexto = web::Contexto::do_controle(&anterior.instalacao, &anterior.url)
        .filter(|_| web::Contexto::do_controle(&instalacao, &anterior.url).is_some());
    if let Some(contexto) = contexto {
        let cookie = sessao.cookie().valor()?;
        match decodificar_tela_get(
            &instalacao,
            &anterior.url,
            envio.get(&anterior.url, cookie)?,
        ) {
            Ok((html, mime)) => {
                if let Ok(relida) = ler_pagina(
                    &instalacao,
                    &contexto,
                    &anterior.unidade,
                    (anterior.url.clone(), html, mime),
                ) && web::Contexto::do_controle(&relida.instalacao, &relida.url)
                    == Some(contexto)
                {
                    return Ok(relida);
                }
                colheita.esquecer_link_lido(ACAO, &anterior.unidade, &anterior.url);
            }
            Err(erro)
                if matches!(
                    erro.status_http().map(|recusa| recusa.status),
                    Some(404 | 410)
                ) =>
            {
                colheita.esquecer_link_lido(ACAO, &anterior.unidade, &anterior.url);
            }
            Err(erro)
                if erro.sessao_encerrada()
                    || erro
                        .status_http()
                        .is_some_and(|recusa| recusa.status == 302) =>
            {
                colheita.esquecer_link_lido(ACAO, &anterior.unidade, &anterior.url);
                return Err(erro.into());
            }
            Err(erro) => return Err(erro.into()),
        }
    }
    abrir(sessao, Some(&anterior.unidade), colheita, envio)
}

fn ler_pagina(
    instalacao: &Instalacao,
    contexto: &web::Contexto<'_>,
    unidade: &str,
    (url, html, mime): (String, HtmlServido, String),
) -> anyhow::Result<Pagina> {
    let grupos = super::ler(instalacao, &html, unidade, contexto)?.grupos;
    Ok(Pagina {
        instalacao: instalacao.clone(),
        url,
        unidade: unidade.to_owned(),
        html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime),
        grupos,
    })
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    id_grupo: &'a str,
    nome: String,
    confirmado: bool,
    requisicoes: usize,
}

fn excluir<'a, V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    id: &'a str,
    confirmar: bool,
    colheita: &Colheita<'_>,
    envio: &mut EnvioContado<V>,
) -> anyhow::Result<Resultado<'a>> {
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoContatoExcluir,
            sessao.origem(),
        )?;
    }
    let pagina = abrir(sessao, unidade, colheita, envio)?;
    let grupo = pagina
        .grupos
        .iter()
        .find(|g| g.id == id)
        .context("GrupoDeContatosAusenteNaUnidade")?;
    let tela = TelaServida {
        url: &pagina.url,
        html: &pagina.html,
        codificacao: pagina
            .codificacao
            .context("CharsetDaListaDeContatosNaoConfirmado")?,
    };
    let submissao = preparar(
        &pagina.instalacao,
        &tela,
        &pagina.unidade,
        &pagina.grupos,
        id,
    )?;
    if confirmar {
        let aviso =
            "Exclusão do grupo de contatos não confirmada. Consulte o catálogo antes de repetir";
        let resposta = match tentar_submissao_via(submissao, sessao.cookie(), |s, c| {
            envio.post(s, c)
        }) {
            Ok(resposta) => Ok(resposta),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => return Err(erro).context(aviso),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                    .into(),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Err(erro.into()),
        };
        let aceite = resposta.and_then(|resposta| {
            let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                anyhow::bail!("A exclusão não retornou o redirecionamento esperado");
            };
            conferir_aceite(&pagina.instalacao, &retorno)
        });
        let releitura = (|| {
            let depois = reler_publicada(sessao, &pagina, colheita, envio)?;
            ensure!(
                web::Contexto::do_controle(&pagina.instalacao, &pagina.url)
                    == web::Contexto::do_controle(&depois.instalacao, &depois.url),
                "O catálogo relido mudou de escopo"
            );
            conferir_exclusao(&pagina.grupos, &depois.grupos, id)
        })();
        if let Err(causa) = aceite {
            return Err(causa.context(format!(
                "{aviso}. Releitura: {}",
                crate::catalogo_releitura::verificacao(&releitura)
            )));
        }
        releitura.context(aviso)?;
    }
    Ok(Resultado {
        unidade: pagina.unidade,
        id_grupo: id,
        nome: grupo.nome.clone(),
        confirmado: confirmar,
        requisicoes: envio.pedidos.total(),
    })
}

pub(super) fn executar(cli: &crate::Cli, id: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = excluir(
        &sessao,
        cli.unidade.as_deref(),
        id,
        confirmar,
        &colheita,
        &mut EnvioContado::novo(EnvioHttps),
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if resultado.confirmado {
        println!(
            "Grupo de contatos {id} excluído da unidade {}.",
            resultado.unidade
        );
    } else {
        println!(
            "Prévia de exclusão do grupo {id} ({}) na unidade {}.",
            resultado.nome, resultado.unidade
        );
    }
    Ok(())
}
