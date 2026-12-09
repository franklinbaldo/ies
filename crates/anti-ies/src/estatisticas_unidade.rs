//! Consulta agregada derivada do modelo da bancada, sem acesso ao SEI.
use crate::{Estado, Resposta, documentos::campo_formulario_unico, escapar};
use iesei::banco_cassettes;
use iesei::estatisticas_unidade::{
    self, ABERTOS, DOCUMENTOS, EXTERNOS, FECHADOS, GERADOS, Resumo, TEMPO, TRAMITADOS,
};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const ACAO: &str = "gerar_estatisticas_unidade";

fn endereco() -> String {
    format!(
        "controlador.php?acao={ACAO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH,
    )
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && let Ok(Some(controle)) = banco_cassettes::ler(banco, instalacao, cenario)
        && matches!(
            estatisticas_unidade::tem_observacao(
                banco,
                instalacao,
                cenario,
                controle.unidade.as_str()
            ),
            Ok(true)
        )
    {
        let link = escapar(&endereco());
        let menu = format!("<a href='{link}'>Estatísticas</a></body>");
        resposta.corpo = resposta.corpo.replacen("</body>", &menu, 1);
    }
    resposta
}

fn tela(unidade: &str, de: &str, ate: &str, resumo: Option<&Resumo>) -> Resposta {
    let mut html = format!(
        r#"<html><body><a id="lnkInfraUnidade">{}</a>
<form id="frmEstatisticas" method="post" action="{}">
<select name="selOrgao"><option value="" selected>Todos</option></select>
<input name="txtPeriodoDe" value="{}">
<input name="txtPeriodoA" value="{}">
<input type="submit" name="sbmPesquisar" value="Pesquisar">
</form>"#,
        escapar(unidade),
        escapar(&endereco()),
        escapar(de),
        escapar(ate),
    );
    if let Some(r) = resumo {
        let tabela = |html: &mut String, titulo: &str, rotulo: &str, valor: &str| {
            write!(
                html,
                "<table><caption>{titulo}:</caption><tr class='totalEstatisticas'><td>{rotulo}</td><td>{valor}</td></tr></table>",
            ).expect("formatação de String");
        };
        for (titulo, total) in [
            (GERADOS, Some(r.processos_gerados)),
            (TRAMITADOS, Some(r.processos_com_tramitacao)),
            (FECHADOS, Some(r.andamentos_fechados)),
            (ABERTOS, Some(r.andamentos_abertos)),
            (DOCUMENTOS, r.documentos_gerados),
            (EXTERNOS, r.documentos_externos),
        ] {
            if let Some(total) = total {
                tabela(&mut html, titulo, "TOTAL:", &total.to_string());
            }
        }
        tabela(
            &mut html,
            TEMPO,
            "GERAL:",
            &escapar(&r.tempo_medio_de_tramitacao),
        );
    }
    html.push_str("</body></html>");
    Resposta::html(html)
}

pub(crate) fn responder(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Ok(Some(controle)) = banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = controle.unidade.as_str();
    match metodo {
        "GET" => match estatisticas_unidade::tem_observacao(banco, instalacao, cenario, unidade) {
            Ok(true) => tela(unidade, "", "", None),
            Ok(false) => Resposta::nova(Estado::NaoEncontrado),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        },
        "POST" => {
            let campo = |nome| campo_formulario_unico(corpo, nome);
            let (Some(de), Some(ate), Some(orgao), Some(botao)) = (
                campo("txtPeriodoDe"),
                campo("txtPeriodoA"),
                campo("selOrgao"),
                campo("sbmPesquisar"),
            ) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if !orgao.is_empty() || botao != "Pesquisar" {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            match estatisticas_unidade::ler(banco, instalacao, cenario, unidade, (&de, &ate)) {
                Ok(Some(r)) => tela(unidade, &de, &ate, Some(&r)),
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
