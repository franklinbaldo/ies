//! Cadastro sintético e catálogo de textos padrão sobre SQLite.
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH};
use iesei::{banco_cassettes, instalacao::Instalacao};
use rusqlite::{Connection, params};
use std::fmt::Write as _;

const EXCLUIR: &str = "texto_padrao_interno_excluir";
const LISTAR: &str = "texto_padrao_interno_listar";
const ALTERAR: &str = "texto_padrao_interno_alterar";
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

fn lista(unidade: &str, itens: &[Registro], indice: usize) -> Resposta {
    let listar = escapar(&url(LISTAR, ""));
    let excluir = url(EXCLUIR, &format!("acao_origem={LISTAR}&"));
    let novo = escapar(&url(
        CADASTRAR,
        &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&"),
    ));
    let total = itens.len();
    let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
    let tamanho = fim - inicio;
    let legenda =
        crate::infra_paginacao::legenda("Lista de Textos Padrão da Unidade", total, inicio, fim);
    let mut corpo = format!(
        r#"<html><head><script>
        function acaoExcluir(id,desc){{
          if(confirm(desc)){{
            document.getElementById('hdnInfraItemId').value=id;
            document.getElementById('frmTextoPadraoInternoLista').action='{excluir}';
            document.getElementById('frmTextoPadraoInternoLista').submit();
          }}
        }}
        </script></head><body><a id='lnkInfraUnidade'>{}</a>
        <button id='btnNovo' type='button' onclick="location.href='{novo}'">Novo</button>
        <form id='frmTextoPadraoInternoLista' method='post' action='{listar}'>
        <table><caption>{legenda}</caption>
        <tr><th></th><th>ID</th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>"#,
        escapar(unidade)
    );
    for Registro {
        id,
        nome,
        descricao,
        conteudo,
    } in &itens[inicio..fim]
    {
        let consulta = escapar(&url(
            CONSULTAR,
            &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&{ID}={id}&"),
        ));
        let editar = if conteudo.is_some() {
            let href = escapar(&url(
                ALTERAR,
                &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&{ID}={id}&"),
            ));
            format!("<a href='{href}'>Alterar</a>")
        } else {
            String::new()
        };
        let remover = if conteudo.is_some()
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
        {
            format!(
                r##"<a href="#ID-{id}" onclick="acaoExcluir('{id}','Texto padrão');">Excluir</a>"##
            )
        } else {
            String::new()
        };
        write!(corpo,
            "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td>{}</td><td>{}</td>            <td><a href='{consulta}'>Consultar</a>{editar}{remover}</td></tr>",
            escapar(id), escapar(id), escapar(nome), escapar(descricao),
        ).expect("String");
    }
    write!(
        corpo,
        "</table><input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>
        <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'>
        <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>
        <input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value=''>"
    )
    .expect("String");
    crate::infra_paginacao::controles(&mut corpo, total, indice);
    corpo.push_str("</form></body></html>");
    html(corpo)
}

fn formulario(unidade: &str, acao: &str, item: Option<&Registro>) -> Resposta {
    let botao = match acao {
        CADASTRAR => "sbmCadastrarTextoPadraoInterno",
        ALTERAR => "sbmAlterarTextoPadraoInterno",
        _ => "",
    };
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
        "<html><body><a id='lnkInfraUnidade'>{}</a>        <form id='frmTextoPadraoInternoCadastro' method='post' onsubmit='return OnSubmitForm();' action='{action}'>        <input type='hidden' name='hdnInfraTipoPagina' value='1'>        <button type='submit' name='{botao}' value='Salvar'>Salvar</button>        <input type='text' id='txtNome' name='txtNome' maxlength='50' value='{}'>        <input type='text' id='txtDescricao' name='txtDescricao' maxlength='300' value='{}'>        <textarea name='txaConteudo'>{}</textarea>        <input type='hidden' id='hdnIdTextoPadraoInterno' name='hdnIdTextoPadraoInterno' value='{}'>        </form></body></html>",
        escapar(unidade),
        escapar(nome),
        escapar(descricao),
        escapar(conteudo),
        escapar(id)
    ))
}

