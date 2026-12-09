//! Consulta de desempenho limitada aos resultados registrados na bancada.
use crate::documentos::campo_formulario_unico;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::desempenho::{self, Item, Periodo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "gerar_estatisticas_desempenho_processos";
const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    let controle = iesei::banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    let unidade = controle.unidade.as_str();
    desempenho::disponivel(banco, instalacao, cenario, unidade)
        .ok()?
        .then(|| unidade.to_owned())
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok && unidade(banco, instalacao, cenario).is_some() {
        let link = format!(
            "<a href='controlador.php?acao={ACAO}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>Desempenho de Processos</a>"
        );
        resposta.corpo = resposta
            .corpo
            .replacen("</body>", &format!("{link}</body>"), 1);
    }
    resposta
}

fn pagina(unidade: &str, periodo: Periodo<'_>, itens: Option<Vec<Item>>) -> Resposta {
    let unidade = escapar(unidade);
    let (de, ate) = (escapar(periodo.de), escapar(periodo.ate));
    let marcado = if periodo.concluidos { " checked" } else { "" };
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{unidade}</a>
        <form id='frmEstatisticasDesempenho' method='post'
              action='controlador.php?acao={ACAO}&amp;acao_origem={ACAO}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>
        <input type='hidden' name='hdnInfraTipoPagina' value='1'>
        <button type='submit' name='sbmPesquisar' value='Pesquisar'>Pesquisar</button>
        <select name='selOrgao'><option value='null' selected></option></select>
        <input type='text' name='txtTipoProcedimento'>
        <input type='hidden' name='hdnIdTipoProcedimento' value=''>
        <input type='hidden' name='hdnTiposProcedimento' value=''>
        <input type='text' id='txtPeriodoDe' name='txtPeriodoDe' value='{de}'>
        <input type='text' id='txtPeriodoA' name='txtPeriodoA' value='{ate}'>
        <input type='checkbox' id='chkSinConcluidos' name='chkSinConcluidos'{marcado}>
        <input type='hidden' name='hdnInfraSelecoes' value='Infra'>"
    );
    if let Some(itens) = itens {
        html.push_str("<table summary='Tabela de Desempenho de processos no período'>");
        html.push_str("<tr><th>Tipo</th><th>Quantidade</th><th>Tempo Médio</th></tr>");
        for item in itens {
            write!(
                html,
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                escapar(&item.tipo),
                item.quantidade,
                escapar(&item.tempo_medio)
            )
            .expect("formatação String");
        }
        html.push_str("</table>");
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}

fn criterios(corpo: &str) -> Option<(String, String, bool)> {
    let concluidos = match corpo
        .split('&')
        .filter(|parte| {
            parte
                .split_once('=')
                .is_some_and(|(nome, _)| nome == "chkSinConcluidos")
        })
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => false,
        ["chkSinConcluidos=on"] => true,
        _ => return None,
    };
    let esperados = [
        ("sbmPesquisar", "Pesquisar"),
        ("selOrgao", ""),
        ("txtTipoProcedimento", ""),
        ("hdnIdTipoProcedimento", ""),
        ("hdnTiposProcedimento", ""),
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraSelecoes", "Infra"),
    ];
    if corpo.split('&').count() != esperados.len() + 2 + usize::from(concluidos)
        || !esperados
            .iter()
            .all(|(nome, valor)| campo_formulario_unico(corpo, nome).as_deref() == Some(*valor))
    {
        return None;
    }
    Some((
        campo_formulario_unico(corpo, "txtPeriodoDe")?,
        campo_formulario_unico(corpo, "txtPeriodoA")?,
        concluidos,
    ))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_hash") != Some(HASH) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(unidade) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match metodo {
        "GET" => pagina(
            &unidade,
            Periodo {
                de: "",
                ate: "",
                concluidos: false,
            },
            None,
        ),
        "POST" => {
            let Some((de, ate, concluidos)) = criterios(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let periodo = Periodo {
                de: &de,
                ate: &ate,
                concluidos,
            };
            if !periodo.valido() || parametro_unico(alvo, "acao_origem") != Some(ACAO) {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            match desempenho::ler(banco, instalacao, cenario, &unidade, periodo) {
                Ok(Some(itens)) => pagina(&unidade, periodo, Some(itens)),
                _ => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
