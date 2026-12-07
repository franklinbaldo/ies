//! Controle resumido R: HTML tipado e sem recuperação de conteúdo externo.
use crate::escapar;
use iesei::banco_cassettes::{ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::TabelaObservada;
use rusqlite::Connection;
use std::fmt::Write as _;

fn tabela_html(
    id: &str,
    tabela: &TabelaObservada<Linha>,
    observadas: &[Linha],
    criada: &impl Fn(&Linha) -> Option<bool>,
    checkbox: Option<&str>,
    destino: &mut String,
) -> Option<()> {
    if !tabela.pagina_verificavel() {
        return None;
    }
    // O parser do Controle precisa de um total publicado. Ausência não é zero.
    let total = tabela.total_declarado?;
    let mut legenda = format!("{total} registros");
    if let Some(faixa) = tabela.faixa_observada {
        write!(legenda, " - {} a {}", faixa.inicio(), faixa.fim()).ok()?;
    }
    write!(
        destino,
        "<table id='{id}' class='tabelaControle'><caption>{legenda}:</caption>"
    )
    .ok()?;
    for (ordem, linha) in tabela.linhas.iter().enumerate() {
        let classe = match (linha.visualizado, linha.sigiloso) {
            (true, false) => "processoVisualizado",
            (false, false) => "processoNaoVisualizado",
            (true, true) => "processoVisualizadoSigiloso",
            (false, true) => "processoNaoVisualizadoSigiloso",
        };
        let id_linha = escapar(&linha.id);
        write!(destino, "<tr id='P{id_linha}'>").ok()?;
        if let Some(prefixo) = checkbox {
            write!(
                destino,
                "<td><input type='checkbox' name='{prefixo}{}' value='{id_linha}'></td>",
                ordem + 1
            )
            .ok()?;
        }
        write!(destino, "<td><a class='{classe}'").ok()?;
        // Só uma linha observada ou uma identidade efetivamente criada
        // no SQLite autoriza o href sintético.
        if observadas
            .iter()
            .any(|observada| observada.id == linha.id && observada.numero == linha.numero)
            || criada(linha)?
        {
            write!(
                destino,
                " href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_controlar&amp;acao_retorno=procedimento_controlar&amp;id_procedimento={id_linha}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'",
                crate::protocolo_sintetico::INFRA_HASH
            )
            .ok()?;
        }
        write!(destino, ">{}</a></td></tr>", escapar(&linha.numero)).ok()?;
    }
    destino.push_str("</table>");
    Some(())
}

pub(crate) fn controle_html(
    controle: &ControleResumido,
    original: &ControleResumido,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<String> {
    let criada = |linha: &Linha| {
        iesei::criacao_processo::ler_criado(banco, instalacao, cenario, &linha.id)
            .ok()
            .map(|registro| registro.is_some_and(|r| r.nup == linha.numero))
    };
    // A pesquisa e o unico POST da leitura de documento, sem criar objeto.
    // Assinaturas aqui sao placeholders locais, nunca tokens de SEI.
    let formulario = format!(
        r#"<form id="frmProtocoloPesquisaRapida" method="post" action="controlador.php?acao=protocolo_pesquisa_rapida&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}"><input type="text" id="txtPesquisaRapida" name="txtPesquisaRapida" /><img src="svg/pesquisa_rapida.svg" onclick="document.getElementById('frmProtocoloPesquisaRapida').submit();" /></form>"#,
        crate::protocolo_sintetico::INFRA_HASH
    );
    // Link do menu para pesquisa documental, distinto da pesquisa rápida.
    let menu_pesquisa = format!(
        "<a link='protocolo_pesquisar' href='controlador.php?acao=protocolo_pesquisar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'>Pesquisa</a>",
        crate::protocolo_sintetico::INFRA_HASH
    );
    let mut html = format!(
        "<html><body>{formulario}{menu_pesquisa}<a id='lnkInfraUnidade'>{}</a><input id='hdnTipoVisualizacao' value='R'>",
        escapar(controle.unidade.as_str())
    );
    let inclusao = crate::documento_incluir::oferece(controle, banco, instalacao, cenario);
    if inclusao {
        html.push_str(&crate::documento_incluir::abrir_caixa());
    }
    tabela_html(
        "tblProcessosRecebidos",
        &controle.recebidos,
        &original.recebidos.linhas,
        &criada,
        inclusao.then_some(crate::documento_incluir::RECEBIDOS.0),
        &mut html,
    )?;
    tabela_html(
        "tblProcessosGerados",
        &controle.gerados,
        &original.gerados.linhas,
        &criada,
        inclusao.then_some(crate::documento_incluir::GERADOS.0),
        &mut html,
    )?;
    if inclusao {
        html.push_str("</form>");
    }
    html.push_str("</body></html>");
    Some(html)
}