fn gravar(banco: &Connection, e: &Escopo<'_>, corpo: &str, acao: &str) -> Resposta {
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
    let botao = if acao == ALTERAR {
        "sbmAlterarTextoPadraoInterno"
    } else {
        "sbmCadastrarTextoPadraoInterno"
    };
    let Some(alvo) = retirar("hdnIdTextoPadraoInterno") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if retirar("hdnInfraTipoPagina").as_deref() != Some("1")
        || retirar(botao).as_deref() != Some("Salvar")
        || (acao == CADASTRAR && !alvo.is_empty())
        || (acao == ALTERAR && (alvo.is_empty() || !alvo.bytes().all(|b| b.is_ascii_digit())))
        || !campos.is_empty()
        || nome.trim().is_empty()
        || nome.encode_utf16().count() > 50
        || descricao.encode_utf16().count() > 300
        || conteudo.trim().is_empty()
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let conteudo = conteudo.replace("\r\n", "\n");
    let id: rusqlite::Result<String> = if acao == ALTERAR {
        banco.query_row(
            "UPDATE sim_texto_padrao SET nome=?4, descricao=?5, conteudo_html=?6
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_texto=?7
             AND conteudo_html IS NOT NULL RETURNING id_texto",
            params![
                e.origem, e.cenario, e.unidade, nome, descricao, conteudo, alvo
            ],
            |r| r.get(0),
        )
    } else {
        banco.query_row(
        "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, descricao, conteudo_html)
         SELECT ?1, ?2, ?3, cast(coalesce(max(cast(id_texto AS INTEGER)), 0) + 1 AS TEXT), ?4, ?5, ?6
         FROM sim_texto_padrao WHERE origem=?1 AND cenario=?2 AND unidade=?3 RETURNING id_texto",
        params![e.origem, e.cenario, e.unidade, nome, descricao, conteudo], |r| r.get(0),
        )
    };
    let Ok(id) = id else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let extras = if acao == ALTERAR {
        format!("acao_origem={ALTERAR}&")
    } else {
        format!("acao_origem={CADASTRAR}&{ID}={id}&")
    };
    let localizacao = format!("{}#ID-{id}", url(LISTAR, &extras));
    Resposta::redirecionar(localizacao)
}

fn excluir(banco: &Connection, e: &Escopo<'_>, corpo: &str) -> Resposta {
    let campo = |nome| {
        let mut achados = corpo
            .split('&')
            .filter_map(|p| p.split_once('='))
            .filter(|(chave, _)| *chave == nome);
        let (_, valor) = achados.next()?;
        achados.next().is_none().then_some(valor)
    };
    let Some(id) = campo("hdnInfraItemId")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campo("hdnInfraItensSelecionados") != Some("") || campo("hdnInfraTipoPagina") != Some("1") {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match banco.execute(
        "DELETE FROM sim_texto_padrao WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_texto=?4 AND conteudo_html IS NOT NULL",
        params![e.origem, e.cenario, e.unidade, id],
    ) {
        Ok(1) => Resposta::redirecionar(url(LISTAR, &format!("acao_origem={EXCLUIR}&"))),
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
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
    if !itens.is_empty() && !itens.iter().any(|r| r.conteudo.is_some()) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    match (metodo, parametro_unico(alvo, "acao")) {
        ("GET" | "POST", Some(LISTAR)) => {
            match crate::infra_paginacao::pagina_do_pedido(metodo, corpo, itens.len()) {
                Some(indice) => lista(e.unidade, &itens, indice),
                None => Resposta::nova(Estado::RequisicaoInvalida),
            }
        }
        ("GET", Some(CADASTRAR)) => formulario(e.unidade, CADASTRAR, None),
        ("POST", Some(EXCLUIR)) => excluir(banco, &e, corpo),
        ("POST", Some(acao @ (CADASTRAR | ALTERAR))) => gravar(banco, &e, corpo, acao),
        ("GET", Some(acao @ (CONSULTAR | ALTERAR))) => itens
            .iter()
            .find(|r| Some(r.id.as_str()) == parametro_unico(alvo, ID) && r.conteudo.is_some())
            .map_or_else(
                || Resposta::nova(Estado::DadosInsuficientes),
                |r| formulario(e.unidade, acao, Some(r)),
            ),
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
