//! Lista sintética de atribuições por usuário (`procedimento_atribuicao_listar`).
use crate::processo_envio::{campo_unico, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::banco_cassettes;
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, params};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

const LISTAR: &str = "procedimento_atribuicao_listar";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const TAMANHO_PAGINA: usize = 50;

fn url_acao(extra: &str) -> String {
    format!("controlador.php?acao={LISTAR}&{extra}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn unidade_controle(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<(String, HashMap<String, String>)> {
    let controle = banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    let mut nums = HashMap::new();
    for item in controle
        .recebidos
        .linhas
        .iter()
        .chain(controle.gerados.linhas.iter())
    {
        nums.insert(item.id.as_str().to_owned(), item.numero.as_str().to_owned());
    }
    Some((controle.unidade.as_str().to_owned(), nums))
}

struct AtribuicaoControle {
    id_procedimento: String,
    id_usuario: String,
    login: String,
    nome: String,
}

fn atribuicoes_da_unidade(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Result<Vec<AtribuicaoControle>, rusqlite::Error> {
    let mut stmt = banco.prepare(
        "SELECT o.id_procedimento, u.id_usuario, u.login, u.nome
         FROM processo_atribuicao_observada o
         JOIN processo_atribuicao_opcao u
           ON u.origem=o.origem AND u.cenario=o.cenario
          AND u.id_procedimento=o.id_procedimento AND u.unidade=o.unidade
          AND u.login=o.login_atual
         WHERE o.origem=?1 AND o.cenario=?2 AND o.unidade=?3 AND o.login_atual <> ''
         ORDER BY o.rowid",
    )?;
    let rows = stmt.query_map(params![instalacao.url_base(), cenario, unidade], |r| {
        Ok(AtribuicaoControle {
            id_procedimento: r.get(0)?,
            id_usuario: r.get(1)?,
            login: r.get(2)?,
            nome: r.get(3)?,
        })
    })?;
    rows.collect()
}

pub(crate) fn acrescentar_links(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok {
        return resposta;
    }
    let Some((unidade, _)) = unidade_controle(banco, instalacao, cenario) else {
        return resposta;
    };
    let Ok(itens) = atribuicoes_da_unidade(banco, instalacao, cenario, &unidade) else {
        return resposta;
    };
    if itens.is_empty() {
        return resposta;
    }
    let mut html = String::new();
    for item in itens {
        let href = url_acao(&format!(
            "acao_retorno=procedimento_controlar&id_usuario_atribuicao={}&id_procedimento={}&",
            item.id_usuario, item.id_procedimento
        ));
        write!(
            html,
            "<a href='{}' title='Atribuído para {}' class='ancoraSigla'>{}</a>",
            escapar(&href),
            escapar(&item.nome),
            escapar(&item.login)
        )
        .expect("String");
    }
    html.push_str("</body>");
    resposta.corpo = resposta.corpo.replacen("</body>", &html, 1);
    resposta
}

fn indice_post(corpo: &str) -> Option<usize> {
    let campos = pares(corpo)?;
    if let Some(sel) = campo_unico(&campos, "selAtribuicao")
        && sel != "null"
        && !sel.is_empty()
    {
        return None;
    }
    campo_unico(&campos, "hdnInfraPaginaAtual")?.parse().ok()
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "acao") != Some(LISTAR) {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    let Some(id_usuario) = parametro_unico(alvo, "id_usuario_atribuicao")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let indice = match metodo {
        "GET" => 0,
        "POST" => match indice_post(corpo) {
            Some(i) => i,
            None => return Resposta::nova(Estado::RequisicaoInvalida),
        },
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    let Some((unidade, nums_controle)) = unidade_controle(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(todos) = atribuicoes_da_unidade(banco, instalacao, cenario, &unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let mut usuarios: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut processos = Vec::new();
    for item in todos {
        usuarios
            .entry(item.id_usuario.clone())
            .or_insert_with(|| (item.login.clone(), item.nome.clone()));
        if item.id_usuario == id_usuario {
            let nup = banco
                .query_row(
                    "SELECT nup FROM sim_processo WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
                    params![instalacao.url_base(), cenario, item.id_procedimento],
                    |r| r.get::<_, String>(0),
                )
                .ok()
                .or_else(|| nums_controle.get(&item.id_procedimento).cloned())
                .unwrap_or_default();
            if nup.is_empty() {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            let tipo = "Processo Administrativo".to_owned();
            processos.push((item.id_procedimento, nup, tipo));
        }
    }
    let Some((sigla_usuario, _)) = usuarios.get(id_usuario) else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    let paginas = processos.len().div_ceil(TAMANHO_PAGINA).max(1);
    if indice >= paginas {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let inicio = indice * TAMANHO_PAGINA;
    let fim = (inicio + TAMANHO_PAGINA).min(processos.len());
    let tamanho = fim - inicio;
    let action = escapar(&url_acao(&format!(
        "acao_origem={LISTAR}&id_usuario_atribuicao={id_usuario}&"
    )));
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <div id='divInfraBarraLocalizacao'>Atribuições de Processos - {}</div>\
         <form id='frmProcedimentoAtribuicaoLista' method='post' action='{action}'>\
         <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'>\
         <select id='selAtribuicao' name='selAtribuicao'><option value='null' selected>&nbsp;</option>",
        escapar(&unidade),
        escapar(sigla_usuario),
    );
    for (uid, (login, nome)) in &usuarios {
        write!(
            html,
            "<option value='{}'>{} - {}</option>",
            escapar(uid),
            escapar(login),
            escapar(nome)
        )
        .expect("String");
    }
    html.push_str("</select>");
    if paginas > 1 {
        crate::infra_paginacao::controles(&mut html, processos.len(), indice);
    }
    html.push_str("<div id='divInfraAreaTabela'>");
    if processos.is_empty() {
        html.push_str("<label>Nenhum registro encontrado.</label>");
    } else {
        let legenda = if paginas > 1 {
            format!(
                "Lista de Processos ({} registros - {} a {}):",
                processos.len(),
                inicio + 1,
                fim
            )
        } else if processos.len() == 1 {
            "Lista de Processos (1 registro):".to_owned()
        } else {
            format!("Lista de Processos ({} registros):", processos.len())
        };
        write!(
            html,
            "<table id='tblAtribuicoes'><caption>{legenda}</caption>\
             <tr><th></th><th>&nbsp;</th><th>Processo</th><th>Tipo</th></tr>"
        )
        .expect("String");
        for (id_proc, nup, tipo) in &processos[inicio..fim] {
            let href = format!(
                "controlador.php?acao=procedimento_trabalhar&acao_origem={LISTAR}&id_procedimento={}&{CONTEXTO}&infra_hash={INFRA_HASH}",
                escapar(id_proc)
            );
            write!(
                html,
                "<tr><td></td><td></td><td><a href='{}'>{}</a></td><td>{}</td></tr>",
                escapar(&href),
                escapar(nup),
                escapar(tipo)
            )
            .expect("String");
        }
        html.push_str("</table>");
    }
    html.push_str("</div></form></body></html>");
    Resposta::html(html)
}
