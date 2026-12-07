//! Edição singular pela oferta da linha e confirmação do mesmo ID na releitura.
use super::{
    FORM, Grupo, LISTA, ORIGEM, PaginaDaLista, abrir, consulta, contexto, controle,
    destino_do_aceite, integral, normalizar_nome,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::tela_html::arvore;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use serde::Serialize;

const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoBlocoAlterar;
const ID: &str = "id_grupo_bloco";
const SALVAR: &str = "sbmAlterarGrupoBloco";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio(SALVAR),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdGrupoBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtNome"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoBlocoAlteradoNaUnidade,
    },
};

pub(super) fn url_alterar(lista: &PaginaDaLista, id: &str) -> anyhow::Result<String> {
    let dom = arvore(&lista.html);
    let form = localizar_formulario(&dom, "frmGrupoBlocoLista")?;
    let mut linhas = form.elementos("tr").filter(|linha| {
        linha
            .elementos("input")
            .any(|e| e.atributo("type") == Some("checkbox") && e.atributo("value") == Some(id))
    });
    let linha = linhas.next().context("GrupoDeBlocosAusenteNaLista")?;
    ensure!(linhas.next().is_none(), "GrupoDeBlocosAmbiguoNaLista");
    let links = linha
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|href| crate::consulta_do_controlador::menciona_acao(href, ALTERAR))
        .map(str::to_owned)
        .collect();
    let url = crate::unidade_lupa::destino_de_candidatos(
        links,
        &lista.url,
        &lista.instalacao.url_base(),
        ALTERAR,
    )?;
    let alvo = consulta(&url)?;
    ensure!(
        alvo.acao_de_origem() == Ok(LISTA.como_na_url())
            && alvo.unico("acao_retorno") == Ok(LISTA.como_na_url())
            && alvo.unico(ID) == Ok(id),
        "LinkDeAlteracaoDeGrupoInvalido"
    );
    contexto(&consulta(&lista.url)?)?.conferir(&alvo)?;
    Ok(url)
}

pub(super) fn derivar(
    lista: &PaginaDaLista,
    tela: &TelaServida<'_>,
    grupo: &Grupo,
    nome: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    controle(form, "hdnInfraTipoPagina", "hidden", Some("1"))?;
    controle(form, "hdnIdGrupoBloco", "hidden", Some(&grupo.id))?;
    let campo = controle(form, "txtNome", "text", None)?;
    let anterior = campo.atributo("value").context("NomeAnteriorAusente")?;
    ensure!(
        campo.atributo("maxlength") == Some("100") && normalizar_nome(anterior) == grupo.nome,
        "NomeAnteriorDoGrupoNaoConfirmado"
    );
    let envio = derivar_submissao(
        &OPERACAO,
        &lista.instalacao,
        tela,
        Some(&lista.unidade),
        &[("txtNome", nome)],
    )?;
    let q = consulta(envio.url())?;
    contexto(&consulta(tela.url)?)?.conferir(&q)?;
    ensure!(
        q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && envio.nomes_dos_campos()
                == ["hdnInfraTipoPagina", SALVAR, "txtNome", "hdnIdGrupoBloco"],
        "AlteracaoDeGrupoBlocoInvalida"
    );
    Ok(envio)
}

pub(super) fn conferir_aceite(retorno: &Redirecionamento302, id: &str) -> anyhow::Result<()> {
    let (q, ancora) = destino_do_aceite(retorno)?;
    ensure!(
        q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && ancora.strip_prefix("ID-") == Some(id),
        "AceiteDeAlteracaoDeGrupoInvalido"
    );
    Ok(())
}

pub(super) fn conferir_alteracao(
    antes: &[Grupo],
    depois: &[Grupo],
    id: &str,
    nome: &str,
) -> anyhow::Result<()> {
    let esperado = normalizar_nome(nome);
    ensure!(
        antes.len() == depois.len()
            && antes.iter().any(|g| g.id == id && g.nome != esperado)
            && depois.iter().any(|g| g.id == id && g.nome == esperado)
            && antes
                .iter()
                .filter(|g| g.id != id)
                .all(|g| depois.contains(g)),
        "AlteracaoDeGrupoBlocoNaoConfirmada"
    );
    Ok(())
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    id_grupo: &'a str,
    nome_anterior: String,
    nome: &'a str,
    confirmado: bool,
    requisicoes: usize,
}

fn alterar_via<'a>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    id: &'a str,
    nome: &'a str,
    confirmar: bool,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Resultado<'a>> {
    ensure!(
        !confirmar || sessao.origem() == ORIGEM,
        "ConfirmacaoDeGrupoBlocoRestritaABancada"
    );
    let lista = abrir(sessao, unidade, envio)?;
    let antes = integral(&lista)?;
    let grupo = antes
        .iter()
        .find(|g| g.id == id)
        .context("GrupoDeBlocosAusenteNaLista")?;
    ensure!(
        grupo.nome != normalizar_nome(nome),
        "NomeDeGrupoBlocoSemAlteracao"
    );
    let url = url_alterar(&lista, id)?;
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .context("CharsetDaAlteracaoDoGrupoNaoConfirmado")?;
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let submissao = derivar(
        &lista,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        grupo,
        nome,
    )?;
    if confirmar {
        let aviso = "Alteração do grupo não confirmada. Consulte a lista antes de repetir";
        let resposta = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        let releitura = abrir(sessao, Some(&lista.unidade), envio).context(aviso)?;
        let RespostaDoEnvio::Redirecionamento(retorno) = resposta.context(aviso)? else {
            anyhow::bail!(aviso);
        };
        conferir_aceite(&retorno, id).context(aviso)?;
        contexto(&consulta(&lista.url)?)?
            .conferir(&consulta(&releitura.url)?)
            .context(aviso)?;
        conferir_alteracao(&antes, &integral(&releitura).context(aviso)?, id, nome)
            .context(aviso)?;
    }
    Ok(Resultado {
        unidade: lista.unidade,
        id_grupo: id,
        nome_anterior: grupo.nome.clone(),
        nome,
        confirmado: confirmar,
        requisicoes: if confirmar { 8 } else { 4 },
    })
}

pub(super) fn executar(
    cli: &crate::Cli,
    sessao: &ReferenciasDaSessao,
    id: &str,
    nome: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let resultado = alterar_via(
        sessao,
        cli.unidade.as_deref(),
        id,
        nome,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if resultado.confirmado {
        println!(
            "Grupo de blocos {id} renomeado para {nome} na unidade {}.",
            resultado.unidade
        );
    } else {
        println!(
            "Prévia de alteração do grupo {id} para {nome} na unidade {}.",
            resultado.unidade
        );
    }
    Ok(())
}
