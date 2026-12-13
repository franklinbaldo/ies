//! Lê os totais do relatório de Estatísticas publicado pelo SEI.
use crate::legenda::ler_legenda;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::unidade_desempenho::filtros::{OrgaoSelecionado, confirmar_orgao};
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioContado, EnvioHttps};
use anyhow::{Context, ensure};
use iesei::estatisticas_unidade::{
    ABERTOS, DOCUMENTOS, EXTERNOS, FECHADOS, GERADOS, Resumo, TEMPO, TRAMITADOS,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct EstatisticaTipoQuantidade {
    pub(crate) tipo: String,
    pub(crate) quantidade: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct EstatisticaTipoTempo {
    pub(crate) tipo: String,
    pub(crate) tempo_medio: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct DetalhamentoEstatisticas {
    pub(crate) processos_gerados: Vec<EstatisticaTipoQuantidade>,
    pub(crate) processos_com_tramitacao: Vec<EstatisticaTipoQuantidade>,
    pub(crate) andamentos_fechados: Vec<EstatisticaTipoQuantidade>,
    pub(crate) andamentos_abertos: Vec<EstatisticaTipoQuantidade>,
    pub(crate) tempos_medios_de_tramitacao: Vec<EstatisticaTipoTempo>,
    pub(crate) documentos_gerados: Option<Vec<EstatisticaTipoQuantidade>>,
    pub(crate) documentos_externos: Option<Vec<EstatisticaTipoQuantidade>>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tabela_unica<'d>(
    dom: &'d crate::tela_html::Documento,
    nome: &str,
) -> anyhow::Result<Option<Elemento<'d>>> {
    let mut tabelas = dom.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|c| texto(c).trim_end_matches(':') == nome)
    });
    let Some(tabela) = tabelas.next() else {
        return Ok(None);
    };
    ensure!(tabelas.next().is_none(), "Tabela repetida ({nome})");
    Ok(Some(tabela))
}

fn linhas_da_tabela(tabela: Elemento<'_>) -> Vec<Vec<String>> {
    tabela
        .elementos("tr")
        .filter_map(|linha| {
            let celulas: Vec<_> = linha
                .filhos()
                .filter(|c| c.nome() == "td")
                .map(texto)
                .collect();
            (!celulas.is_empty()).then_some(celulas)
        })
        .collect()
}

fn numero_tabela(valor: &str) -> anyhow::Result<i64> {
    let l = ler_legenda(&format!("{valor} registros:"))?;
    Ok(i64::try_from(l.total)?)
}

fn total(
    dom: &crate::tela_html::Documento,
    nome: &str,
    rotulo: &str,
) -> anyhow::Result<Option<String>> {
    let Some(tabela) = tabela_unica(dom, nome)? else {
        return Ok(None);
    };
    let linhas = linhas_da_tabela(tabela);
    let celulas = linhas.last().context("Tabela sem linhas")?;
    let (Some(primeira), Some(ultima)) = (celulas.first(), celulas.last()) else {
        anyhow::bail!("Tabela sem células de total ({nome})");
    };
    ensure!(
        primeira == rotulo && celulas.len() >= 2 && !ultima.is_empty(),
        "Total publicado sem valor ({nome})"
    );
    Ok(Some(ultima.clone()))
}

