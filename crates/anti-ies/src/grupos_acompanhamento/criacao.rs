//! Formulário sintético e criação atômica no catálogo SQLite da unidade.
use super::{Estado, HASH, Resposta, escapar, parametro_unico};
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use iesei::acompanhamentos;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

const CADASTRAR: &str = "grupo_acompanhamento_cadastrar";
const LISTAR: &str = "grupo_acompanhamento_listar";
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";

fn contexto() -> String {
    format!("infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={HASH}")
}

pub(super) fn novo() -> String {
    format!(
        "controlador.php?acao={CADASTRAR}&acao_origem={LISTAR}&acao_retorno={LISTAR}&{}",
        contexto()
    )
}

fn cadastro(unidade: &str) -> Resposta {
    Resposta::html(format!(
        r#"
        <html><body><a id='lnkInfraUnidade'>{}</a>
        <form id='frmGrupoAcompanhamentoCadastro' method='post' onsubmit='return OnSubmitForm();'
          action='{}'>
          <input type='hidden' name='hdnInfraTipoPagina' value='1'>
          <button type='submit' name='sbmCadastrarGrupoAcompanhamento' value='Salvar'>Salvar</button>
          <input id='txtNome' name='txtNome' type='text' value='' maxlength='100'>
          <input id='hdnIdGrupoAcompanhamento' name='hdnIdGrupoAcompanhamento' type='hidden' value=''>
        </form></body></html>"#,
        escapar(unidade),
        escapar(&format!(
            "controlador.php?acao={CADASTRAR}&acao_origem={CADASTRAR}&{}",
            contexto()
        )),
    ))
}

fn nome_validado(corpo: &str) -> Option<String> {
    let pares = pares(corpo)?;
    if pares.len() != 4
        || campo_unico(&pares, "hdnInfraTipoPagina") != Some("1")
        || campo_unico(&pares, "hdnIdGrupoAcompanhamento") != Some("")
        || campo_unico(&pares, "sbmCadastrarGrupoAcompanhamento") != Some("Salvar")
    {
        return None;
    }
    let nome = decodificar_formulario(campo_unico(&pares, "txtNome")?)?;
    let nome = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    (!nome.is_empty() && nome.encode_utf16().count() <= 100 && !nome.contains(char::is_control))
        .then_some(nome)
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let origem = match metodo {
        "GET" => LISTAR,
        "POST" => CADASTRAR,
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    if parametro_unico(alvo, "infra_sistema") != Some(SISTEMA)
        || parametro_unico(alvo, "infra_unidade_atual") != Some(UNIDADE)
        || parametro_unico(alvo, "acao_origem") != Some(origem)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some((unidade, _grupos)) = super::grupos(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if metodo == "GET" {
        return cadastro(&unidade);
    }
    let Some(nome) = nome_validado(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match acompanhamentos::criar_grupo(banco, instalacao, cenario, &unidade, &nome) {
        Ok(Some(id)) => Resposta::redirecionar(format!(
            "controlador.php?acao={LISTAR}&acao_origem={CADASTRAR}&id_grupo_acompanhamento={id}&{}#ID-{id}",
            contexto()
        )),
        Ok(None) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
