//! Lista e exclusão sintética de Reaberturas Programadas (`reabertura_programada_listar` e `excluir`).
use crate::processo_envio::{campo_unico, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::banco_cassettes;
use iesei::conclusoes::{self, ReaberturaProgramadaNaUnidade};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const LISTAR: &str = "reabertura_programada_listar";
pub(crate) const EXCLUIR: &str = "reabertura_programada_excluir";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const TAMANHO_PAGINA: usize = 50;

fn url_acao(acao: &str, extra: &str) -> String {
    format!("controlador.php?acao={acao}&{extra}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    banco_cassettes::ler(banco, instalacao, cenario)
        .ok()?
        .map(|c| c.unidade.as_str().to_owned())
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok && unidade(banco, instalacao, cenario).is_some() {
        let link = format!(
            "<a href='{}'>Reaberturas Programadas</a></body>",
            escapar(&url_acao(LISTAR, ""))
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &link, 1);
    }
    resposta
}

fn pedido_post(corpo: &str) -> Option<(usize, String, String)> {
    let campos = pares(corpo)?;
    if campo_unico(&campos, "txtPeriodoDe").unwrap_or_default() != ""
        || campo_unico(&campos, "txtPeriodoA").unwrap_or_default() != ""
    {
        return None;
    }
    let indice = campo_unico(&campos, "hdnInfraPaginaAtual")?.parse().ok()?;
    let agendadas = campo_unico(&campos, "hdnSinAgendadas")
        .unwrap_or("S")
        .to_owned();
    if !matches!(agendadas.as_str(), "S" | "N") {
        return None;
    }
    let protocolo = campo_unico(&campos, "txtProtocolo")
        .unwrap_or_default()
        .to_owned();
    Some((indice, agendadas, protocolo))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Some(sigla) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match (parametro_unico(alvo, "acao"), metodo) {
        (Some(LISTAR), "GET") => responder_lista(banco, instalacao, cenario, &sigla, 0, "S", ""),
        (Some(LISTAR), "POST") => match pedido_post(corpo) {
            Some((indice, agendadas, protocolo)) => responder_lista(
                banco, instalacao, cenario, &sigla, indice, &agendadas, &protocolo,
            ),
            None => Resposta::nova(Estado::RequisicaoInvalida),
        },
        (Some(EXCLUIR), "POST") => responder_excluir(corpo, banco, instalacao, cenario, &sigla),
        (Some(LISTAR | EXCLUIR), _) => Resposta::nova(Estado::MetodoNaoPermitido),
        _ => Resposta::nova(Estado::NaoEncontrado),
    }
}

fn responder_excluir(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Resposta {
    let Some(campos) = pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(id) = campo_unico(&campos, "hdnInfraItemId")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match conclusoes::excluir_reabertura(banco, instalacao, cenario, id, unidade) {
        Ok(true) => Resposta::redirecionar(url_acao(LISTAR, &format!("acao_origem={EXCLUIR}&"))),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn responder_lista(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    indice: usize,
    agendadas: &str,
    protocolo: &str,
) -> Resposta {
    let Ok(mut linhas) =
        conclusoes::listar_reaberturas_unidade(banco, instalacao, cenario, unidade)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if agendadas == "N" {
        linhas.clear();
    } else if !protocolo.is_empty() {
        linhas.retain(|r| r.nup == protocolo);
    }
    if indice >= linhas.len().div_ceil(TAMANHO_PAGINA).max(1) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    Resposta::html(renderizar(unidade, &linhas, indice, agendadas))
}

fn renderizar(
    unidade: &str,
    linhas: &[ReaberturaProgramadaNaUnidade],
    indice: usize,
    agendadas: &str,
) -> String {
    let total = linhas.len();
    let inicio = indice * TAMANHO_PAGINA;
    let fim = (inicio + TAMANHO_PAGINA).min(total);
    let tamanho = fim - inicio;
    let acao_lista = escapar(&url_acao(LISTAR, &format!("acao_origem={LISTAR}&")));
    let acao_excluir = url_acao(EXCLUIR, &format!("acao_origem={LISTAR}&"));
    let oposto = if agendadas == "N" { "S" } else { "N" };
    let rotulo_filtro = if agendadas == "N" {
        "Ver agendadas"
    } else {
        "Ver processadas"
    };
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <form id='frmReaberturaProgramadaLista' method='post' action='{acao_lista}'>\
         <input type='text' id='txtPeriodoDe' name='txtPeriodoDe' value=''>\
         <input type='text' id='txtPeriodoA' name='txtPeriodoA' value=''>\
         <input type='text' id='txtProtocolo' name='txtProtocolo' value=''>\
         <a id='ancFiltro' href='#' onclick=\"filtrarReaberturas('{oposto}')\">{rotulo_filtro}</a>",
        escapar(unidade)
    );
    html.push_str("<div id='divInfraAreaTabela'>");
    if total > 0 {
        let contagem = match total {
            1 => "1 registro".to_owned(),
            2..=TAMANHO_PAGINA => format!("{total} registros"),
            _ => format!("{total} registros - {} a {fim}", inicio + 1),
        };
        let titulo_tabela = if agendadas == "N" {
            "Tabela de Reaberturas Programadas Processadas."
        } else {
            "Tabela de Reaberturas Programadas Agendadas."
        };
        let titulo_legenda = if agendadas == "N" {
            "Lista de Reaberturas Programadas Processadas"
        } else {
            "Lista de Reaberturas Programadas Agendadas"
        };
        write!(
            html,
            "<table summary='{titulo_tabela}'><caption class='infraCaption'>{titulo_legenda} ({contagem}):</caption>\
             <tr><th></th><th>Processo</th><th>Tipo</th><th>Data Programada</th><th>Usuário</th><th>Ações</th></tr>"
        )
        .expect("formatação String");
        for linha in &linhas[inicio..fim] {
            let id = escapar(&linha.id_procedimento);
            let nup = escapar(&linha.nup);
            let tipo = escapar(&linha.tipo);
            let data = escapar(&linha.data_programada);
            let href_proc = escapar(&url_acao(
                "procedimento_trabalhar",
                &format!("acao_origem={LISTAR}&id_procedimento={id}&"),
            ));
            write!(
                html,
                "<tr><td><input class='infraCheckbox' type='checkbox' value='{id}'></td>\
                 <td data-label='Processo'><a href='{href_proc}'>{nup}</a></td>\
                 <td data-label='Tipo'>{tipo}</td>\
                 <td data-label='Data Programada'>{data}</td>\
                 <td data-label='Usuário'><a class='ancoraSigla'>{}</a></td>\
                 <td data-label='Ações'><a href='#ID-{id}' onclick=\"acaoExcluir('{id}','{nup}','{data}');\">Excluir</a></td></tr>",
                escapar(unidade)
            )
            .expect("formatação String");
        }
        html.push_str("</table>");
    } else {
        html.push_str(
            "<label class='infraLabelTabelaNenhumRegistro'>Nenhum registro encontrado.</label>",
        );
    }
    html.push_str("</div>");
    write!(
        html,
        "<input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>\
         <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'>\
         <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>\
         <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>\
         <input type='hidden' id='hdnSinAgendadas' name='hdnSinAgendadas' value='{agendadas}'>"
    )
    .expect("formatação String");
    if indice > 0 {
        html.push_str(r#"<a id='lnkInfraPaginaAnteriorSuperior' onclick="infraAcaoPaginar('-',0,'Infra', null);">Anterior</a>"#);
    }
    if fim < total {
        html.push_str(r#"<a id='lnkInfraProximaPaginaSuperior' onclick="infraAcaoPaginar('+',0,'Infra', null);">Próxima</a>"#);
    }
    write!(
        html,
        "</form><script>function acaoExcluir(id,processo,data){{\
         document.getElementById('hdnInfraItemId').value=id;\
         document.getElementById('frmReaberturaProgramadaLista').action='{acao_excluir}';\
         document.getElementById('frmReaberturaProgramadaLista').submit();\
         }}</script></body></html>"
    )
    .expect("formatação String");
    html
}
