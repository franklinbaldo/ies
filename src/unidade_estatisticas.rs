//! Lê os totais do relatório de Estatísticas publicado pelo SEI.
use crate::legenda::ler_legenda;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioContado, EnvioHttps};
use anyhow::{Context, ensure};
use iesei::estatisticas_unidade::{
    ABERTOS, DOCUMENTOS, EXTERNOS, FECHADOS, GERADOS, Resumo, TEMPO, TRAMITADOS,
};

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn total(
    dom: &crate::tela_html::Documento,
    nome: &str,
    rotulo: &str,
) -> anyhow::Result<Option<String>> {
    let mut tabelas = dom.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|c| texto(c).trim_end_matches(':') == nome)
    });
    let Some(tabela) = tabelas.next() else {
        return Ok(None);
    };
    ensure!(tabelas.next().is_none(), "Tabela repetida ({nome})");
    let linha = tabela.elementos("tr").last().context("Tabela sem linhas")?;
    let celulas: Vec<_> = linha
        .filhos()
        .filter(|c| c.nome() == "td")
        .map(texto)
        .collect();
    let (Some(primeira), Some(ultima)) = (celulas.first(), celulas.last()) else {
        anyhow::bail!("Tabela sem células de total ({nome})");
    };
    ensure!(
        primeira == rotulo && celulas.len() >= 2 && !ultima.is_empty(),
        "Total publicado sem valor ({nome})"
    );
    Ok(Some(ultima.clone()))
}

pub(crate) fn ler(html: &HtmlServido, (de, ate): (DataCivil, DataCivil)) -> anyhow::Result<Resumo> {
    let dom = arvore(html);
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
    let quantidade = |nome| -> anyhow::Result<Option<i64>> {
        total(&dom, nome, "TOTAL:")?
            .map(|n| {
                let l = ler_legenda(&format!("{n} registros:"))?;
                Ok(i64::try_from(l.total)?)
            })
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

pub(crate) fn consultar(
    unidade_esperada: Option<&str>,
    json: bool,
    de: DataCivil,
    ate: DataCivil,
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
    let (unidade, _, tela) = crate::unidade_acervo::consultar_via(
        &sessao,
        unidade_esperada,
        (de, ate),
        &colheita,
        &mut envio,
    )?;
    let resumo = ler(&tela.html, (de, ate))?;
    if json {
        println!(
            "{}",
            serde_json::json!({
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
            })
        );
    } else {
        println!("{unidade} ({de} a {ate})");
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
    }
    Ok(())
}
