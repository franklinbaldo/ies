//! Acompanhamento Especial com estado SQLite por unidade e processo.
//! HTML e token são projeções sintéticas, nunca cópias da cassette.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::acompanhamentos::Observacao;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const UNIDADE_ATUAL: &str = "110000001";

/// Processo, unidade e fotografia já conferidos para a requisição.
struct Contexto<'a> {
    banco: &'a Connection,
    origem: &'a Instalacao,
    cenario: &'a str,
    id: &'a str,
    unidade: String,
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let acao = parametro_unico(alvo, "acao");
    let permitido = matches!(
        (metodo, acao),
        ("GET", Some("acompanhamento_gerenciar"))
            | ("POST", Some("acompanhamento_excluir"))
            | (
                "GET" | "POST",
                Some("acompanhamento_cadastrar" | "acompanhamento_alterar")
            )
    );
    if !permitido {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if parametro_unico(alvo, "infra_unidade_atual") != Some(UNIDADE_ATUAL) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(processo)) = iesei::processos::ler(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = match crate::processo_envio::unidade_da_sessao(banco, origem, cenario, &processo)
    {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    if !processo.aberto_em.contains(&unidade) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(observacao)) = iesei::acompanhamentos::ler(banco, origem, cenario, id, &unidade)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let contexto = Contexto {
        banco,
        origem,
        cenario,
        id,
        unidade,
    };
    match (metodo, acao) {
        ("GET", Some("acompanhamento_cadastrar")) => cadastro(&contexto),
        ("POST", Some("acompanhamento_cadastrar")) => incluir(&contexto, &observacao, corpo),
        ("GET", Some("acompanhamento_alterar")) => formulario_alterar(&contexto, &observacao, alvo),
        ("POST", Some("acompanhamento_alterar")) => alterar(&contexto, &observacao, corpo),
        ("POST", _) => excluir(&contexto, &observacao, corpo),
        _ => gerenciar(id, observacao),
    }
}

fn url_gerenciar(id: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        "controlador.php?acao=acompanhamento_gerenciar&id_procedimento={id}&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={hash}"
    )
}

fn url_cadastrar(id: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        "controlador.php?acao=acompanhamento_cadastrar&id_procedimento={id}&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={hash}"
    )
}

fn url_alterar_link(id: &str, id_acomp: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        "controlador.php?acao=acompanhamento_alterar&acao_origem=acompanhamento_gerenciar&acao_retorno=acompanhamento_gerenciar&id_acompanhamento={id_acomp}&id_procedimento={id}&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={hash}"
    )
}

fn url_alterar_action(id: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        "controlador.php?acao=acompanhamento_alterar&acao_origem=acompanhamento_alterar&id_procedimento={id}&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={hash}"
    )
}

