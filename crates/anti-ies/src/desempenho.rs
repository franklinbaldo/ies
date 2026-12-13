//! Consulta de desempenho com suporte a filtros (órgão/tipos), autocompletar e detalhamento paginado.
use crate::documentos::campo_formulario_unico;
use crate::processo_envio::decodificar_formulario;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::desempenho::{self, ItemComDetalhe, Orgao, Periodo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "gerar_estatisticas_desempenho_processos";
pub(crate) const DETALHAR: &str = "estatisticas_detalhar_desempenho";
pub(crate) const AJAX_TIPO: &str = "tipo_procedimento_auto_completar";
const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;
const DETALHE_POR_PAGINA: usize = 50;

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

fn opcoes_orgao_html(html: &mut String, orgaos: &[Orgao], orgao_sel: &str, selecionado: bool) {
    if orgaos.is_empty() {
        let sel = if orgao_sel.is_empty() {
            " selected"
        } else {
            ""
        };
        let _ = write!(html, "<option value='null'{sel}></option>");
        return;
    }
    html.push_str("<option value='null'>&nbsp;</option>");
    let todos_sel = if selecionado && orgao_sel.is_empty() {
        " selected=\"selected\""
    } else {
        ""
    };
    let _ = write!(html, "<option value=''{todos_sel}>Todos</option>");
    for org in orgaos {
        let mark = if selecionado && orgao_sel == org.valor {
            " selected=\"selected\""
        } else {
            ""
        };
        let _ = write!(
            html,
            "<option value='{}'{mark}>{}</option>",
            escapar(&org.valor),
            escapar(&org.sigla)
        );
    }
}

fn pagina(
    unidade: &str,
    periodo: Periodo<'_>,
    orgaos: &[Orgao],
    orgao_sel: &str,
    tipos_hdn: &str,
    itens: Option<Vec<ItemComDetalhe>>,
) -> Resposta {
    let unidade = escapar(unidade);
    let (de, ate) = (escapar(periodo.de), escapar(periodo.ate));
    let marcado = if periodo.concluidos { " checked" } else { "" };
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{unidade}</a>
        <script>objAutoCompletarTipoProcedimento = new infraAjaxAutoCompletar('hdnIdTipoProcedimento', 'txtTipoProcedimento', 'controlador_ajax.php?acao_ajax={AJAX_TIPO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}');</script>
        <form id='frmEstatisticasDesempenho' method='post'
              action='controlador.php?acao={ACAO}&amp;acao_origem={ACAO}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>
        <input type='hidden' name='hdnInfraTipoPagina' value='1'>
        <button type='submit' name='sbmPesquisar' value='Pesquisar'>Pesquisar</button>
        <select id='selOrgao' name='selOrgao'>",
    );
    opcoes_orgao_html(&mut html, orgaos, orgao_sel, itens.is_some());
    let _ = write!(
        html,
        "</select>
        <input type='text' name='txtTipoProcedimento'>
        <input type='hidden' name='hdnIdTipoProcedimento' value=''>
        <input type='hidden' id='hdnTiposProcedimento' name='hdnTiposProcedimento' value='{}'>
        <input type='text' id='txtPeriodoDe' name='txtPeriodoDe' value='{de}'>
        <input type='text' id='txtPeriodoA' name='txtPeriodoA' value='{ate}'>
        <input type='checkbox' id='chkSinConcluidos' name='chkSinConcluidos'{marcado}>
        <input type='hidden' name='hdnInfraSelecoes' value='Infra'>",
        escapar(tipos_hdn),
    );
    if let Some(itens) = itens {
        html.push_str("<table summary='Tabela de Desempenho de processos no período'>");
        html.push_str("<tr><th>Tipo</th><th>Quantidade</th><th>Tempo Médio</th></tr>");
        for item in itens {
            let link_detalhe = item
                .id_estatisticas
                .as_deref()
                .zip(item.id_tipo_procedimento.as_deref())
                .map(|(id_est, id_tp)| {
                    format!(
                        "controlador.php?acao={DETALHAR}&amp;acao_origem={ACAO}&amp;id_estatisticas={}&amp;tabela_estatisticas=8&amp;id_tipo_procedimento={}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}",
                        escapar(id_est),
                        escapar(id_tp)
                    )
                });
            match link_detalhe {
                Some(url) => {
                    write!(
                        html,
                        "<tr><td>{}</td><td><a href='javascript:void(0);' onclick=\"abrirDetalhe('{url}');\">{}</a></td><td><a href='javascript:void(0);' onclick=\"abrirDetalhe('{url}');\">{}</a></td></tr>",
                        escapar(&item.tipo),
                        item.quantidade,
                        escapar(&item.tempo_medio),
                    )
                    .expect("formatação String");
                }
                None => {
                    write!(
                        html,
                        "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                        escapar(&item.tipo),
                        item.quantidade,
                        escapar(&item.tempo_medio)
                    )
                    .expect("formatação String");
                }
            }
        }
        html.push_str("</table>");
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}

struct CriteriosPost {
    de: String,
    ate: String,
    concluidos: bool,
    orgao: String,
    tipos_hdn: String,
}

fn campo_decodificado(corpo: &str, nome: &str) -> Option<String> {
    let bruto = campo_formulario_unico(corpo, nome)?;
    decodificar_formulario(&bruto)
}

fn criterios(corpo: &str) -> Option<CriteriosPost> {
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
        ("txtTipoProcedimento", ""),
        ("hdnIdTipoProcedimento", ""),
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraSelecoes", "Infra"),
    ];
    if corpo.split('&').count() != esperados.len() + 4 + usize::from(concluidos)
        || !esperados
            .iter()
            .all(|(nome, valor)| campo_formulario_unico(corpo, nome).as_deref() == Some(*valor))
    {
        return None;
    }
    Some(CriteriosPost {
        de: campo_decodificado(corpo, "txtPeriodoDe")?,
        ate: campo_decodificado(corpo, "txtPeriodoA")?,
        concluidos,
        orgao: campo_decodificado(corpo, "selOrgao")?,
        tipos_hdn: campo_decodificado(corpo, "hdnTiposProcedimento")?,
    })
}

