//! Identidade do marcador e leitura da caixa filtrada na visão R.
use super::url_publicada;
use crate::acao_do_sei::AcaoDoSei;
use crate::dominio::{Categoria, Processo, Tabela};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao_com_action,
    enviar_submissao_via,
};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{self, envio_post, sessao::ReferenciasDaSessao};
use anyhow::{Context, bail, ensure};
use regex::Regex;
use serde::Serialize;

const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProcedimentoControlar,
    formulario: "frmProcedimentoControlar",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &["hdnIdMarcador*"],
    campos_usuario: crate::pagina_do_controle::OBTER_PAGINA_DO_CONTROLE.campos_usuario,
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

struct Filtro {
    campo: String,
    anterior: String,
    filtrar: String,
    limpar: String,
}

fn decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn valor(html: &HtmlServido, campo: &str) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    let mut campos = form
        .elementos("input")
        .filter(|e| e.atributo("name") == Some(campo));
    let e = campos.next().context("Campo de filtro ausente")?;
    ensure!(
        campos.next().is_none()
            && e.atributo("id") == Some(campo)
            && e.atributo("type") == Some("hidden")
            && !e.presente("disabled"),
        "Campo de filtro ambiguo"
    );
    let v = e.atributo("value").context("Valor de filtro ausente")?;
    ensure!(v.is_empty() || decimal(v), "Valor de filtro invalido");
    Ok(v.to_owned())
}

fn filtro(html: &HtmlServido) -> anyhow::Result<Filtro> {
    let dom = arvore(html);
    let formulario = r"document\.getElementById\('frmProcedimentoControlar'\)";
    let mut achados = Vec::new();
    // A UnB chama o formulário diretamente; Goiás o associa à variável frm.
    for (declaracao, alvo) in [
        ("", formulario),
        (
            r"var\s+frm\s*=\s*document\.getElementById\('frmProcedimentoControlar'\);\s*",
            "frm",
        ),
    ] {
        let re = Regex::new(
            &[
                r"function\s+filtrarMarcador\(idMarcador\)\s*\{\s*",
                declaracao,
                r"document\.getElementById\('(hdnIdMarcador[0-9]+)'\)\.value\s*=\s*idMarcador;\s*",
                r"if\s*\(\s*idMarcador\s*==\s*null\s*\)\s*\{\s*",
                alvo,
                r"\.action\s*=\s*'([^']+)';\s*\}\s*else\s*\{\s*",
                alvo,
                r"\.action\s*=\s*'([^']+)';\s*\}\s*",
                alvo,
                r"\.submit\(\);\s*\}",
            ]
            .concat(),
        )?;
        for script in dom.elementos("script") {
            for c in re.captures_iter(&script.texto()) {
                achados.push((
                    c[1].to_owned(),
                    c[2].replace("&amp;", "&"),
                    c[3].replace("&amp;", "&"),
                ));
            }
        }
    }
    let [(campo, limpar, filtrar)] = achados.as_slice() else {
        bail!("Script de filtro ausente ou ambiguo");
    };
    Ok(Filtro {
        campo: campo.clone(),
        anterior: valor(html, campo)?,
        filtrar: filtrar.clone(),
        limpar: limpar.clone(),
    })
}

fn unidade(html: &HtmlServido, esperada: Option<&str>) -> anyhow::Result<String> {
    let contexto = crate::controle_contexto::contexto_da_pagina(html)?;
    let atual = contexto.unidade.context("Unidade nao identificada")?;
    ensure!(esperada.is_none_or(|u| u == atual), "Unidade inesperada");
    Ok(atual)
}

#[derive(Serialize)]
pub(super) struct Marcador {
    id: String,
    nome: String,
    processos_declarados: usize,
}