fn detalhar_quantidades(
    dom: &crate::tela_html::Documento,
    nome: &str,
) -> anyhow::Result<Option<Vec<EstatisticaTipoQuantidade>>> {
    let Some(tabela) = tabela_unica(dom, nome)? else {
        return Ok(None);
    };
    let linhas = linhas_da_tabela(tabela);
    let (rodape, corpo) = linhas.split_last().context("Tabela sem linhas")?;
    let (Some(rotulo_rodape), Some(valor_rodape)) = (rodape.first(), rodape.last()) else {
        anyhow::bail!("Tabela sem células de total ({nome})");
    };
    ensure!(
        rotulo_rodape == "TOTAL:" && rodape.len() >= 2 && !valor_rodape.is_empty(),
        "Total publicado sem valor ({nome})"
    );
    let total_declarado = numero_tabela(valor_rodape)?;
    let mut itens = Vec::with_capacity(corpo.len());
    let mut soma = 0i64;
    for celulas in corpo {
        let (Some(tipo), Some(valor)) = (celulas.first(), celulas.last()) else {
            anyhow::bail!("Linha incompleta na tabela ({nome})");
        };
        ensure!(
            celulas.len() >= 2 && !tipo.is_empty() && !valor.is_empty(),
            "Linha de tipo inválida na tabela ({nome})"
        );
        let quantidade = numero_tabela(valor)?;
        soma += quantidade;
        itens.push(EstatisticaTipoQuantidade {
            tipo: tipo.clone(),
            quantidade,
        });
    }
    ensure!(
        soma == total_declarado,
        "Soma dos tipos ({soma}) diverge do total ({total_declarado}) em ({nome})"
    );
    Ok(Some(itens))
}

fn detalhar_tempos(
    dom: &crate::tela_html::Documento,
    nome: &str,
) -> anyhow::Result<Vec<EstatisticaTipoTempo>> {
    let tabela = tabela_unica(dom, nome)?.context("Tabela de tempos médios ausente")?;
    let linhas = linhas_da_tabela(tabela);
    let (rodape, corpo) = linhas.split_last().context("Tabela sem linhas")?;
    let [rotulo_rodape, valor_rodape] = rodape.as_slice() else {
        anyhow::bail!("Linha GERAL inválida ({nome})");
    };
    ensure!(
        rotulo_rodape == "GERAL:" && !valor_rodape.is_empty(),
        "Tempo médio geral inválido ({nome})"
    );
    let mut itens = Vec::with_capacity(corpo.len());
    for celulas in corpo {
        let [tipo, tempo_medio] = celulas.as_slice() else {
            anyhow::bail!("Linha de tempo inválido ({nome})");
        };
        ensure!(
            !tipo.is_empty() && !tempo_medio.is_empty(),
            "Tipo ou tempo médio vazio ({nome})"
        );
        itens.push(EstatisticaTipoTempo {
            tipo: tipo.clone(),
            tempo_medio: tempo_medio.clone(),
        });
    }
    Ok(itens)
}

