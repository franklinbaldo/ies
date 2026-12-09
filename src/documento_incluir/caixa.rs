//! Seleção estrita de processos visíveis no Controle.
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::menciona_acao;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, decodificar_atributo,
    derivar_submissao_com_action, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pesquisa_web::redirecionamento::{OrigemDoTrabalho, UrlDeTrabalho, conferir_trabalho};
use crate::processo::NumeroProcesso;
use crate::tela_html::{Elemento, arvore};
use anyhow::{Context, Result, ensure};

const LISTAS: &[(&str, &str)] = &[
    ("chkRecebidosItem", "hdnRecebidosItensSelecionados"),
    ("chkGeradosItem", "hdnGeradosItensSelecionados"),
];

const SELECIONAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerarMultiplo,
    formulario: "frmProcedimentoControlar",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnRecebidosItensSelecionados",
        "hdnGeradosItensSelecionados",
    ],
    campos_ocultos_reescritos: &[
        "hdnRecebidosItensSelecionados",
        "hdnGeradosItensSelecionados",
    ],
    campos_usuario: &[
        "chkRecebidosItem*",
        "chkGeradosItem*",
        "txtBloco",
        "selRecebidosPaginacaoSuperior",
        "selRecebidosPaginacaoInferior",
        "selGeradosPaginacaoSuperior",
        "selGeradosPaginacaoInferior",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Alvo {
    pub(super) nup: NumeroProcesso,
    pub(super) id: String,
    pub(super) trabalho: Option<UrlDeTrabalho>,
}

fn oferta(dom: &crate::tela_html::Documento) -> Result<String> {
    let mut links = dom
        .elementos("body")
        .flat_map(Elemento::descendentes)
        .filter_map(|n| {
            if n.presente("disabled") {
                return None;
            }
            let onclick = n.atributo("onclick")?.trim().trim_end_matches(';');
            let args = onclick.strip_prefix("return acaoControleProcessos('")?;
            let (href, fim) = args.split_once('\'')?;
            (fim == ", true, true)" && menciona_acao(href, SELECIONAR.acao)).then_some(href)
        });
    let href = links
        .next()
        .context("Inclusão múltipla não oferecida na caixa")?;
    ensure!(
        links.next().is_none(),
        "Ofertas repetidas de inclusão múltipla"
    );
    Ok(href.to_owned())
}

fn checkbox<'a>(form: Elemento<'a>, id: &str) -> Result<(&'a str, &'static str)> {
    let mut candidatos = form
        .elementos("input")
        .filter(|n| n.atributo("type") == Some("checkbox") && n.atributo("value") == Some(id));
    let escolhido = candidatos.next().context("Processo sem seleção na caixa")?;
    ensure!(
        candidatos.next().is_none() && !escolhido.presente("disabled"),
        "Seleção ausente ou ambígua"
    );
    let nome = escolhido.atributo("name").context("Checkbox sem nome")?;
    let (_, campo) = LISTAS
        .iter()
        .find(|(prefixo, _)| {
            nome.strip_prefix(prefixo)
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .context("Checkbox fora dos grupos da caixa resumida")?;
    Ok((nome, campo))
}

pub(super) fn selecionar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    nups: &[NumeroProcesso],
) -> Result<(Vec<Alvo>, SubmissaoDerivada)> {
    super::conferir_pedido(nups)?;
    let linhas = crate::caixa::linhas_com_link(tela.html)?;
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, SELECIONAR.formulario)?;
    let href = oferta(&dom)?;
    let mut alvos = Vec::new();
    let mut grupos: [Vec<String>; 2] = [Vec::new(), Vec::new()];
    let mut campos = crate::pagina_do_controle::campos_do_usuario(
        form,
        crate::pagina_do_controle::OBTER_PAGINA_DO_CONTROLE.campos_usuario,
    )?;
    for nup in nups {
        let mut candidatas = linhas.iter().filter(|linha| linha.numero == nup.as_str());
        let linha = candidatas
            .next()
            .with_context(|| format!("Processo fora da caixa: {}", nup.as_str()))?;
        ensure!(candidatas.next().is_none(), "Processo ambíguo na caixa");
        ensure!(
            !alvos.iter().any(|a: &Alvo| a.id == linha.id),
            "Processo duplicado na seleção"
        );
        let (nome, grupo) = checkbox(form, &linha.id)?;
        let indice = usize::from(grupo == LISTAS[1].1);
        grupos[indice].push(linha.id.clone());
        campos.push((nome.to_owned(), linha.id.clone()));
        let trabalho = linha.href.as_deref().and_then(|href| {
            let href = decodificar_atributo(href);
            conferir_trabalho(
                Some(&href),
                tela.url,
                instalacao,
                OrigemDoTrabalho::Controle { id: &linha.id },
            )
            .ok()
            .map(|conferido| conferido.trabalho)
        });
        alvos.push(Alvo {
            nup: nup.clone(),
            id: linha.id.clone(),
            trabalho,
        });
    }
    for ((_, campo), ids) in LISTAS.iter().zip(grupos) {
        campos.push(((*campo).to_owned(), ids.join(",")));
    }
    let pares: Vec<_> = campos
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    let post = derivar_submissao_com_action(
        &SELECIONAR,
        instalacao,
        tela,
        Some(unidade),
        &pares,
        Some(&href),
    )?;
    Ok((alvos, post))
}
