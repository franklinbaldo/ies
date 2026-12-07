//! Exclusão singular com confirmação no catálogo publicado pela unidade.
use super::{ACAO, FORM, Grupo, TITULO, unico, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, decodificar_atributo,
    derivar_submissao_com_action, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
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

pub(super) fn oculto<'d>(form: Elemento<'d>, nome: &str) -> Option<&'d str> {
    unico(form.com_id(nome))
        .filter(|n| {
            n.nome() == "input"
                && n.atributo("type") == Some("hidden")
                && n.atributo("name") == Some(nome)
                && !n.presente("disabled")
        })?
        .atributo("value")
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
    let linha = unico(form.elementos("tr").filter(|linha| {
        linha
            .elementos("input")
            .any(|e| e.atributo("type") == Some("checkbox") && e.atributo("value") == Some(id))
    }))
    .context("LinhaDoGrupoDeContatosAusenteOuAmbigua")?;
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

fn catalogo_vazio(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    unidade: &str,
    contexto: &web::Contexto<'_>,
) -> bool {
    let dom = arvore(html);
    let Some(form) = unico(dom.com_id(FORM)).filter(|f| f.nome() == "form") else {
        return false;
    };
    let Some(area) = unico(form.com_id("divInfraAreaTabela")).filter(|n| n.nome() == "div") else {
        return false;
    };
    let Some(barra) = unico(form.com_id("divInfraBarraComandosSuperior")) else {
        return false;
    };
    let botao = |id, valor, acao| {
        unico(barra.com_id(id)).is_some_and(|n| {
            n.nome() == "button"
                && n.atributo("type") == Some("button")
                && n.atributo("value") == Some(valor)
        }) && crate::unidade_lupa::destino_do_botao(html, url, &instalacao.url_base(), id, acao)
            .ok()
            .is_some_and(|alvo| {
                web::Contexto::do_controle(instalacao, &alvo).as_ref() == Some(contexto)
            })
    };
    form.atributo("method") == Some("post")
        && form
            .atributo("action")
            .is_some_and(|href| contexto.conferir_link(instalacao, href).is_some())
        && unico(dom.com_id("divInfraBarraLocalizacao")).is_some_and(|n| n.texto().trim() == TITULO)
        && crate::controle_contexto::unidade_html(&dom)
            .ok()
            .flatten()
            .as_deref()
            == Some(unidade)
        && area.filhos().next().is_none()
        && area.texto().trim().is_empty()
        && form.elementos("table").next().is_none()
        && form.elementos("input").count() == 2
        && form.com_id("btnExcluir").next().is_none()
        && oculto(form, "hdnInfraTipoPagina") == Some("1")
        && oculto(form, "hdnInfraSelecoes") == Some("Infra")
        && botao("btnNovo", "Novo", AcaoDoSei::GrupoContatoCadastrar)
        && botao("btnFechar", "Fechar", AcaoDoSei::Principal)
}

pub(super) fn ler_catalogo(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    unidade: &str,
    contexto: &web::Contexto<'_>,
    depois_do_ultimo: bool,
) -> anyhow::Result<Vec<Grupo>> {
    match super::ler(instalacao, html, unidade, contexto) {
        Ok(lista) => Ok(lista.grupos),
        Err(super::ErroLista::VazioNaoComprovado)
            if depois_do_ultimo && catalogo_vazio(instalacao, url, html, unidade, contexto) =>
        {
            Ok(Vec::new())
        }
        Err(erro) => Err(erro.into()),
    }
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
    depois_do_ultimo: bool,
    transporte: &mut impl EnvioDoControle,
) -> anyhow::Result<Pagina> {
    let controle = crate::transporte::envio_post::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| transporte.get(url, cookie),
    )?;
    let (unidade, contexto, url) =
        web::menu(&controle.instalacao, &controle.url, &controle.html, unidade)?;
    let resposta = transporte.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime);
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let grupos = ler_catalogo(
        &controle.instalacao,
        &url,
        &html,
        &unidade,
        &contexto,
        depois_do_ultimo,
    )?;
    Ok(Pagina {
        instalacao: controle.instalacao,
        url,
        unidade,
        html,
        codificacao,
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

fn excluir<'a>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    id: &'a str,
    confirmar: bool,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Resultado<'a>> {
    ensure!(
        !confirmar || sessao.origem() == "https://sei.test/sei",
        "ConfirmacaoDaExclusaoDeContatosRestritaABancada"
    );
    let pagina = abrir(sessao, unidade, false, envio)?;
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
        let retorno = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        let depois = abrir(
            sessao,
            Some(&pagina.unidade),
            pagina.grupos.len() == 1,
            envio,
        )
        .context(aviso)?;
        let RespostaDoEnvio::Redirecionamento(retorno) = retorno.context(aviso)? else {
            anyhow::bail!(aviso);
        };
        conferir_aceite(&pagina.instalacao, &retorno).context(aviso)?;
        ensure!(
            web::Contexto::do_controle(&pagina.instalacao, &pagina.url)
                == web::Contexto::do_controle(&depois.instalacao, &depois.url),
            aviso
        );
        conferir_exclusao(&pagina.grupos, &depois.grupos, id).context(aviso)?;
    }
    Ok(Resultado {
        unidade: pagina.unidade,
        id_grupo: id,
        nome: grupo.nome.clone(),
        confirmado: confirmar,
        requisicoes: if confirmar { 5 } else { 2 },
    })
}

pub(super) fn executar(cli: &crate::Cli, id: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let resultado = excluir(
        &sessao,
        cli.unidade.as_deref(),
        id,
        confirmar,
        &mut EnvioHttps,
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
