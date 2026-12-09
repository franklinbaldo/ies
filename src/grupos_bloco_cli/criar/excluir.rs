//! Exclusão de um grupo de blocos a partir da oferta individual da lista.
use super::{
    Grupo, LISTA, ORIGEM, PaginaDaLista, abrir, consulta, contexto, controle, integral,
    linha_do_grupo,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, consulta_do_controlador, decodificar_atributo,
    derivar_submissao_com_action, enviar_submissao_via, localizar_formulario,
};
use crate::tela_html::arvore;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};
use serde::Serialize;

const EXCLUIR: AcaoDoSei = AcaoDoSei::GrupoBlocoExcluir;
const FORM: &str = "frmGrupoBlocoLista";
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
    "hdnInfraCampoOrd",
    "hdnInfraTipoOrd",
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
        o_que: EstadoDoProcesso::GrupoBlocoExcluidoNaUnidade,
    },
};

pub(super) fn derivar(
    lista: &PaginaDaLista,
    grupos: &[Grupo],
    id: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(&lista.html);
    let form = localizar_formulario(&dom, FORM)?;
    let linha = linha_do_grupo(form, id)?;
    let mut ofertas = linha.elementos("a").filter(|e| {
        e.atributo("onclick")
            .is_some_and(|js| js.contains("acaoExcluir"))
    });
    let oferta = ofertas
        .next()
        .context("ExclusaoIndividualDeGrupoNaoOferecida")?;
    let ancora = format!("#ID-{id}");
    let inicio = format!("acaoExcluir('{id}',");
    ensure!(
        ofertas.next().is_none()
            && oferta.atributo("href") == Some(ancora.as_str())
            && oferta
                .atributo("onclick")
                .and_then(|js| js.strip_prefix(&inicio))
                .is_some_and(|args| args.starts_with('\'') && args.ends_with("');")),
        "OfertaDeExclusaoDeGrupoDivergente"
    );
    let ids = grupos
        .iter()
        .map(|g| g.id.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let n = grupos.len().to_string();
    for (chave, valor) in [
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraNroItens", n.as_str()),
        (ID, ""),
        ("hdnInfraItens", ids.as_str()),
        (SELECIONADOS, ""),
        ("hdnInfraSelecoes", "Infra"),
        ("hdnInfraCampoOrd", "Nome"),
        ("hdnInfraTipoOrd", "ASC"),
    ] {
        controle(form, chave, "hidden", Some(valor))?;
    }
    let hash = controle(form, "hdnInfraItensHash", "hidden", None)?;
    ensure!(
        hash.atributo("value")
            .is_some_and(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
            && !form
                .elementos("input")
                .any(|e| e.atributo("type") == Some("checkbox") && e.presente("checked")),
        "SelecaoDaExclusaoDeGrupoDivergente"
    );
    let action = crate::tela_html::javascript::url_de_exclusao_inline(&dom, FORM)
        .context("ActionDaExclusaoDoGrupoAusente")?;
    let action = decodificar_atributo(&action);
    let codificacao = lista
        .codificacao
        .context("CharsetDaExclusaoDoGrupoNaoConfirmado")?;
    let submissao = derivar_submissao_com_action(
        &OPERACAO,
        &lista.instalacao,
        &TelaServida {
            url: &lista.url,
            html: &lista.html,
            codificacao,
        },
        Some(&lista.unidade),
        &[(ID, id)],
        Some(&action),
    )?;
    let q = consulta(submissao.url())?;
    contexto(&consulta(&lista.url)?)?.conferir(&q)?;
    ensure!(
        q.acao_de_origem() == Ok(LISTA.como_na_url())
            && q.valores("id_grupo_bloco").next().is_none()
            && submissao.nomes_dos_campos() == CAMPOS,
        "ExclusaoIndividualDeGrupoInvalida"
    );
    Ok(submissao)
}

pub(super) fn conferir_aceite(retorno: &Redirecionamento302) -> anyhow::Result<()> {
    let local = retorno
        .localizacao()
        .context("RetornoDaExclusaoDeGrupoAusente")?;
    ensure!(!local.contains('#'), "AceiteDeExclusaoDeGrupoInvalido");
    let consulta_retorno = consulta_do_controlador(local, retorno.url_do_envio())
        .context("RetornoDaExclusaoDeGrupoAusente")?;
    let q = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta_retorno)?;
    contexto(&consulta(retorno.url_do_envio())?)?.conferir(&q)?;
    ensure!(
        q.acao() == Ok(LISTA.como_na_url())
            && q.acao_de_origem() == Ok(EXCLUIR.como_na_url())
            && q.valores("id_grupo_bloco").next().is_none(),
        "AceiteDeExclusaoDeGrupoInvalido"
    );
    Ok(())
}

pub(super) fn conferir_exclusao(antes: &[Grupo], depois: &[Grupo], id: &str) -> anyhow::Result<()> {
    ensure!(
        antes.len() == depois.len() + 1
            && antes.iter().any(|g| g.id == id)
            && depois.iter().all(|g| g.id != id && antes.contains(g)),
        "ExclusaoDeGrupoBlocoNaoConfirmada"
    );
    Ok(())
}

#[derive(Serialize)]
struct Resultado<'a> {
    unidade: String,
    id_grupo: &'a str,
    nome: String,
    confirmado: bool,
    requisicoes: usize,
}

fn excluir_via<'a>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    colheita: &super::super::Colheita<'_>,
    id: &'a str,
    confirmar: bool,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Resultado<'a>> {
    ensure!(
        !confirmar || sessao.origem() == ORIGEM,
        "ConfirmacaoDeGrupoBlocoRestritaABancada"
    );
    let lista = abrir(sessao, unidade, colheita, envio)?;
    let antes = integral(&lista)?;
    let grupo = antes
        .iter()
        .find(|g| g.id == id)
        .context("GrupoDeBlocosAusenteNaLista")?;
    let submissao = derivar(&lista, &antes, id)?;
    if confirmar {
        let aviso = "Exclusão do grupo não confirmada. Consulte a lista antes de repetir";
        let resposta = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        let releitura = abrir(sessao, Some(&lista.unidade), colheita, envio).context(aviso)?;
        let RespostaDoEnvio::Redirecionamento(retorno) = resposta.context(aviso)? else {
            anyhow::bail!(aviso);
        };
        conferir_aceite(&retorno).context(aviso)?;
        contexto(&consulta(&lista.url)?)?
            .conferir(&consulta(&releitura.url)?)
            .context(aviso)?;
        conferir_exclusao(&antes, &integral(&releitura).context(aviso)?, id).context(aviso)?;
    }
    Ok(Resultado {
        unidade: lista.unidade,
        id_grupo: id,
        nome: grupo.nome.clone(),
        confirmado: confirmar,
        requisicoes: if confirmar { 7 } else { 3 },
    })
}

pub(super) fn executar(
    cli: &crate::Cli,
    sessao: &ReferenciasDaSessao,
    colheita: &super::super::Colheita<'_>,
    id: &str,
    confirmar: bool,
    envio: &mut crate::visao_do_controle::EnvioContado<impl EnvioDoControle>,
) -> anyhow::Result<()> {
    let resultado = excluir_via(
        sessao,
        cli.unidade.as_deref(),
        colheita,
        id,
        confirmar,
        envio,
    )?;
    let mut resultado = resultado;
    resultado.requisicoes = envio.pedidos.total();
    if cli.json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else if resultado.confirmado {
        println!(
            "Grupo de blocos {id} excluído da unidade {}.",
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