fn marcador(html: &HtmlServido, id: &str) -> anyhow::Result<Marcador> {
    let dom = arvore(html);
    let mut tabelas = dom.com_id("tblMarcadores");
    let tabela = tabelas.next().context("Tabela por marcadores ausente")?;
    ensure!(
        tabelas.next().is_none() && tabela.nome() == "table",
        "Tabela por marcadores ambigua"
    );
    let re = Regex::new(r"^filtrarMarcador\(\s*'?([0-9]+)'?\s*\)\s*;?$")?;
    // UnB: a coluna Marcador ocupa duas células (ícone e nome) e
    // não publica data-label. A contagem fica na primeira célula.
    let coluna_dupla = tabela
        .elementos("th")
        .filter(|th| th.atributo("colspan") == Some("2") && th.texto().trim() == "Marcador")
        .count()
        == 1;
    let mut encontrados = Vec::new();
    for linha in tabela.elementos("tr") {
        for link in linha.elementos("a") {
            let Some(c) = link.atributo("onclick").and_then(|s| re.captures(s)) else {
                continue;
            };
            if &c[1] != id {
                continue;
            }
            let celulas: Vec<_> = linha.elementos("td").collect();
            let nome = celulas
                .iter()
                .rev()
                .find(|e| e.atributo("data-label") == Some("Marcador"))
                .copied()
                .or_else(|| {
                    let [processos, icone, nome] = celulas.as_slice() else {
                        return None;
                    };
                    (coluna_dupla
                        && processos
                            .elementos("a")
                            .any(|a| a.atributo("onclick") == link.atributo("onclick"))
                        && icone.elementos("img").next().is_some())
                    .then_some(*nome)
                })
                .context("Nome de marcador ausente")?
                .texto();
            let nome = nome
                .trim()
                .strip_suffix(" - DESATIVADO")
                .unwrap_or(nome.trim())
                .trim();
            ensure!(!nome.is_empty(), "Nome de marcador vazio");
            encontrados.push(Marcador {
                id: id.to_owned(),
                nome: nome.to_owned(),
                processos_declarados: link.texto().trim().parse()?,
            });
        }
    }
    ensure!(
        encontrados.len() == 1,
        "Marcador ausente ou ambiguo na caixa"
    );
    Ok(encontrados.remove(0))
}

#[derive(Serialize)]
pub(super) struct Grupo {
    pub(super) total_declarado: usize,
    pub(super) faixa: Option<(usize, usize)>,
    pub(super) processos: Vec<Processo>,
}

fn grupo(
    html: &HtmlServido,
    categoria: Categoria,
    tabela: Tabela<Processo>,
) -> anyhow::Result<Grupo> {
    let faixa = crate::paginas::faixa_na_pagina(html, categoria)?;
    ensure!(
        faixa.is_some() || tabela.total_declarado == 0,
        "Faixa filtrada nao comprovada"
    );
    Ok(Grupo {
        total_declarado: tabela.total_declarado,
        faixa: faixa.map(|f| (f.inicio, f.fim)),
        processos: tabela.processos,
    })
}

#[derive(Serialize)]
pub(super) struct Leitura {
    pub(super) recebidos: Grupo,
    pub(super) gerados: Grupo,
    pub(super) completa: bool,
}

fn conferir_filtro_aplicado(
    html: &HtmlServido,
    atual: &str,
    campo: &str,
    id: &str,
) -> anyhow::Result<()> {
    unidade(html, Some(atual))?;
    ensure!(
        crate::controle_contexto::contexto_da_pagina(html)?.eh_resumida(),
        "Visao R nao comprovada"
    );
    ensure!(valor(html, campo)? == id, "Filtro nao aplicado");
    Ok(())
}

pub(super) fn ler_filtrada(
    html: &HtmlServido,
    atual: &str,
    campo: &str,
    m: &Marcador,
) -> anyhow::Result<Leitura> {
    conferir_filtro_aplicado(html, atual, campo, &m.id)?;
    ler_conteudo_filtrado(html, m)
}

