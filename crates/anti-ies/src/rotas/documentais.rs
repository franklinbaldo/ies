//! Rotas de publicação e assinatura externa do documento.
use crate::{
    Resposta, assinaturas_externas, eh_controlador_sei, parametro_unico, publicacao_documento,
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
    if eh_controlador_sei(alvo)
        && matches!(
            parametro_unico(alvo, "acao"),
            Some(
                publicacao_documento::LISTAR
                    | publicacao_documento::CANCELAR
                    | publicacao_documento::AGENDAR
                    | publicacao_documento::relacionada::GERAR
            )
        )
    {
        return Some(publicacao_documento::responder(
            metodo, alvo, corpo, banco, instalacao, cenario,
        ));
    }
    assinaturas_externas::rotear(metodo, alvo, corpo, banco, instalacao, cenario)
}
