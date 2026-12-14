//! Ações dos catálogos da unidade servidos pelo controlador do SEI.
use crate::{
    Resposta, eh_controlador_sei, grupo_contato, grupo_envio, grupos_acompanhamento, grupos_bloco,
    lupa_unidades, marcador_cadastro, parametro_unico, texto_padrao,
};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn rotear(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    if !eh_controlador_sei(alvo) {
        return None;
    }
    let resposta = match parametro_unico(alvo, "acao")? {
        crate::base_conhecimento::PESQUISAR | crate::base_conhecimento::VISUALIZAR => {
            crate::base_conhecimento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        grupo_contato::LISTAR
        | grupo_contato::CONSULTAR
        | grupo_contato::EXCLUIR
        | grupo_contato::ALTERAR
        | grupo_contato::CADASTRAR => {
            grupo_contato::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        "grupo_unidade_listar"
        | "grupo_unidade_cadastrar"
        | "grupo_unidade_consultar"
        | "grupo_unidade_alterar"
        | "grupo_unidade_excluir"
        | lupa_unidades::ACAO
        | lupa_unidades::ACAO_BLOCO => {
            grupo_envio::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        "acompanhamento_listar"
        | "grupo_acompanhamento_listar"
        | "grupo_acompanhamento_cadastrar"
        | "grupo_acompanhamento_alterar"
        | "grupo_acompanhamento_excluir" => {
            grupos_acompanhamento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        grupos_bloco::LISTA
        | grupos_bloco::CADASTRO
        | grupos_bloco::ALTERAR
        | grupos_bloco::EXCLUIR => {
            grupos_bloco::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        "marcador_listar" | "marcador_cadastrar" | "marcador_alterar" | "marcador_desativar"
        | "marcador_reativar" | "marcador_excluir" => {
            marcador_cadastro::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        "texto_padrao_interno_listar"
        | "texto_padrao_interno_alterar"
        | "texto_padrao_interno_cadastrar"
        | "texto_padrao_interno_excluir"
        | "texto_padrao_interno_consultar" => {
            texto_padrao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        crate::reaberturas::LISTAR | crate::reaberturas::EXCLUIR => {
            crate::reaberturas::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        crate::favoritos::LISTAR
        | crate::favoritos::GERENCIAR
        | crate::favoritos::CADASTRAR
        | crate::favoritos::ALTERAR
        | crate::favoritos::EXCLUIR => {
            crate::favoritos::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        crate::favoritos::grupos::LISTAR
        | crate::favoritos::grupos::CADASTRAR
        | crate::favoritos::grupos::ALTERAR
        | crate::favoritos::grupos::EXCLUIR => {
            crate::favoritos::grupos::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        _ => return None,
    };
    Some(resposta)
}
