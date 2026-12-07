//! A lista e seu paginador compartilham a rota do menu de grupos.
use super::{Estado, HASH, Resposta, escapar};
use crate::processo_envio::{campo_unico, pares};
use iesei::acompanhamentos::{self, AcompanhamentoNaUnidade};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const TAMANHO_PAGINA: usize = 50;

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .ok()?
        .map(|controle| controle.unidade.as_str().to_owned())
}

pub(super) fn publicada(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> bool {
    unidade(banco, instalacao, cenario).is_some_and(|sigla| {
        matches!(
            acompanhamentos::unidade_observada(banco, instalacao, cenario, &sigla),
            Ok(true)
        )
    })
}

fn indice_do_post(corpo: &str) -> Option<usize> {
    let campos = pares(corpo)?;
    if campo_unico(&campos, "selGrupoAcompanhamento") != Some("")
        || campo_unico(&campos, "txtPalavrasPesquisaAcompanhamento") != Some("")
    {
        return None;
    }
    campo_unico(&campos, "hdnInfraPaginaAtual")?.parse().ok()
}

pub(super) fn responder(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let indice = match metodo {
        "GET" => 0,
        "POST" => match indice_do_post(corpo) {
            Some(indice) => indice,
            None => return Resposta::nova(Estado::RequisicaoInvalida),
        },
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    let Some(sigla) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(observada) = acompanhamentos::unidade_observada(banco, instalacao, cenario, &sigla)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let tem_grupos = super::grupos(banco, instalacao, cenario).is_some();
    if !observada && (!tem_grupos || metodo != "GET") {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let Ok(linhas) = acompanhamentos::listar_unidade(banco, instalacao, cenario, &sigla) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if indice >= linhas.len().div_ceil(TAMANHO_PAGINA).max(1) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    Resposta::html(renderizar(&sigla, &linhas, indice, observada, tem_grupos))
}

fn renderizar(
    unidade: &str,
    linhas: &[AcompanhamentoNaUnidade],
    indice: usize,
    observada: bool,
    tem_grupos: bool,
) -> String {
    let unidade = escapar(unidade);
    let mut html = format!(
        r#"<html><body><a id='lnkInfraUnidade'>{unidade}</a>
        <form id='frmAcompanhamentoLista' method='post'
          action='controlador.php?acao=acompanhamento_listar&amp;acao_origem=acompanhamento_listar&amp;infra_hash={HASH}'>"#
    );
    if tem_grupos {
        write!(html, r#"<button type='button' id='btnGrupoAcompanhamentoListar'
            onclick="location.href='controlador.php?acao=grupo_acompanhamento_listar&amp;acao_origem=acompanhamento_listar&amp;acao_retorno=acompanhamento_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'">Listar Grupos</button>"#).expect("formatação String");
    }
    if observada {
        html.push_str("<select name='selGrupoAcompanhamento'><option value='' selected>Todos</option></select><input type='text' name='txtPalavrasPesquisaAcompanhamento' value=''>");
        let total = linhas.len();
        let inicio = indice * TAMANHO_PAGINA;
        let fim = (inicio + TAMANHO_PAGINA).min(total);
        let tamanho = fim - inicio;
        html.push_str("<div id='divInfraAreaTabela'>");
        if total > 0 {
            let contagem = match total {
                1 => "1 registro".to_owned(),
                2..=TAMANHO_PAGINA => format!("{total} registros"),
                _ => format!("{total} registros - {} a {fim}", inicio + 1),
            };
            tabela(&mut html, &linhas[inicio..fim], &contagem);
        }
        write!(html, "</div><input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'><input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>").expect("formatação String");
        if indice > 0 {
            html.push_str(r#"<a id='lnkInfraPaginaAnteriorSuperior' onclick="infraAcaoPaginar('-',0,'Infra', null);">Anterior</a>"#);
        }
        if fim < total {
            html.push_str(r#"<a id='lnkInfraProximaPaginaSuperior' onclick="infraAcaoPaginar('+',0,'Infra', null);">Próxima</a>"#);
        }
    }
    html.push_str("</form></body></html>");
    html
}

fn tabela(html: &mut String, linhas: &[AcompanhamentoNaUnidade], contagem: &str) {
    write!(html, "<table summary='Tabela de Acompanhamentos.'><caption>Lista de Acompanhamentos ({contagem}):</caption><tr><th></th><th></th><th>Processo</th><th>Usuário</th><th>Data</th><th>Grupo</th><th>Observação</th><th>Ações</th></tr>").expect("formatação String");
    for linha in linhas {
        let item = &linha.item;
        write!(html, "<tr><td><input type='checkbox' value='{}'></td><td></td><td>{}</td><td></td><td></td><td>{}</td><td>{}</td><td></td></tr>",
            escapar(&item.id), escapar(&linha.processo), escapar(&item.grupo), escapar(&item.observacao),
        ).expect("formatação String");
    }
    html.push_str("</table>");
}
