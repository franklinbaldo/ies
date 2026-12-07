//! Cadastro sintético e catálogo de textos padrão sobre SQLite.
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH};
use iesei::{banco_cassettes, instalacao::Instalacao};
use rusqlite::{Connection, params};
use std::fmt::Write as _;

const LISTAR: &str = "texto_padrao_interno_listar";
const CADASTRAR: &str = "texto_padrao_interno_cadastrar";
const CONSULTAR: &str = "texto_padrao_interno_consultar";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const ID: &str = "id_texto_padrao_interno";

struct Escopo<'a> {
    origem: &'a str,
    cenario: &'a str,
    unidade: &'a str,
}

struct Registro {
    id: String,
    nome: String,
    descricao: String,
    conteudo: Option<String>,
}

fn registros(banco: &Connection, e: &Escopo<'_>) -> rusqlite::Result<Vec<Registro>> {
    let mut stmt = banco.prepare(
        "SELECT id_texto, nome, coalesce(descricao, ''), conteudo_html
         FROM sim_texto_padrao WHERE origem=?1 AND cenario=?2 AND unidade=?3
         ORDER BY cast(id_texto AS INTEGER), id_texto",
    )?;
    stmt.query_map(params![e.origem, e.cenario, e.unidade], |r| {
        Ok(Registro {
            id: r.get(0)?,
            nome: r.get(1)?,
            descricao: r.get(2)?,
            conteudo: r.get(3)?,
        })
    })?
    .collect()
}

fn url(acao: &str, extras: &str) -> String {
    format!("controlador.php?acao={acao}&{extras}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn html(corpo: String) -> Resposta {
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/html; charset=UTF-8",
        corpo,
        localizacao: None,
        corpo_binario: None,
    }
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && let Ok(Some(controle)) = banco_cassettes::ler(banco, instalacao, cenario)
        && let Ok(itens) = registros(
            banco,
            &Escopo {
                origem: &instalacao.url_base(),
                cenario,
                unidade: controle.unidade.as_str(),
            },
        )
        && itens.iter().any(|r| r.conteudo.is_some())
    {
        let href = escapar(&url(LISTAR, ""));
        let menu = format!("<a href='{href}'>Textos Padrão</a></body>");
        resposta.corpo = resposta.corpo.replacen("</body>", &menu, 1);
    }
    resposta
}

fn lista(unidade: &str, itens: &[Registro]) -> Resposta {
    let listar = escapar(&url(LISTAR, ""));
    let novo = escapar(&url(
        CADASTRAR,
        &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&"),
    ));
    let n = itens.len();
    let palavra = if n == 1 { "registro" } else { "registros" };
    let mut corpo = format!(
        r#"<html><body><a id='lnkInfraUnidade'>{}</a>
        <button id='btnNovo' type='button' onclick="location.href='{novo}'">Novo</button>
        <form id='frmTextoPadraoInternoLista' action='{listar}'>
        <table><caption>Lista de Textos Padrão da Unidade ({n} {palavra}):</caption>
        <tr><th></th><th>ID</th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>"#,
        escapar(unidade)
    );
    for Registro {
        id,
        nome,
        descricao,
        ..
    } in itens
    {
        let consulta = escapar(&url(
            CONSULTAR,
            &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&{ID}={id}&"),
        ));
        write!(corpo,
            "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td>{}</td><td>{}</td>            <td><a href='{consulta}'>Consultar</a></td></tr>",
            escapar(id), escapar(id), escapar(nome), escapar(descricao),
        ).expect("String");
    }
    write!(
        corpo,
        "</table><input type='hidden' id='hdnInfraNroItens' value='{n}'></form></body></html>"
    )
    .expect("String");
    html(corpo)
}