fn ler_conteudo_filtrado(html: &HtmlServido, m: &Marcador) -> anyhow::Result<Leitura> {
    let dom = arvore(html);
    let mut filtros = dom.com_id("divFiltroMarcador");
    let f = filtros.next().context("Identidade do filtro ausente")?;
    ensure!(filtros.next().is_none(), "Identidade do filtro ambigua");
    let mut nomes = f.elementos("p");
    let nome = nomes.next().context("Nome do filtro ausente")?.texto();
    ensure!(
        nomes.next().is_none() && nome.trim() == m.nome,
        "Nome do filtro divergente"
    );
    let caixa = crate::caixa::parse_html(html)?;
    let recebidos = grupo(html, Categoria::Recebidos, caixa.recebidos)?;
    let gerados = grupo(html, Categoria::Gerados, caixa.gerados)?;
    let total = recebidos
        .total_declarado
        .checked_add(gerados.total_declarado)
        .context("Total excedido")?;
    ensure!(
        total == m.processos_declarados,
        "Contagem do marcador diverge da caixa"
    );
    let completa = [&recebidos, &gerados].iter().all(|g| {
        g.processos.len() == g.total_declarado
            && (g.total_declarado == 0 || g.faixa == Some((1, g.total_declarado)))
    });
    Ok(Leitura {
        recebidos,
        gerados,
        completa,
    })
}

fn confirmar_visao_por_marcadores(html: &HtmlServido) -> anyhow::Result<()> {
    let dom = arvore(html);
    let mut tabelas = dom.com_id("tblMarcadores");
    ensure!(
        tabelas.next().is_some_and(|t| t.nome() == "table") && tabelas.next().is_none(),
        "Retorno à visão por marcadores não confirmado"
    );
    Ok(())
}

fn conferir_valor_restaurado(html: &HtmlServido, atual: &str, f: &Filtro) -> anyhow::Result<()> {
    unidade(html, Some(atual))?;
    ensure!(
        valor(html, &f.campo)? == f.anterior,
        "Valor anterior nao confirmado"
    );
    Ok(())
}

fn html_da_resposta(resposta: RespostaDoEnvio) -> anyhow::Result<HtmlServido> {
    match resposta {
        RespostaDoEnvio::Html(html) => Ok(html),
        RespostaDoEnvio::Redirecionamento(_) => bail!("Resposta do filtro redirecionada"),
    }
}

mod execucao;
mod todas;
pub(crate) use execucao::executar;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campo_dinamico_e_restauracao() {
        let html = HtmlServido::de_teste(
            r#"<form id="frmProcedimentoControlar" method="post">
        <input type="hidden" id="hdnIdMarcador42" name="hdnIdMarcador42" value="12"></form>
        <script>function filtrarMarcador(idMarcador) {
            document.getElementById('hdnIdMarcador42').value = idMarcador;
            if (idMarcador == null) { document.getElementById('frmProcedimentoControlar').action = 'limpar'; }
            else { document.getElementById('frmProcedimentoControlar').action = 'filtrar'; }
            document.getElementById('frmProcedimentoControlar').submit();
        }</script>"#,
        );
        let f = filtro(&html).unwrap();
        assert_eq!(f.campo, "hdnIdMarcador42");
        assert_eq!(f.anterior, "12");
        assert_eq!(f.filtrar, "filtrar");
        assert_eq!(f.limpar, "limpar");
    }

    #[test]
    fn identidade_da_caixa_nao_e_catalogo() {
        let html = HtmlServido::de_teste(
            r#"<table id="tblMarcadores"><tr>
        <td><a onclick="filtrarMarcador(12)">1</a></td>
        <td data-label="Marcador">Teste - DESATIVADO</td></tr></table>"#,
        );
        let m = marcador(&html, "12").unwrap();
        assert_eq!(m.nome, "Teste");
        assert_eq!(m.processos_declarados, 1);
        assert!(marcador(&html, "13").is_err());
    }
}

#[cfg(test)]
#[path = "replay_caixa_marcador.rs"]
mod replay;