fn excluir(contexto: &Contexto<'_>, observacao: &Observacao, corpo: &str) -> Resposta {
    // O formulário observado envia só o oculto reescrito pelo handler.
    let Some(alvo) = corpo
        .strip_prefix("hdnInfraItemId=")
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if !observacao.itens.iter().any(|item| item.id == alvo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Contexto {
        banco,
        origem,
        cenario,
        id,
        unidade,
    } = contexto;
    match iesei::acompanhamentos::retirar(banco, origem, cenario, id, unidade, alvo) {
        Ok(true) => Resposta::redirecionar(url_gerenciar(id)),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Hipótese sintética: a forma do cadastro segue o leitor do IES e o
/// fixture `src/processo_acompanhar/tests_fluxo.rs`, não uma cópia da cassette.
fn cadastro(contexto: &Contexto<'_>) -> Resposta {
    let Ok(grupos) = iesei::acompanhamentos::grupos(
        contexto.banco,
        contexto.origem,
        contexto.cenario,
        &contexto.unidade,
    ) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let id = contexto.id;
    let mut opcoes = String::from("<option value=\"null\" selected=\"selected\">&nbsp;</option>");
    for grupo in grupos {
        write!(
            opcoes,
            "<option value=\"{}\">{}</option>",
            escapar(&grupo.id),
            escapar(&grupo.nome)
        )
        .expect("formatação String");
    }
    Resposta::html(format!(
        "<!doctype html><html><body>\
         <form id=\"frmAcompanhamentoCadastro\" method=\"post\" action=\"{}\">\
         <input type=\"hidden\" name=\"hdnIdProtocolo\" value=\"{id}\">\
         <select name=\"selGrupoAcompanhamento\">{opcoes}</select>\
         <textarea name=\"txaObservacao\"></textarea>\
         <button type=\"submit\" name=\"sbmCadastrarAcompanhamento\" value=\"Salvar\">Salvar</button>\
         </form></body></html>",
        escapar(&url_cadastrar(id))
    ))
}

fn formulario_alterar(contexto: &Contexto<'_>, observacao: &Observacao, alvo: &str) -> Resposta {
    let Some(id_acomp) = parametro_unico(alvo, "id_acompanhamento")
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(atual) = observacao.itens.iter().find(|item| item.id == id_acomp) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(grupos) = iesei::acompanhamentos::grupos(
        contexto.banco,
        contexto.origem,
        contexto.cenario,
        &contexto.unidade,
    ) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let mut opcoes = if atual.grupo.is_empty() {
        String::from("<option value=\"null\" selected=\"selected\">&nbsp;</option>")
    } else {
        String::from("<option value=\"null\">&nbsp;</option>")
    };
    for grupo in grupos {
        let sel = if grupo.nome == atual.grupo {
            " selected=\"selected\""
        } else {
            ""
        };
        write!(
            opcoes,
            "<option value=\"{}\"{sel}>{}</option>",
            escapar(&grupo.id),
            escapar(&grupo.nome)
        )
        .expect("formatação String");
    }
    Resposta::html(format!(
        "<!doctype html><html><body>\
         <form id=\"frmAcompanhamentoCadastro\" method=\"post\" action=\"{}\">\
         <input type=\"hidden\" name=\"hdnIdAcompanhamento\" value=\"{}\">\
         <input type=\"hidden\" name=\"hdnIdProtocolo\" value=\"\">\
         <select name=\"selGrupoAcompanhamento\">{opcoes}</select>\
         <textarea name=\"txaObservacao\">{}</textarea>\
         <button type=\"submit\" name=\"sbmAlterarAcompanhamento\" value=\"Salvar\">Salvar</button>\
         </form></body></html>",
        escapar(&url_alterar_action(contexto.id)),
        escapar(id_acomp),
        escapar(&atual.observacao)
    ))
}

fn alterar(contexto: &Contexto<'_>, observacao: &Observacao, corpo: &str) -> Resposta {
    let Some(pares) = crate::processo_envio::pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    let texto = campo("txaObservacao").and_then(crate::processo_envio::decodificar_formulario);
    let (Some(id_acomp), Some(texto), Some(valor)) = (
        campo("hdnIdAcompanhamento"),
        texto,
        campo("selGrupoAcompanhamento"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if pares.len() != 5
        || campo("hdnIdProtocolo") != Some("")
        || campo("sbmAlterarAcompanhamento") != Some("Salvar")
        || !observacao.itens.iter().any(|item| item.id == id_acomp)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Contexto {
        banco,
        origem,
        cenario,
        id,
        unidade,
    } = contexto;
    let Ok(grupos) = iesei::acompanhamentos::grupos(banco, origem, cenario, unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let nome = if valor == "null" {
        ""
    } else if let Some(grupo) = grupos.iter().find(|grupo| grupo.id == valor) {
        grupo.nome.as_str()
    } else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match iesei::acompanhamentos::alterar(
        banco, origem, cenario, id, unidade, id_acomp, nome, &texto,
    ) {
        Ok(true) => Resposta::redirecionar(url_gerenciar(id)),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Valida o corpo exato do formulário servido, recusa grupo já presente
/// e responde 302 para o gerenciador (hipótese sintética).
fn incluir(contexto: &Contexto<'_>, observacao: &Observacao, corpo: &str) -> Resposta {
    let Some(pares) = crate::processo_envio::pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    let texto = campo("txaObservacao").and_then(crate::processo_envio::decodificar_formulario);
    let (Some(texto), Some(valor)) = (texto, campo("selGrupoAcompanhamento")) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if pares.len() != 4
        || campo("hdnIdProtocolo") != Some(contexto.id)
        || campo("sbmCadastrarAcompanhamento") != Some("Salvar")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Contexto {
        banco,
        origem,
        cenario,
        id,
        unidade,
    } = contexto;
    let Ok(grupos) = iesei::acompanhamentos::grupos(banco, origem, cenario, unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let nome = if valor == "null" {
        ""
    } else if let Some(grupo) = grupos.iter().find(|grupo| grupo.id == valor) {
        grupo.nome.as_str()
    } else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if observacao.itens.iter().any(|item| item.grupo == nome) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match iesei::acompanhamentos::incluir(banco, origem, cenario, id, unidade, nome, &texto) {
        Ok(_) => Resposta::redirecionar(url_gerenciar(id)),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn gerenciar(id: &str, observacao: Observacao) -> Resposta {
    if observacao.itens.is_empty() {
        // Hipótese sintética: lista comprovadamente vazia redireciona.
        return Resposta::redirecionar(url_cadastrar(id));
    }
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let destino = format!(
        "controlador.php?acao=acompanhamento_excluir&acao_origem=acompanhamento_gerenciar&id_procedimento={id}&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={hash}"
    );
    // `btnAdicionar` fica fora do formulário de exclusão, que só envia o oculto.
    let mut html = format!(
        "<!doctype html><html><head><script>\n\
         function acaoExcluir(id,desc){{if(confirm('Excluir?')){{\n\
         document.getElementById('hdnInfraItemId').value=id;\n\
         document.getElementById('frmGerenciarAcompanhamento').action='{destino}';\n\
         document.getElementById('frmGerenciarAcompanhamento').submit();\n\
         }}}}\n\
         function acaoExclusaoMultipla(){{if(confirm('Excluir?')){{\n\
         document.getElementById('hdnInfraItemId').value='';\n\
         document.getElementById('frmGerenciarAcompanhamento').action='{destino}';\n\
         document.getElementById('frmGerenciarAcompanhamento').submit();\n\
         }}}}\n\
         </script></head><body>\
         <button type='button' id='btnAdicionar' onclick=\"location.href='{}'\">Adicionar</button>\
         <form id='frmGerenciarAcompanhamento' method='post' action='{}'>\
         <input type='hidden' name='hdnInfraItemId' id='hdnInfraItemId' value=''>\
         <table summary='Tabela de Acompanhamentos.'>\
         <tr><th></th><th>Grupo</th><th>Observação</th>\
         <th>Usuário</th><th>Data</th><th>Ações</th></tr>",
        escapar(&url_cadastrar(id)),
        escapar(&url_gerenciar(id))
    );
    for item in observacao.itens {
        write!(
            html,
            "<tr><td><input type='checkbox' value='{}'></td>\
             <td>{}</td><td>{}</td><td></td><td></td>\
             <td><a href='{}'>Alterar</a> <a onclick=\"acaoExcluir('{}','');\">Excluir</a></td></tr>",
            escapar(&item.id),
            escapar(&item.grupo),
            escapar(&item.observacao),
            escapar(&url_alterar_link(id, &item.id)),
            escapar(&item.id),
        )
        .expect("formatação String");
    }
    html.push_str("</table></form></body></html>");
    Resposta::html(html)
}

#[cfg(test)]
#[path = "processo_acompanhar/tests.rs"]
mod tests;