fn responder_ajax_tipo(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(termo) = campo_decodificado(corpo, "palavras_pesquisa") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(itens) = desempenho::buscar_tipos_catalogo(banco, instalacao, cenario, &termo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><itens>");
    for item in itens {
        let _ = write!(
            xml,
            "<item id=\"{}\" descricao=\"{}\"></item>",
            escapar(&item.id_tipo),
            escapar(&item.descricao)
        );
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

fn seletor_infra(html: &mut String, nome: &str, indice: usize, paginas: usize) {
    let _ = write!(
        html,
        "<select id='{nome}' name='{nome}' onchange=\"infraAcaoPaginar('=',this.value,'Infra',null);\">"
    );
    for p in 0..paginas {
        let sel = if p == indice { " selected" } else { "" };
        let _ = write!(html, "<option value='{p}'{sel}>{}</option>", p + 1);
    }
    html.push_str("</select>");
}

fn pagina_detalhe(
    unidade: &str,
    id_est: &str,
    id_tp: &str,
    linhas: &[desempenho::LinhaDetalhe],
    indice: usize,
) -> Resposta {
    let total = linhas.len();
    let paginas = total.div_ceil(DETALHE_POR_PAGINA);
    if indice >= paginas {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let ini = indice * DETALHE_POR_PAGINA;
    let fim = (ini + DETALHE_POR_PAGINA).min(total);
    let action = format!(
        "controlador.php?acao={DETALHAR}&amp;acao_origem={DETALHAR}&amp;id_estatisticas={}&amp;tabela_estatisticas=8&amp;id_tipo_procedimento={}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}",
        escapar(id_est),
        escapar(id_tp)
    );
    let caption = if total == 1 {
        "Lista de Registros de Detalhamento (1 registro):".to_owned()
    } else {
        format!(
            "Lista de Registros de Detalhamento ({total} registros - {} a {fim}):",
            ini + 1
        )
    };
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>
        <form id='frmEstatisticasDesempenhoDetalhe' method='post' action='{action}'>
        <input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='2'>
        <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>",
        escapar(unidade)
    );
    if paginas > 1 {
        if indice > 0 {
            html.push_str("<a id='lnkInfraPaginaAnteriorSuperior' onclick=\"infraAcaoPaginar('-',0,'Infra',null);\">Anterior</a>");
        }
        seletor_infra(&mut html, "selInfraPaginacaoSuperior", indice, paginas);
        if indice + 1 < paginas {
            html.push_str("<a id='lnkInfraProximaPaginaSuperior' onclick=\"infraAcaoPaginar('+',0,'Infra',null);\">Próxima</a>");
        }
    }
    let _ = write!(
        html,
        "<table summary='Tabela de Registros de Detalhamento'><caption>{caption}</caption>\
         <tr><th></th><th>Processo</th><th>Abertura</th><th>Conclusão</th><th>Tempo</th></tr>"
    );
    for (idx, linha) in linhas[ini..fim].iter().enumerate() {
        let _ = write!(
            html,
            "<tr class='infraTrClara'>\
             <td><input type='checkbox' id='chkInfraItem{idx}' value='{}'></td>\
             <td><a href='controlador.php?acao=procedimento_trabalhar&amp;id_procedimento={}'>{}</a></td>\
             <td>{}</td><td>{}</td><td>{}</td></tr>",
            escapar(id_est),
            escapar(&linha.id_procedimento),
            escapar(&linha.processo),
            escapar(&linha.abertura),
            escapar(&linha.conclusao),
            escapar(&linha.tempo)
        );
    }
    html.push_str("</table>");
    if paginas > 1 {
        seletor_infra(&mut html, "selInfraPaginacaoInferior", indice, paginas);
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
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
    if parametro_unico(alvo, "acao_ajax") == Some(AJAX_TIPO) {
        return responder_ajax_tipo(metodo, corpo, banco, instalacao, cenario);
    }
    let Some(unidade) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if parametro_unico(alvo, "acao") == Some(DETALHAR) {
        let (Some(id_est), Some(id_tp)) = (
            parametro_unico(alvo, "id_estatisticas"),
            parametro_unico(alvo, "id_tipo_procedimento"),
        ) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let Ok(Some(linhas)) = desempenho::ler_detalhes(banco, instalacao, cenario, id_est, id_tp)
        else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        let indice = match metodo {
            "GET" => 0,
            "POST" => {
                let Some(idx) = campo_formulario_unico(corpo, "hdnInfraPaginaAtual")
                    .and_then(|v| v.parse::<usize>().ok())
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                idx
            }
            _ => return Resposta::nova(Estado::MetodoNaoPermitido),
        };
        return pagina_detalhe(&unidade, id_est, id_tp, &linhas, indice);
    }
    let orgaos = desempenho::ler_orgaos(banco, instalacao, cenario, &unidade).unwrap_or_default();
    match metodo {
        "GET" => pagina(
            &unidade,
            Periodo {
                de: "",
                ate: "",
                concluidos: false,
            },
            &orgaos,
            "",
            "",
            None,
        ),
        "POST" => {
            let Some(crit) = criterios(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let periodo = Periodo {
                de: &crit.de,
                ate: &crit.ate,
                concluidos: crit.concluidos,
            };
            if !periodo.valido() || parametro_unico(alvo, "acao_origem") != Some(ACAO) {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            if let Ok(Some(itens)) = desempenho::ler_filtrado(
                banco,
                instalacao,
                cenario,
                &unidade,
                periodo,
                &crit.orgao,
                &crit.tipos_hdn,
            ) {
                return pagina(
                    &unidade,
                    periodo,
                    &orgaos,
                    &crit.orgao,
                    &crit.tipos_hdn,
                    Some(itens),
                );
            }
            if crit.orgao.is_empty()
                && crit.tipos_hdn.is_empty()
                && let Ok(Some(itens)) =
                    desempenho::ler(banco, instalacao, cenario, &unidade, periodo)
            {
                let itens = itens
                    .into_iter()
                    .map(|i| ItemComDetalhe {
                        tipo: i.tipo,
                        quantidade: i.quantidade,
                        tempo_medio: i.tempo_medio,
                        id_estatisticas: None,
                        id_tipo_procedimento: None,
                    })
                    .collect();
                return pagina(&unidade, periodo, &orgaos, "", "", Some(itens));
            }
            Resposta::nova(Estado::DadosInsuficientes)
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
