//! Resolução e validação dos filtros de órgão (`selOrgao`) e tipo de processo (`hdnTiposProcedimento`).
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::formulario_web::{
    CodificacaoDaTela, ConsultaAjax, EfeitoAvaliado, OrigemDaConsultaAjax,
    derivar_consulta_ajax_com_origem,
};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::decodificar_resposta_xml;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};

const AUTOCOMPLETAR_TIPO: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::TipoProcedimentoAutoCompletar,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN1 gerar_estatisticas_desempenho_processos: tipo_procedimento_auto_completar",
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OrgaoSelecionado {
    pub(super) valor: String,
    pub(super) sigla: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TipoSelecionado {
    pub(super) id: String,
    pub(super) descricao: String,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn selecionar_orgao(form: Elemento<'_>) -> anyhow::Result<Elemento<'_>> {
    let mut selects = form
        .elementos("select")
        .filter(|no| no.atributo("name") == Some("selOrgao"));
    let sel = selects
        .next()
        .context("Seletor selOrgao ausente no formulário de desempenho")?;
    ensure!(selects.next().is_none(), "Seletor selOrgao ambíguo");
    Ok(sel)
}

pub(super) fn resolver_orgao(
    html: &HtmlServido,
    form_nome: &str,
    solicitado: &str,
) -> anyhow::Result<OrgaoSelecionado> {
    let pedido = solicitado.trim();
    ensure!(
        !pedido.is_empty(),
        "Informe um valor não vazio para --orgao"
    );
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, form_nome)?;
    let sel = selecionar_orgao(form)?;
    let opcoes: Vec<OrgaoSelecionado> = sel
        .elementos("option")
        .filter_map(|opt| {
            let valor = opt.atributo("value")?;
            if valor == "null" {
                return None;
            }
            let rotulo = texto(opt);
            let sigla = if rotulo.is_empty() {
                valor.to_owned()
            } else {
                rotulo
            };
            Some(OrgaoSelecionado {
                valor: valor.to_owned(),
                sigla,
            })
        })
        .collect();
    let exatos: Vec<_> = opcoes
        .iter()
        .filter(|o| o.valor == pedido || o.sigla == pedido)
        .cloned()
        .collect();
    if exatos.len() == 1 {
        return Ok(exatos.into_iter().next().expect("exato único"));
    }
    ensure!(
        exatos.is_empty(),
        "Órgão '{pedido}' ambíguo no seletor selOrgao"
    );
    let insensiveis: Vec<_> = opcoes
        .into_iter()
        .filter(|o| o.sigla.eq_ignore_ascii_case(pedido))
        .collect();
    ensure!(
        !insensiveis.is_empty(),
        "Órgão '{pedido}' não oferecido em selOrgao"
    );
    ensure!(
        insensiveis.len() == 1,
        "Órgão '{pedido}' ambíguo em selOrgao"
    );
    Ok(insensiveis.into_iter().next().expect("órgão único"))
}

pub(super) fn confirmar_orgao(
    form: Elemento<'_>,
    esperado: &OrgaoSelecionado,
) -> anyhow::Result<()> {
    let sel = selecionar_orgao(form)?;
    let selecionadas: Vec<_> = sel
        .elementos("option")
        .filter(|opt| opt.presente("selected"))
        .filter_map(|opt| opt.atributo("value"))
        .collect();
    ensure!(
        selecionadas.as_slice() == [esperado.valor.as_str()],
        "A resposta de desempenho não confirmou o órgão selecionado"
    );
    Ok(())
}

fn extrair_url_autocomplete(html: &HtmlServido) -> anyhow::Result<String> {
    let mut urls = Vec::new();
    for linha in html.lines() {
        let linha = linha.trim();
        if !linha.contains("objAutoCompletarTipoProcedimento")
            || !linha.contains("infraAjaxAutoCompletar")
        {
            continue;
        }
        for segmento in linha.split('\'') {
            if segmento
                .starts_with("controlador_ajax.php?acao_ajax=tipo_procedimento_auto_completar")
            {
                urls.push(segmento.replace("&amp;", "&"));
            }
        }
    }
    ensure!(
        urls.len() == 1,
        "Endpoint de autocompletar tipo_procedimento_auto_completar ausente ou ambíguo"
    );
    Ok(urls.into_iter().next().expect("url única"))
}

fn escolher_tipo_xml(termo: &str, xml: &str) -> anyhow::Result<TipoSelecionado> {
    let resposta = RespostaAjax::ler(xml).context("XML inválido de tipo de processo")?;
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        anyhow::bail!("Resposta inesperada em tipo_procedimento_auto_completar");
    };
    let mut itens = Vec::new();
    for item in raiz.descendentes("item") {
        let id = item
            .atributo("id")
            .context("Item de tipo sem id")?
            .trim()
            .to_owned();
        let descricao = item
            .atributo("descricao")
            .context("Item de tipo sem descricao")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        ensure!(
            !id.is_empty() && !descricao.is_empty(),
            "Item de tipo vazio"
        );
        itens.push(TipoSelecionado { id, descricao });
    }
    ensure!(!itens.is_empty(), "Nenhum tipo encontrado para '{termo}'");
    let exatos: Vec<_> = itens
        .iter()
        .filter(|t| t.id == termo || t.descricao == termo)
        .cloned()
        .collect();
    if exatos.len() == 1 {
        return Ok(exatos.into_iter().next().expect("tipo exato"));
    }
    ensure!(exatos.is_empty(), "Tipo '{termo}' ambíguo");
    let insensiveis: Vec<_> = itens
        .iter()
        .filter(|t| t.descricao.eq_ignore_ascii_case(termo))
        .cloned()
        .collect();
    if insensiveis.len() == 1 {
        return Ok(insensiveis.into_iter().next().expect("tipo único"));
    }
    ensure!(insensiveis.is_empty(), "Tipo '{termo}' ambíguo");
    if itens.len() == 1 {
        return Ok(itens.into_iter().next().expect("candidato único"));
    }
    let opcoes: Vec<_> = itens
        .iter()
        .take(5)
        .map(|t| format!("{} ({})", t.descricao, t.id))
        .collect();
    anyhow::bail!(
        "Tipo '{termo}' ambíguo ({} candidatos, ex.: {})",
        itens.len(),
        opcoes.join("; ")
    )
}

pub(super) fn resolver_tipos(
    instalacao: &Instalacao,
    url_tela: &str,
    html: &HtmlServido,
    _mime: &str,
    cookie: &str,
    tipos: &[String],
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Vec<TipoSelecionado>> {
    if tipos.is_empty() {
        return Ok(Vec::new());
    }
    let url_ajax = extrair_url_autocomplete(html)?;
    let mut selecionados: Vec<TipoSelecionado> = Vec::new();
    for raw in tipos {
        let termo = raw.trim();
        ensure!(!termo.is_empty(), "Informe um valor não vazio para --tipo");
        let consulta = derivar_consulta_ajax_com_origem(
            &AUTOCOMPLETAR_TIPO,
            instalacao,
            OrigemDaConsultaAjax {
                url: url_tela,
                codificacao: CodificacaoDaTela::Utf8,
            },
            &url_ajax,
            &[("palavras_pesquisa", termo)],
        )?;
        let resp = envio.post(consulta, cookie)?;
        ensure!(
            resp.localizacao.is_none(),
            "Autocompletar de tipo de processo redirecionou inesperadamente"
        );
        let xml = decodificar_resposta_xml(resp.resposta)?;
        let escolhido = escolher_tipo_xml(termo, &xml)?;
        if !selecionados.iter().any(|t| t.id == escolhido.id) {
            selecionados.push(escolhido);
        }
    }
    Ok(selecionados)
}

pub(super) fn codificar_tipos_hdn(tipos: &[TipoSelecionado]) -> String {
    tipos
        .iter()
        .map(|t| format!("{}±{}", t.id, t.descricao))
        .collect::<Vec<_>>()
        .join("¥")
}
