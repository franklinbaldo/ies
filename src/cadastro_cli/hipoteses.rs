//! Consulta read-only das hipóteses legais ativas para nível restrito (`ID#NOME`).
use crate::colheita_do_controle::Colheita;
use crate::documento_externo_incluir::fluxo::abrir_cadastro_inicial;
use crate::formulario_web::TelaServida;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::Contador;
use crate::processo_criar_fluxo::abrir_cadastro_para_hipoteses;
use crate::processo_criar_hipotese::{ErroHipotese, listar_opcoes};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso};
use crate::tela_html::arvore;
use anyhow::{Context, ensure};
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct HipoteseLegal {
    pub(crate) id: String,
    pub(crate) nome: String,
    pub(crate) opcao: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct ListaHipotesesLegais {
    pub(crate) unidade: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) processo: Option<String>,
    pub(crate) nivel: &'static str,
    pub(crate) requisicoes: u32,
    pub(crate) hipoteses: Vec<HipoteseLegal>,
    pub(crate) total: usize,
}

fn conferir_restrito_oferecido(
    html: &crate::tela_html::HtmlServido,
    formulario_id: &str,
) -> anyhow::Result<()> {
    let dom = arvore(html);
    let formularios = dom.com_id(formulario_id).collect::<Vec<_>>();
    let [formulario] = formularios.as_slice() else {
        return Err(ErroHipotese::HipoteseLegalAjaxNaoDeclarada.into());
    };
    let controles = dom.com_id("optRestrito").collect::<Vec<_>>();
    let [controle] = controles.as_slice() else {
        anyhow::bail!("Nível restrito não oferecido neste cadastro");
    };
    ensure!(
        formulario
            .descendentes()
            .any(|elemento| elemento == *controle)
            && controle.nome().eq_ignore_ascii_case("input")
            && controle.atributo("name") == Some("rdoNivelAcesso")
            && controle.atributo("value") == Some("1")
            && !controle.presente("disabled"),
        "Nível restrito desabilitado ou fora do formulário"
    );
    Ok(())
}

pub(crate) fn listar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    processo: Option<&NumeroProcesso>,
    unidade_pedida: Option<&str>,
    indice: &IndiceLocal,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<ListaHipotesesLegais> {
    let cookie = sessao.cookie.lido()?;
    let (unidade, instalacao, url, html, mime, mut requisicoes, processo_str) =
        if let Some(nup) = processo {
            let mut rede = Contador::novo(envio);
            let inicial = abrir_cadastro_inicial(sessao, nup, unidade_pedida, indice, &mut rede)?;
            let dom = arvore(&inicial.html);
            if let Some(unidade_tela) = crate::controle_contexto::unidade_html(&dom)? {
                ensure!(
                    unidade_tela == inicial.unidade,
                    "Unidade da tela diferente da unidade ativa"
                );
            }
            conferir_restrito_oferecido(&inicial.html, "frmDocumentoCadastro")?;
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("Origem da instalação inválida")?;
            (
                inicial.unidade,
                instalacao,
                inicial.destino,
                inicial.html,
                inicial.mime,
                u32::from(rede.feitas()),
                Some(nup.as_str().to_owned()),
            )
        } else {
            let inicial = abrir_cadastro_para_hipoteses(sessao, unidade_pedida, colheita, envio)?;
            let dom = arvore(&inicial.html);
            if let Some(unidade_tela) = crate::controle_contexto::unidade_html(&dom)? {
                ensure!(
                    unidade_tela == inicial.unidade,
                    "Unidade da tela diferente da unidade ativa"
                );
            }
            conferir_restrito_oferecido(&inicial.html, "frmProcedimentoCadastro")?;
            (
                inicial.unidade,
                inicial.instalacao,
                inicial.url,
                inicial.html,
                inicial.mime,
                inicial.requisicoes,
                None,
            )
        };
    let codificacao =
        codificacao_da_tela(&mime).context("Codificação da tela de cadastro desconhecida")?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let opcoes = listar_opcoes(envio, &instalacao, &tela, &cookie, &mut requisicoes)?;
    let hipoteses: Vec<_> = opcoes
        .into_iter()
        .map(|(id, nome)| HipoteseLegal {
            opcao: format!("{id}#{nome}"),
            id,
            nome,
        })
        .collect();
    let total = hipoteses.len();
    Ok(ListaHipotesesLegais {
        unidade,
        processo: processo_str,
        nivel: "restrito",
        requisicoes,
        hipoteses,
        total,
    })
}
