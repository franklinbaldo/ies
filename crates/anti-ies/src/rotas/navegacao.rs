use crate::{
    Resposta, arvore_compartilhada, documento_arvore, documentos, parametro_unico, processo_envio,
};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn arvore_depois_alteracao(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    (parametro_unico(alvo, "acao_origem") == Some("procedimento_alterar"))
        .then(|| processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario))
        .flatten()
}

// Responde a visualização de documentos a partir de um único estado SQLite.
pub(super) fn visualizar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let pdfs = parametro_unico(alvo, "id_procedimento")
        .map(|id| {
            let observado =
                crate::processo_exportacao::pdf_integral_oferecido(banco, instalacao, cenario, id);
            iesei::pdf_externo::documentos(banco, instalacao, cenario, id)
                .map(|documentos| (documentos, observado))
        })
        .transpose();
    match pdfs {
        Err(_) => Resposta::nova(crate::Estado::DadosInsuficientes),
        Ok(Some((documentos, observado))) if observado || !documentos.is_empty() => {
            arvore_compartilhada::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Ok(_) => processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario)
            .unwrap_or_else(|| {
                if documentos::eh_rota_documentos(alvo)
                    && let Some(id) = parametro_unico(alvo, "id_procedimento")
                {
                    match iesei::documentos_simulados::ler_processo(banco, instalacao, cenario, id)
                    {
                        Ok(Some(_)) => {
                            return documentos::atender(
                                metodo, alvo, corpo, banco, instalacao, cenario,
                            );
                        }
                        Ok(None) => {}
                        Err(_) => {
                            return Resposta::nova(crate::Estado::DadosInsuficientes);
                        }
                    }
                }
                documento_arvore::responder(metodo, alvo, banco, instalacao, cenario)
            }),
    }
}

/// Resolve o destino obtido por pesquisa sem confundir identidade documental
/// com a unidade ativa de um processo em tramitação.
pub(super) fn trabalhar_protocolo(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario).unwrap_or_else(|| {
        let id = parametro_unico(alvo, "id_protocolo").expect("guard verificou id");
        match iesei::documentos_simulados::ler_processo(banco, instalacao, cenario, id) {
            Ok(Some(_)) => documentos::atender(metodo, alvo, corpo, banco, instalacao, cenario),
            Ok(None) => documento_arvore::responder(metodo, alvo, banco, instalacao, cenario),
            Err(_) => Resposta::nova(crate::Estado::DadosInsuficientes),
        }
    })
}

pub(super) fn controle_com_menus(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if let Some(resposta) =
        crate::controle_por_marcador::atender(metodo, alvo, corpo, banco, instalacao, cenario)
    {
        return resposta;
    }
    let resposta = crate::grupo_envio::acrescentar_menu(
        crate::processo_criacao::controle_com_menu(metodo, alvo, banco, instalacao, cenario),
        banco,
        instalacao,
        cenario,
    );
    let resposta =
        crate::marcador_cadastro::acrescentar_menu(resposta, alvo, banco, instalacao, cenario);
    let resposta = crate::texto_padrao::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta =
        crate::grupos_acompanhamento::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::grupo_email::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::grupo_contato::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::unidade_painel::acrescentar_link(resposta, banco, instalacao, cenario);
    let resposta = crate::desempenho::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::base_conhecimento::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta =
        crate::estatisticas_unidade::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::reaberturas::acrescentar_menu(resposta, banco, instalacao, cenario);
    let resposta = crate::favoritos::acrescentar_menu(resposta, banco, instalacao, cenario);
    crate::processo_atribuicao::lista::acrescentar_links(resposta, banco, instalacao, cenario)
}
