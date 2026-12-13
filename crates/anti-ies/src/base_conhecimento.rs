use crate::processo_envio::decodificar_formulario;
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::base_conhecimento::{self, Consulta};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const PESQUISAR: &str = "base_conhecimento_pesquisar";
pub(crate) const VISUALIZAR: &str = "base_conhecimento_visualizar";
const CONTEXTO: &str = "&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001";

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && base_conhecimento::ler(banco, instalacao, cenario).is_ok_and(|b| b.is_some())
    {
        let link = format!(
            "<a link='{PESQUISAR}' href='controlador.php?acao={PESQUISAR}{CONTEXTO}&amp;infra_hash={INFRA_HASH}'>Base de Conhecimento</a>"
        );
        resposta.corpo = resposta
            .corpo
            .replacen("</body>", &format!("{link}</body>"), 1);
    }
    resposta
}

fn formulario(unidade: &str, resultados: &str, inicio: u32) -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <form id='frmPesquisaBaseConhecimento' method='post' \
         action='controlador.php?acao={PESQUISAR}&amp;acao_origem={PESQUISAR}{CONTEXTO}&amp;infra_hash={INFRA_HASH}'>\
         <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
         <label for='txtPesquisa'>Palavras-chave:</label><input id='txtPesquisa' type='text' name='q' maxlength='250'>\
         <input type='hidden' name='partialfields' value=''>\
         <div id='conteudo'>{resultados}</div>\
         <input type='hidden' name='hdnInicio' value='{inicio}'>\
         <button type='submit' id='btnPesquisar'>Pesquisar</button></form></body></html>",
        escapar(unidade),
    )
}

fn resultados(consulta: &Consulta, inicio: u32) -> Option<String> {
    if consulta.total == 0 {
        return (inicio == 0).then(|| "Nenhum resultado encontrado".to_owned());
    }
    let inicio_idx = inicio as usize;
    let total_itens = consulta.resultados.len();
    if inicio_idx >= total_itens {
        return None;
    }
    let fim_idx = (inicio_idx + 10).min(total_itens);
    let barra = if consulta.total > 10 && inicio == 0 {
        format!("Exibindo 1 - {} de {}", fim_idx, consulta.total)
    } else {
        format!("{} resultados", consulta.total)
    };
    let mut html =
        format!("<div class='pesquisaBarraD'>{barra}</div><table class='pesquisaResultado'>",);
    for artigo in &consulta.resultados[inicio_idx..fim_idx] {
        let _ = write!(
            html,
            "<tr class='pesquisaTituloRegistro'><td class='pesquisaTituloEsquerda'>\
            <a href='controlador.php?acao={VISUALIZAR}&amp;id_base_conhecimento={}{CONTEXTO}&amp;infra_hash={INFRA_HASH}'>{}</a></td></tr>",
            artigo.id,
            escapar(&artigo.titulo)
        );
    }
    html.push_str("</table>");
    if consulta.total > 10 {
        let total_paginas = (consulta.total as usize).div_ceil(10);
        let pagina_atual = (inicio_idx / 10) + 1;
        html.push_str("<div class=\"pesquisaPaginacao\">");
        if pagina_atual > 1 {
            let ant = (pagina_atual - 2) * 10;
            let _ = write!(html, "<a href=\"javascript:navegar('{ant}')\">Anterior</a>");
        }
        for p in 1..=total_paginas {
            if p == pagina_atual {
                let _ = write!(html, "<div class=\"pesquisaPaginaSelecionada\">{p}</div>");
            } else {
                let off = (p - 1) * 10;
                let _ = write!(html, "<a href=\"javascript:navegar('{off}')\">{p}</a>");
            }
        }
        if pagina_atual < total_paginas {
            let prox = pagina_atual * 10;
            let _ = write!(html, "<a href=\"javascript:navegar('{prox}')\">Próxima</a>");
        }
        html.push_str("</div>");
    }
    Some(html)
}

fn post_do_formulario(corpo: &str) -> Option<(String, u32)> {
    let campos: Vec<_> = corpo.split('&').collect();
    let ["hdnInfraTipoPagina=1", termo, "partialfields=", inicio] = campos.as_slice() else {
        return None;
    };
    let termo = decodificar_formulario(termo.strip_prefix("q=")?)?;
    let inicio = inicio.strip_prefix("hdnInicio=")?.parse::<u32>().ok()?;
    Some((termo, inicio))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Ok(Some(base)) = base_conhecimento::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match (parametro_unico(alvo, "acao"), metodo) {
        (Some(PESQUISAR), "GET") => Resposta::html(formulario(&base.unidade, "", 0)),
        (Some(PESQUISAR), "POST") => {
            let Some((termo, inicio)) = post_do_formulario(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Some(consulta) = base.consultas.iter().find(|c| c.termo == termo) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let Some(html) = resultados(consulta, inicio) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            Resposta::html(formulario(&base.unidade, &html, inicio))
        }
        (Some(VISUALIZAR), "GET") => {
            let Some(id) =
                parametro_unico(alvo, "id_base_conhecimento").and_then(|id| id.parse::<u64>().ok())
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let texto = base
                .consultas
                .iter()
                .flat_map(|c| &c.resultados)
                .filter(|a| a.id == id)
                .find_map(|a| a.texto.as_deref());
            texto.map_or_else(
                || Resposta::nova(Estado::DadosInsuficientes),
                |texto| {
                    Resposta::html(format!(
                        "<html><body><p>{}</p></body></html>",
                        escapar(texto)
                    ))
                },
            )
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
