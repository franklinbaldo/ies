//! Lista e operações de acesso externo oferecidas na bancada.
use crate::processo_envio::{campo_unico, pares, unidade_da_sessao};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::instalacao::Instalacao;
use iesei::processo_acessos_externos::{Item, ler};
use iesei::processos::{self, ProcessoSimulado};
use iesei::validacao_acesso::{self, Validacao};
use rusqlite::Connection;
use std::fmt::Write as _;

mod cancelamento;
pub(crate) use cancelamento::ACAO as ACAO_CANCELAR;
pub(crate) mod liberacao;

pub(crate) const ACAO: &str = "acesso_externo_gerenciar";

fn endereco(id: &str) -> String {
    format!(
        "controlador.php?acao={ACAO}&acao_origem=arvore_visualizar&acao_retorno=arvore_visualizar&id_procedimento={id}&arvore=1&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &ProcessoSimulado,
    unidade: &str,
) -> Result<String, Estado> {
    if !processo.aberto_em.iter().any(|aberta| aberta == unidade)
        || ler(banco, instalacao, cenario, &processo.id, unidade)
            .map_err(|_| Estado::DadosInsuficientes)?
            .is_none()
    {
        return Ok(String::new());
    }
    Ok(format!(
        "<a href=\"{}\"><img title=\"Gerenciar acesso externo\"></a>",
        escapar(&endereco(&processo.id))
    ))
}

fn pagina(
    id: &str,
    itens: &[Item],
    oferta: Option<&iesei::processo_acessos_externos::liberacao::Oferta>,
) -> Resposta {
    let mut html = format!(
        "<html><body><form id='frmAcessoExternoGerenciar' method='post' action='{}'>",
        escapar(&endereco(id))
    );
    if let Some(oferta) = oferta {
        html.push_str(&liberacao::formulario(id, oferta));
    }
    html.push_str("<div id='divInfraAreaTabela'>");
    let total = itens.len();
    if total != 0 {
        let palavra = if total == 1 { "registro" } else { "registros" };
        let _ = write!(
            html,
            "<table><caption>Lista de Disponibilizações de Acesso Externo ({total} {palavra}):</caption>\
             <tr><th></th><th>Destinatário</th><th>Unidade</th><th>Disponibilização</th>\
             <th>Validade</th><th>Visualização</th><th>Cancelamento</th><th>Ações</th></tr>"
        );
        for item in itens {
            let _ = write!(
                html,
                "<tr><td><input type='checkbox' value='{}'></td><td>{}<br>{}</td><td>{}</td>\
                 <td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                escapar(&item.id),
                escapar(&item.destinatario),
                escapar(&item.email),
                escapar(&item.unidade_que_liberou),
                escapar(&item.liberada_em),
                escapar(&item.validade),
                escapar(&item.visualizacao),
                escapar(&item.cancelada_em),
                cancelamento::acoes(id, &item.id, item.cancelada_em.is_empty()),
            );
        }
        let _ = write!(
            html,
            "</table><input id='hdnInfraNroItens' type='hidden' value='{total}'>"
        );
    }
    html.push_str("</div></form></body></html>");
    Resposta::html(html)
}

fn id_da_consulta(alvo: &str) -> Option<&str> {
    let (_, consulta) = alvo.split_once('?')?;
    let campos = pares(consulta)?;
    let id = campo_unico(&campos, "id_procedimento")?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let esperado = endereco(id);
    let (_, consulta_esperada) = esperado.split_once('?')?;
    let pares_esperados = pares(consulta_esperada)?;
    (campos.len() == pares_esperados.len()
        && pares_esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor)))
    .then_some(id)
}

fn observacao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<(String, Vec<Item>), Estado> {
    let processo = processos::ler(banco, instalacao, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::NaoEncontrado)?;
    let unidade = unidade_da_sessao(banco, instalacao, cenario, &processo)?;
    let validacao = validacao_acesso::ler(banco, instalacao, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?;
    if !processo.aberto_em.contains(&unidade)
        || matches!(validacao, Some(Validacao::Exigida | Validacao::Recusada))
    {
        return Err(Estado::AcessoNegado);
    }
    let itens = ler(banco, instalacao, cenario, id, &unidade)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::NaoEncontrado)?;
    Ok((unidade, itens))
}

pub(crate) fn aceita_acao(acao: &str) -> bool {
    matches!(
        acao,
        ACAO | ACAO_CANCELAR | liberacao::ACAO | liberacao::ACAO_PROTOCOLOS
    )
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    match crate::parametro_unico(alvo, "acao") {
        Some(ACAO_CANCELAR) => {
            return cancelamento::responder(metodo, alvo, corpo, banco, instalacao, cenario);
        }
        Some(liberacao::ACAO) => {
            return liberacao::responder(metodo, alvo, corpo, banco, instalacao, cenario);
        }
        Some(liberacao::ACAO_PROTOCOLOS) => {
            return liberacao::responder_protocolos(metodo, alvo, banco, instalacao, cenario);
        }
        _ => {}
    }
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = id_da_consulta(alvo).filter(|_| corpo.is_empty()) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match observacao(banco, instalacao, cenario, id) {
        Ok((unidade, itens)) => {
            match iesei::processo_acessos_externos::liberacao::ler(
                banco, instalacao, cenario, id, &unidade,
            ) {
                Ok(oferta) => pagina(id, &itens, oferta.as_ref()),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        Err(estado) => Resposta::nova(estado),
    }
}
