//! Catálogo e alteração de acesso na bancada sintética.
use super::{HASH, campo_unico, campos_do_formulario};
use crate::{Estado, Resposta, parametro_unico};
use iesei::criacao_processo::Criado;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

const CATALOGO: [(&str, &str); 2] = [("031", "Base A"), ("31", "Base B")];

pub(super) fn nome(id: &str) -> Option<&'static str> {
    CATALOGO
        .into_iter()
        .find_map(|(chave, nome)| (chave == id).then_some(nome))
}

pub(crate) fn consultar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    instalacao: &Instalacao,
) -> Resposta {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if alvo.split_once('?').map_or(alvo, |(c, _)| c) != "/sei/controlador_ajax.php"
        || parametro_unico(alvo, "acao_ajax") != Some("hipotese_legal_select_nome_base_legal")
        || parametro_unico(alvo, "infra_hash") != Some(HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(campos) = campos_do_formulario(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campos.len() != 4
        || [
            ("primeiroItemValor", "null"),
            ("primeiroItemDescricao", " "),
            ("valorItemSelecionado", ""),
            ("staNivelAcesso", "1"),
        ]
        .iter()
        .any(|(nome, valor)| campo_unico(&campos, nome) != Some(*valor))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "application/xml; charset=utf-8",
        corpo: format!(
            "<select><option value='null'> </option>{}</select>",
            CATALOGO
                .map(|(id, nome)| format!("<option value='{id}'>{nome}</option>"))
                .concat()
        ),
        localizacao: None,
        corpo_binario: None,
    }
}

pub(super) fn alterar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    alvo: (i64, Option<&str>, Option<&str>),
) -> Resposta {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::AcessoNegado);
    }
    let (nivel, id, nome) = alvo;
    match banco.execute(
        "UPDATE processo_criado SET nivel=?1, hipotese_id=?2, hipotese_nome=?3
         WHERE origem=?4 AND cenario=?5 AND id_procedimento=?6
           AND nivel=?7 AND hipotese_id IS ?8 AND hipotese_nome IS ?9
           AND especificacao=?10 AND observacoes=?11
           AND NOT (nivel=?1 AND hipotese_id IS ?2 AND hipotese_nome IS ?3)",
        rusqlite::params![
            nivel,
            id,
            nome,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.nivel,
            criado.hipotese_id,
            criado.hipotese_nome,
            criado.especificacao,
            criado.observacoes
        ],
    ) {
        Ok(1) => Resposta::redirecionar(format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento={}&infra_hash={HASH}",
            criado.id_procedimento
        )),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
