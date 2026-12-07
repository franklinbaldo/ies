//! Formulário sintético e edição atômica do catálogo SQLite da unidade.
use super::{Estado, HASH, Resposta, escapar, parametro_unico};
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use iesei::acompanhamentos::{self, GrupoDeAcompanhamento};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

const CADASTRAR: &str = "grupo_acompanhamento_cadastrar";
const ALTERAR: &str = "grupo_acompanhamento_alterar";
const ID: &str = "id_grupo_acompanhamento";
pub(super) const LISTAR: &str = "grupo_acompanhamento_listar";
pub(super) const SISTEMA: &str = "100000100";
pub(super) const UNIDADE: &str = "110000001";

pub(super) fn contexto() -> String {
    format!("infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={HASH}")
}

pub(super) fn novo() -> String {
    format!(
        "controlador.php?acao={CADASTRAR}&acao_origem={LISTAR}&acao_retorno={LISTAR}&{}",
        contexto()
    )
}

pub(super) fn alterar(id: &str) -> String {
    format!(
        "controlador.php?acao={ALTERAR}&acao_origem={LISTAR}&acao_retorno={LISTAR}&{ID}={id}&{}",
        contexto()
    )
}

fn cadastro(unidade: &str, grupo: Option<&GrupoDeAcompanhamento>) -> Resposta {
    let (acao, botao, id, nome) = grupo.map_or(
        (CADASTRAR, "sbmCadastrarGrupoAcompanhamento", "", ""),
        |g| {
            (
                ALTERAR,
                "sbmAlterarGrupoAcompanhamento",
                g.id.as_str(),
                g.nome.as_str(),
            )
        },
    );
    Resposta::html(format!(
        r#"
        <html><body><a id='lnkInfraUnidade'>{}</a>
        <form id='frmGrupoAcompanhamentoCadastro' method='post' onsubmit='return OnSubmitForm();'
          action='{}'>
          <input type='hidden' name='hdnInfraTipoPagina' value='1'>
          <button type='submit' name='{botao}' value='Salvar'>Salvar</button>
          <input id='txtNome' name='txtNome' type='text' value='{}' maxlength='100'>
          <input id='hdnIdGrupoAcompanhamento' name='hdnIdGrupoAcompanhamento' type='hidden' value='{}'>
        </form></body></html>"#,
        escapar(unidade),
        escapar(&format!(
            "controlador.php?acao={acao}&acao_origem={acao}&{}",
            contexto()
        )),
        escapar(nome),
        escapar(id),
    ))
}

fn campos_validos(corpo: &str, alteracao: bool) -> Option<(&str, String)> {
    let pares = pares(corpo)?;
    let id = campo_unico(&pares, "hdnIdGrupoAcompanhamento")?;
    let botao = if alteracao {
        "sbmAlterarGrupoAcompanhamento"
    } else {
        "sbmCadastrarGrupoAcompanhamento"
    };
    if pares.len() != 4
        || campo_unico(&pares, "hdnInfraTipoPagina") != Some("1")
        || (alteracao == id.is_empty())
        || !id.bytes().all(|b| b.is_ascii_digit())
        || campo_unico(&pares, botao) != Some("Salvar")
    {
        return None;
    }
    let nome = decodificar_formulario(campo_unico(&pares, "txtNome")?)?;
    let nome = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    (!nome.is_empty() && nome.encode_utf16().count() <= 100 && !nome.contains(char::is_control))
        .then_some((id, nome))
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let alteracao = parametro_unico(alvo, "acao") == Some(ALTERAR);
    let acao = if alteracao { ALTERAR } else { CADASTRAR };
    let origem = match metodo {
        "GET" => LISTAR,
        "POST" => acao,
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    if parametro_unico(alvo, "infra_sistema") != Some(SISTEMA)
        || parametro_unico(alvo, "infra_unidade_atual") != Some(UNIDADE)
        || parametro_unico(alvo, "acao_origem") != Some(origem)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some((unidade, grupos)) = super::grupos(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if metodo == "GET" {
        if !alteracao {
            return cadastro(&unidade, None);
        }
        let Some(grupo) = grupos
            .iter()
            .find(|g| parametro_unico(alvo, ID) == Some(g.id.as_str()))
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        return cadastro(&unidade, Some(grupo));
    }
    let Some((id, nome)) = campos_validos(corpo, alteracao) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let resultado = if alteracao {
        acompanhamentos::renomear_grupo(banco, instalacao, cenario, &unidade, id, &nome)
            .map(|alterado| alterado.then(|| id.to_owned()))
    } else {
        acompanhamentos::criar_grupo(banco, instalacao, cenario, &unidade, &nome)
    };
    match resultado {
        Ok(Some(id)) => Resposta::redirecionar(format!(
            "controlador.php?acao={LISTAR}&acao_origem={acao}&id_grupo_acompanhamento={id}&{}#ID-{id}",
            contexto()
        )),
        Ok(None) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