fn conferir_formulario(
    dom: &crate::tela_html::Documento,
    (de, ate): (DataCivil, DataCivil),
    orgao_esperado: Option<&OrgaoSelecionado>,
) -> anyhow::Result<()> {
    let mut formularios = dom.com_id("frmEstatisticas");
    let form = formularios
        .next()
        .filter(|n| n.nome() == "form")
        .context("Formulário de estatísticas ausente")?;
    ensure!(
        formularios.next().is_none(),
        "Formulário de estatísticas repetido"
    );
    for (nome, esperada) in [("txtPeriodoDe", de), ("txtPeriodoA", ate)] {
        let mut datas = form
            .elementos("input")
            .filter(|n| n.atributo("name") == Some(nome));
        let observada = datas
            .next()
            .and_then(|n| n.atributo("value"))
            .and_then(DataCivil::ler);
        ensure!(
            observada == Some(esperada) && datas.next().is_none(),
            "Período publicado diferente do solicitado"
        );
    }
    if let Some(orgao) = orgao_esperado {
        confirmar_orgao(form, orgao)?;
    }
    Ok(())
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn ler(html: &HtmlServido, periodo: (DataCivil, DataCivil)) -> anyhow::Result<Resumo> {
    ler_com_orgao(html, periodo, None)
}

pub(crate) fn ler_com_orgao(
    html: &HtmlServido,
    periodo: (DataCivil, DataCivil),
    orgao_esperado: Option<&OrgaoSelecionado>,
) -> anyhow::Result<Resumo> {
    let dom = arvore(html);
    conferir_formulario(&dom, periodo, orgao_esperado)?;
    let quantidade = |nome| -> anyhow::Result<Option<i64>> {
        total(&dom, nome, "TOTAL:")?
            .map(|n| numero_tabela(&n))
            .transpose()
    };
    let obrigatorio = |nome| -> anyhow::Result<i64> {
        quantidade(nome)?.with_context(|| format!("Tabela obrigatória ausente ({nome})"))
    };
    Ok(Resumo {
        processos_gerados: obrigatorio(GERADOS)?,
        processos_com_tramitacao: obrigatorio(TRAMITADOS)?,
        andamentos_fechados: obrigatorio(FECHADOS)?,
        andamentos_abertos: obrigatorio(ABERTOS)?,
        tempo_medio_de_tramitacao: total(&dom, TEMPO, "GERAL:")?
            .context("Tempo médio geral ausente")?,
        documentos_gerados: quantidade(DOCUMENTOS)?,
        documentos_externos: quantidade(EXTERNOS)?,
    })
}

pub(crate) fn ler_detalhamento(html: &HtmlServido) -> anyhow::Result<DetalhamentoEstatisticas> {
    let dom = arvore(html);
    let obrigatorio = |nome| -> anyhow::Result<Vec<EstatisticaTipoQuantidade>> {
        detalhar_quantidades(&dom, nome)?
            .with_context(|| format!("Tabela obrigatória ausente ({nome})"))
    };
    Ok(DetalhamentoEstatisticas {
        processos_gerados: obrigatorio(GERADOS)?,
        processos_com_tramitacao: obrigatorio(TRAMITADOS)?,
        andamentos_fechados: obrigatorio(FECHADOS)?,
        andamentos_abertos: obrigatorio(ABERTOS)?,
        tempos_medios_de_tramitacao: detalhar_tempos(&dom, TEMPO)?,
        documentos_gerados: detalhar_quantidades(&dom, DOCUMENTOS)?,
        documentos_externos: detalhar_quantidades(&dom, EXTERNOS)?,
    })
}

pub(crate) fn consultar(
    unidade_esperada: Option<&str>,
    json: bool,
    de: DataCivil,
    ate: DataCivil,
    orgao: Option<&str>,
    detalhar: bool,
) -> anyhow::Result<()> {
    ensure!(
        de <= ate,
        "O início do período deve anteceder ou coincidir com o fim"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = crate::colheita_do_controle::Colheita::das_referencias(&indice, &sessao);
    let mut envio = EnvioContado::novo(EnvioHttps);
    let (unidade, _, orgao_sel, tela) = crate::unidade_acervo::consultar_estatisticas_via(
        &sessao,
        unidade_esperada,
        (de, ate),
        orgao,
        &colheita,
        &mut envio,
    )?;
    let resumo = ler_com_orgao(&tela.html, (de, ate), orgao_sel.as_ref())?;
    let detalhamento = detalhar.then(|| ler_detalhamento(&tela.html)).transpose()?;
    if json {
        let mut valor = serde_json::json!({
            "unidade": unidade,
            "de": de.to_string(),
            "ate": ate.to_string(),
            "totais": {
                "processos_gerados": resumo.processos_gerados,
                "processos_com_tramitacao": resumo.processos_com_tramitacao,
                "andamentos_fechados": resumo.andamentos_fechados,
                "andamentos_abertos": resumo.andamentos_abertos,
                "tempo_medio_de_tramitacao": resumo.tempo_medio_de_tramitacao,
                "documentos_gerados": resumo.documentos_gerados,
                "documentos_externos": resumo.documentos_externos,
            },
            "requisicoes": envio.pedidos.total(),
        });
        if let Some(orgao_sel) = &orgao_sel {
            valor["orgao"] = serde_json::json!(orgao_sel.sigla);
        }
        if let Some(det) = &detalhamento {
            valor["detalhamento"] = serde_json::json!(det);
        }
        println!("{valor}");
    } else {
        match &orgao_sel {
            Some(orgao_sel) => println!(
                "{unidade} [{orgao}] ({de} a {ate})",
                orgao = orgao_sel.sigla
            ),
            None => println!("{unidade} ({de} a {ate})"),
        }
        for (rotulo, total) in [
            (GERADOS, Some(resumo.processos_gerados)),
            (TRAMITADOS, Some(resumo.processos_com_tramitacao)),
            (FECHADOS, Some(resumo.andamentos_fechados)),
            (ABERTOS, Some(resumo.andamentos_abertos)),
            (DOCUMENTOS, resumo.documentos_gerados),
            (EXTERNOS, resumo.documentos_externos),
        ] {
            if let Some(total) = total {
                println!("{rotulo}: {total}");
            }
        }
        println!("{TEMPO}: {}", resumo.tempo_medio_de_tramitacao);
        if let Some(det) = &detalhamento {
            for (rotulo, itens) in [
                (GERADOS, Some(&det.processos_gerados)),
                (TRAMITADOS, Some(&det.processos_com_tramitacao)),
                (FECHADOS, Some(&det.andamentos_fechados)),
                (ABERTOS, Some(&det.andamentos_abertos)),
                (DOCUMENTOS, det.documentos_gerados.as_ref()),
                (EXTERNOS, det.documentos_externos.as_ref()),
            ] {
                if let Some(itens) = itens.filter(|i| !i.is_empty()) {
                    println!("-- {rotulo} --");
                    for item in itens {
                        println!("  {}: {}", item.tipo, item.quantidade);
                    }
                }
            }
            if !det.tempos_medios_de_tramitacao.is_empty() {
                println!("-- {TEMPO} --");
                for item in &det.tempos_medios_de_tramitacao {
                    println!("  {}: {}", item.tipo, item.tempo_medio);
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detalhamento_multimes_soma_ultima_coluna_e_valida_totais() {
        let html = HtmlServido::de_teste(
            r#"<form id="frmEstatisticas">
              <select name="selOrgao"><option value="0" selected>UFRJ</option></select>
              <input name="txtPeriodoDe" value="01/11/2026">
              <input name="txtPeriodoA" value="13/12/2026">
            </form>
            <table><caption>Processos gerados no período:</caption>
              <tr><th>Tipo</th><th>2026</th><th>Nov</th><th>Dez</th></tr>
              <tr><td>Tipo A</td><td>&nbsp;</td><td>1</td><td>1</td></tr>
              <tr><td>Tipo B</td><td>2</td><td>0</td><td>2</td></tr>
              <tr><td>TOTAL:</td><td>2</td><td>1</td><td>3</td></tr>
            </table>
            <table><caption>Processos com tramitação no período:</caption>
              <tr><td>Tipo A</td><td>3</td></tr>
              <tr><td>TOTAL:</td><td>3</td></tr>
            </table>
            <table><caption>Processos com andamento fechado na unidade ao final do período:</caption>
              <tr><td>Tipo A</td><td>1</td></tr>
              <tr><td>TOTAL:</td><td>1</td></tr>
            </table>
            <table><caption>Processos com andamento aberto na unidade ao final do período:</caption>
              <tr><td>Tipo A</td><td>2</td></tr>
              <tr><td>TOTAL:</td><td>2</td></tr>
            </table>
            <table><caption>Tempos médios de tramitação no período:</caption>
              <tr><td>Tipo A</td><td>1d 2h</td></tr>
              <tr><td>GERAL:</td><td>1d 2h</td></tr>
            </table>"#,
        );
        let de = DataCivil::ler("01/11/2026").unwrap();
        let ate = DataCivil::ler("13/12/2026").unwrap();
        let orgao = OrgaoSelecionado {
            valor: "0".into(),
            sigla: "UFRJ".into(),
        };
        let resumo = ler_com_orgao(&html, (de, ate), Some(&orgao)).unwrap();
        assert_eq!(resumo.processos_gerados, 3);
        let det = ler_detalhamento(&html).unwrap();
        assert_eq!(det.processos_gerados.len(), 2);
        assert_eq!(det.processos_gerados[0].quantidade, 1);
        assert_eq!(det.processos_gerados[1].quantidade, 2);
        assert!(det.documentos_gerados.is_none());
        assert!(det.documentos_externos.is_none());
    }
}
