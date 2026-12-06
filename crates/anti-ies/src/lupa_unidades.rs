//! Projeção da lupa integral observada na UnB e em Goiás.
use crate::processo_envio::{campo_unico, pares};
use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::grupos_envio::Escopo;
use iesei::lupa_unidades::{self, Forma, Unidade};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "unidade_selecionar_envio_processo";
const TAMANHO_PAGINA_GO: usize = 50;

fn destino() -> String {
    format!("controlador.php?acao={ACAO}&infra_hash={INFRA_HASH}")
}

pub(crate) fn oferecer(mut resposta: Resposta, banco: &Connection, escopo: Escopo<'_>) -> Resposta {
    let oferta = match lupa_unidades::forma(banco, escopo) {
        Ok(Some(Forma::UnB)) => {
            format!("<a href='{}'>Selecionar unidades</a>", escapar(&destino()))
        }
        Ok(Some(Forma::Go)) => {
            format!("<script>var urlLupaUnidades='{}';</script>", destino())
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
) -> Resposta {
    if metodo != "GET" && metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Ok(Some(lista)) = lupa_unidades::listar(banco, escopo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let total = lista.unidades.len();
    let tamanho = match lista.forma {
        Forma::UnB => total.max(1),
        Forma::Go => TAMANHO_PAGINA_GO,
    };
    let paginas = total.div_ceil(tamanho).max(1);
    let indice = if metodo == "GET" {
        0
    } else {
        let Some(indice) = consulta_integral(corpo, paginas) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        indice
    };
    let inicio = indice * tamanho;
    let fim = inicio.saturating_add(tamanho).min(total);
    pagina(
        lista.forma,
        &lista.unidades[inicio..fim],
        total,
        indice,
        paginas,
    )
}

fn consulta_integral(corpo: &str, paginas: usize) -> Option<usize> {
    let campos = pares(corpo)?;
    let indice = campo_unico(&campos, "hdnInfraPaginaAtual")?;
    let numero = indice.parse::<usize>().ok()?;
    let mut esperados = vec![
        ("selOrgaoUnidade", ""),
        ("txtSiglaUnidade", ""),
        ("txtDescricaoUnidade", ""),
        ("hdnInfraPaginaAtual", indice),
    ];
    if paginas > 1 {
        esperados.extend([
            ("selInfraPaginacaoSuperior", indice),
            ("selInfraPaginacaoInferior", indice),
        ]);
    }
    (numero < paginas
        && indice == numero.to_string()
        && campos.len() == esperados.len()
        && esperados
            .into_iter()
            .all(|(nome, valor)| campo_unico(&campos, nome) == Some(valor)))
    .then_some(numero)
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
    unidades: &[Unidade],
    total: usize,
    indice: usize,
    paginas: usize,
) -> Resposta {
    let registros = if total == 1 { "registro" } else { "registros" };
    let pesquisa = "<button id='btnPesquisar' type='submit'>Pesquisar</button>";
    let mut html = format!(
        "<html><body><form id='frmUnidadeLista' method='post' action='{}'>\
         <input type='hidden' name='hdnInfraPaginaAtual' value='{indice}'>\
         <select name='selOrgaoUnidade'><option value=''>Todos</option></select>\
         <input name='txtSiglaUnidade' value=''><input name='txtDescricaoUnidade' value=''>\
         {pesquisa}",
        escapar(&destino())
    );
    if paginas > 1 {
        seletor(&mut html, "selInfraPaginacaoSuperior", indice, paginas);
    }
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
    if paginas > 1 {
        seletor(&mut html, "selInfraPaginacaoInferior", indice, paginas);
    }
    if forma == Forma::Go {
        html.push_str(pesquisa);
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}
