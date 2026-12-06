//! Catálogo fixo para prévia de alteração de acesso na bancada sintética.
use super::{HASH, campo_unico, campos_do_formulario};
use crate::{Estado, Resposta, parametro_unico};
use iesei::instalacao::Instalacao;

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
        corpo: "<select><option value='null'> </option><option value='031'>Base A</option><option value='31'>Base B</option></select>".to_owned(),
        localizacao: None,
        corpo_binario: None,
    }
}
