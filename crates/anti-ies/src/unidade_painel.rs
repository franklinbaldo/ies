//! Projeção dos quadros observados do Painel de Controle.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::instalacao::Instalacao;
use iesei::unidade_painel::{Quadro, ler};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "painel_controle_visualizar";
const UNIDADE: &str = "110000001";
const SISTEMA: &str = "100000100";
const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;

fn dados(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Result<Option<(String, Vec<Quadro>)>, Estado> {
    let controle = iesei::banco_cassettes::ler(banco, origem, cenario)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let Some(controle) = controle else {
        return Ok(None);
    };
    let unidade = controle.unidade.as_str().to_owned();
    Ok(ler(banco, origem, cenario, &unidade)
        .map_err(|_| Estado::DadosInsuficientes)?
        .map(|quadros| (unidade, quadros)))
}

pub(crate) fn acrescentar_link(
    mut resposta: Resposta,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok {
        return resposta;
    }
    match dados(banco, origem, cenario) {
        Ok(Some(_)) => {
            let link = format!(
                "<a href='controlador.php?acao={ACAO}&amp;infra_sistema={SISTEMA}&amp;infra_unidade_atual={UNIDADE}&amp;infra_hash={HASH}'>Painel de Controle</a>"
            );
            resposta.corpo = resposta
                .corpo
                .replacen("</body>", &format!("{link}</body>"), 1);
            resposta
        }
        Ok(None) => resposta,
        Err(estado) => Resposta::nova(estado),
    }
}

fn desenhar(quadro: Quadro, pagina: &mut String) {
    write!(
        pagina,
        "<table class='tabelaPainel'><caption>{}:</caption><tr><th style='display:none'></th><th>{}</th>",
        escapar(&quadro.titulo), escapar(&quadro.rotulo)
    ).expect("escrever legenda");
    let largura = quadro.colunas.len() + 1;
    for coluna in quadro.colunas {
        write!(pagina, "<th>{}</th>", escapar(&coluna)).expect("escrever coluna");
    }
    pagina.push_str("</tr>");
    for linha in quadro.linhas {
        if linha.valores.is_empty() {
            write!(
                pagina,
                "<tr><td colspan='{largura}'>{}</td></tr>",
                escapar(&linha.rotulo)
            )
            .expect("escrever aviso");
        } else {
            write!(pagina, "<tr><td>{}</td>", escapar(&linha.rotulo)).expect("escrever rótulo");
            for valor in linha.valores {
                write!(pagina, "<td>{}</td>", escapar(&valor)).expect("escrever valor");
            }
            pagina.push_str("</tr>");
        }
    }
    pagina.push_str("</table>");
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if !corpo.is_empty()
        || parametro_unico(alvo, "infra_sistema") != Some(SISTEMA)
        || parametro_unico(alvo, "infra_unidade_atual") != Some(UNIDADE)
        || parametro_unico(alvo, "infra_hash") != Some(HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let (unidade, quadros) = match dados(banco, origem, cenario) {
        Ok(Some(dados)) => dados,
        Ok(None) => return Resposta::nova(Estado::DadosInsuficientes),
        Err(estado) => return Resposta::nova(estado),
    };
    let mut pagina = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>",
        escapar(&unidade)
    );
    for quadro in quadros {
        desenhar(quadro, &mut pagina);
    }
    pagina.push_str("</body></html>");
    Resposta::html(pagina)
}