fn formulario(unidade: &str, item: Option<&Registro>) -> Resposta {
    let acao = if item.is_some() { CONSULTAR } else { CADASTRAR };
    let (id, nome, descricao, conteudo) = item.map_or(("", "", "", ""), |i| {
        (
            i.id.as_str(),
            i.nome.as_str(),
            i.descricao.as_str(),
            i.conteudo.as_deref().unwrap_or_default(),
        )
    });
    let action = escapar(&url(acao, &format!("acao_origem={acao}&")));
    html(format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>        <form id='frmTextoPadraoInternoCadastro' method='post' onsubmit='return OnSubmitForm();' action='{action}'>        <input type='hidden' name='hdnInfraTipoPagina' value='1'>        <button type='submit' name='sbmCadastrarTextoPadraoInterno' value='Salvar'>Salvar</button>        <input type='text' id='txtNome' name='txtNome' maxlength='50' value='{}'>        <input type='text' id='txtDescricao' name='txtDescricao' maxlength='300' value='{}'>        <textarea name='txaConteudo'>{}</textarea>        <input type='hidden' id='hdnIdTextoPadraoInterno' name='hdnIdTextoPadraoInterno' value='{}'>        </form></body></html>",
        escapar(unidade),
        escapar(nome),
        escapar(descricao),
        escapar(conteudo),
        escapar(id)
    ))
}

fn cadastrar(banco: &Connection, e: &Escopo<'_>, corpo: &str) -> Resposta {
    use crate::processo_envio::decodificar_formulario;
    let campos = || -> Option<_> {
        let mut valores = std::collections::BTreeMap::new();
        for par in corpo.split('&') {
            let (nome, valor) = par.split_once('=')?;
            if valores
                .insert(
                    decodificar_formulario(nome)?,
                    decodificar_formulario(valor)?,
                )
                .is_some()
            {
                return None;
            }
        }
        Some(valores)
    };
    let Some(mut campos) = campos() else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let mut retirar = |nome| campos.remove(nome);
    let (Some(nome), Some(descricao), Some(conteudo)) = (
        retirar("txtNome"),
        retirar("txtDescricao"),
        retirar("txaConteudo"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if retirar("hdnInfraTipoPagina").as_deref() != Some("1")
        || retirar("sbmCadastrarTextoPadraoInterno").as_deref() != Some("Salvar")
        || retirar("hdnIdTextoPadraoInterno").as_deref() != Some("")
        || !campos.is_empty()
        || nome.trim().is_empty()
        || nome.encode_utf16().count() > 50
        || descricao.encode_utf16().count() > 300
        || conteudo.trim().is_empty()
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let conteudo = conteudo.replace("\r\n", "\n");
    let id: rusqlite::Result<String> = banco.query_row(
        "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, descricao, conteudo_html)
         SELECT ?1, ?2, ?3, cast(coalesce(max(cast(id_texto AS INTEGER)), 0) + 1 AS TEXT), ?4, ?5, ?6
         FROM sim_texto_padrao WHERE origem=?1 AND cenario=?2 AND unidade=?3 RETURNING id_texto",
        params![e.origem, e.cenario, e.unidade, nome, descricao, conteudo], |r| r.get(0),
    );
    let Ok(id) = id else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let localizacao = format!(
        "{}#ID-{id}",
        url(LISTAR, &format!("acao_origem={CADASTRAR}&{ID}={id}&"))
    );
    Resposta::redirecionar(localizacao)
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_unidade_atual") != Some("110000001")
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(controle)) = banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let e = Escopo {
        origem: &instalacao.url_base(),
        cenario,
        unidade: controle.unidade.as_str(),
    };
    let Ok(itens) = registros(banco, &e) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if !itens.iter().any(|r| r.conteudo.is_some()) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    match (metodo, parametro_unico(alvo, "acao")) {
        ("GET", Some(LISTAR)) => lista(e.unidade, &itens),
        ("GET", Some(CADASTRAR)) => formulario(e.unidade, None),
        ("POST", Some(CADASTRAR)) => cadastrar(banco, &e, corpo),
        ("GET", Some(CONSULTAR)) => itens
            .iter()
            .find(|r| Some(r.id.as_str()) == parametro_unico(alvo, ID) && r.conteudo.is_some())
            .map_or_else(
                || Resposta::nova(Estado::DadosInsuficientes),
                |r| formulario(e.unidade, Some(r)),
            ),
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
