//! Projeção da lupa integral observada na UnB e em Goiás.
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::grupos_envio::Escopo;
use iesei::lupa_unidades::{self, Forma, Unidade};
use rusqlite::Connection;
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "unidade_selecionar_envio_processo";
pub(crate) const ACAO_BLOCO: &str = "unidade_selecionar_outras";
const TAMANHO_PAGINA_GO: usize = 50;

fn destino(acao: &str) -> String {
    format!(
        "controlador.php?acao={acao}&infra_sistema=100000100&infra_unidade_atual=7&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn oferecer(
    mut resposta: Resposta,
    banco: &Connection,
    escopo: Escopo<'_>,
    acao: &str,
) -> Resposta {
    let oferta = match lupa_unidades::forma(banco, escopo) {
        Ok(Some(Forma::UnB)) => {
            format!(
                "<a href='{}'>Selecionar unidades</a>",
                escapar(&destino(acao))
            )
        }
        Ok(Some(Forma::Go)) => {
            format!("<script>var urlLupaUnidades='{}';</script>", destino(acao))
        }
        _ => return resposta,
    };
    resposta.corpo = resposta
        .corpo
        .replacen("</form>", &format!("{oferta}</form>"), 1);
    resposta
}

pub(crate) fn responder(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    escopo: Escopo<'_>,
    acao: &str,
) -> Resposta {
    if metodo != "GET" && metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Ok(Some(lista)) = lupa_unidades::listar(banco, escopo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let orgaos: Vec<_> = lista
        .unidades
        .iter()
        .map(|unidade| unidade.orgao.as_str())
        .filter(|orgao| !orgao.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let consulta = if metodo == "GET" {
        Consulta::default()
    } else {
        let Some(consulta) = ler_consulta(corpo) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        consulta
    };
    let orgao = match consulta.orgao.as_str() {
        "" => None,
        codigo => {
            let Some(rotulo) = codigo.parse::<usize>().ok().and_then(|i| orgaos.get(i)) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            Some(*rotulo)
        }
    };
    let sigla = consulta.sigla.to_lowercase();
    let descricao = consulta.descricao.to_lowercase();
    let filtradas: Vec<_> = lista
        .unidades
        .iter()
        .filter(|unidade| {
            orgao.is_none_or(|orgao| unidade.orgao == orgao)
                && unidade.sigla.to_lowercase().contains(&sigla)
                && unidade.descricao.to_lowercase().contains(&descricao)
        })
        .collect();
    let total = filtradas.len();
    let tamanho = match lista.forma {
        Forma::UnB => total.max(1),
        Forma::Go => TAMANHO_PAGINA_GO,
    };
    let paginas = total.div_ceil(tamanho).max(1);
    if consulta.indice >= paginas {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let inicio = consulta.indice * tamanho;
    let fim = inicio.saturating_add(tamanho).min(total);
    let Some(unidades) = filtradas.get(inicio..fim) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    pagina(
        lista.forma,
        unidades,
        &orgaos,
        &consulta,
        total,
        paginas,
        acao,
    )
}

#[derive(Default)]
struct Consulta {
    orgao: String,
    sigla: String,
    descricao: String,
    indice: usize,
}

fn ler_consulta(corpo: &str) -> Option<Consulta> {
    let campos = pares(corpo)?;
    let indice = campo_unico(&campos, "hdnInfraPaginaAtual")?;
    let numero = indice.parse::<usize>().ok()?;
    let seletor = |nome| campo_unico(&campos, nome);
    let seletores_corretos = match campos.len() {
        4 => true,
        6 => {
            seletor("selInfraPaginacaoSuperior") == Some(indice)
                && seletor("selInfraPaginacaoInferior") == Some(indice)
        }
        _ => false,
    };
    if !seletores_corretos || indice != numero.to_string() {
        return None;
    }
    Some(Consulta {
        orgao: decodificar_formulario(seletor("selOrgaoUnidade")?)?,
        sigla: decodificar_formulario(seletor("txtSiglaUnidade")?)?,
        descricao: decodificar_formulario(seletor("txtDescricaoUnidade")?)?,
        indice: numero,
    })
}

fn seletor(html: &mut String, nome: &str, indice: usize, paginas: usize) {
    let _ = write!(html, "<select name='{nome}'>");
    for opcao in 0..paginas {
        let selecionada = if opcao == indice { " selected" } else { "" };
        let _ = write!(
            html,
            "<option value='{opcao}'{selecionada}>{}</option>",
            opcao + 1
        );
    }
    html.push_str("</select>");
}

fn pagina(
    forma: Forma,
    unidades: &[&Unidade],
    orgaos: &[&str],
    consulta: &Consulta,
    total: usize,
    paginas: usize,
    acao: &str,
) -> Resposta {
    let indice = consulta.indice;
    let registros = if total == 1 { "registro" } else { "registros" };
    let pesquisa = "<button id='btnPesquisar' type='submit'>Pesquisar</button>";
    let mut html = format!(
        "<html><body><form id='frmUnidadeLista' method='post' action='{}'>\
         <input type='hidden' name='hdnInfraPaginaAtual' value='{indice}'>\
         <select name='selOrgaoUnidade'><option value=''>Todos</option>",
        escapar(&destino(acao)),
    );
    for (codigo, rotulo) in orgaos.iter().enumerate() {
        let codigo = codigo.to_string();
        let selecionado = if consulta.orgao == codigo {
            " selected"
        } else {
            ""
        };
        let _ = write!(
            html,
            "<option value='{codigo}'{selecionado}>{}</option>",
            escapar(rotulo)
        );
    }
    let _ = write!(
        html,
        "</select><input name='txtSiglaUnidade' value='{}'>\
        <input name='txtDescricaoUnidade' value='{}'>{pesquisa}",
        escapar(&consulta.sigla),
        escapar(&consulta.descricao)
    );
    if paginas > 1 {
        seletor(&mut html, "selInfraPaginacaoSuperior", indice, paginas);
    }
    if total != 0 {
        let _ = write!(
            html,
            "<table class='infraTable'><caption>Lista de Unidades ({total} {registros}):</caption>\
         <tr><th></th><th>Sigla</th><th>Descrição</th><th>Órgão</th></tr>"
        );
        for unidade in unidades {
            let _ = write!(
                html,
                "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                escapar(&unidade.id),
                escapar(&unidade.sigla),
                escapar(&unidade.descricao),
                escapar(&unidade.orgao)
            );
        }
        html.push_str("</table>");
    }
    if paginas > 1 {
        seletor(&mut html, "selInfraPaginacaoInferior", indice, paginas);
    }
    if forma == Forma::Go {
        html.push_str(pesquisa);
    }
    if total == 0 {
        html.push_str("<p>Nenhum registro encontrado.</p>");
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}
