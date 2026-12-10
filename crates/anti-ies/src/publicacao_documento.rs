//! Publica a lista observada com uma oferta de cancelamento individual.
use crate::{Estado, Resposta, documentos::campo_formulario_unico, escapar, parametro_unico};
use iesei::instalacao::Instalacao;
use iesei::publicacao_documento::{self, Publicacao};
use rusqlite::Connection;

pub(crate) mod relacionada;

pub(crate) const LISTAR: &str = "publicacao_listar";
pub(crate) const AGENDAR: &str = "publicacao_agendar";
pub(crate) const CANCELAR: &str = "publicacao_cancelar_agendamento";
mod agendamento;
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";
const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;

fn url(acao: &str, origem: &str, processo: &str, documento: &str) -> String {
    format!(
        "controlador.php?acao={acao}&acao_origem={origem}&arvore=1&id_procedimento={processo}&id_documento={documento}&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={HASH}"
    )
}

pub(crate) fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> Result<String, Estado> {
    let Some(publicacao) =
        publicacao_documento::ler(banco, instalacao, cenario, processo, documento)
            .map_err(|_| Estado::DadosInsuficientes)?
    else {
        return Ok(String::new());
    };
    let publicada = publicacao_documento::relacionada::serie_oferecida(
        banco, instalacao, cenario, processo, documento,
    )
    .map_err(|_| Estado::DadosInsuficientes)?
    .is_some();
    let (acao, rotulo) = if publicada || publicacao.agendamento.is_some() {
        (LISTAR, "Publicações")
    } else {
        (AGENDAR, "Agendar Publicação")
    };
    let mut links = format!(
        "<a href=\"{}\">{rotulo}</a>",
        escapar(&url(acao, "arvore_visualizar", processo, documento))
    );
    if publicada {
        links.push_str(&relacionada::link(processo, documento));
    }
    Ok(links)
}

fn lista(processo: &str, documento: &str, publicacao: &Publicacao, id: Option<&str>) -> Resposta {
    let action = escapar(&url(LISTAR, "arvore_visualizar", processo, documento));
    let cancelar = url(CANCELAR, LISTAR, processo, documento);
    let data = escapar(&publicacao.data);
    let numero = escapar(&publicacao.numero);
    let tipo = escapar(&publicacao.tipo);
    let veiculo = escapar(&publicacao.veiculo);
    let motivo = escapar(&publicacao.motivo);
    let resumo = escapar(&publicacao.resumo);
    let selecao = id.map_or_else(String::new, |id| {
        format!(r#"<input type="checkbox" name="chkInfraItem0" value="{id}">"#)
    });
    let link_cancelar = id.map_or_else(String::new, |id| {
        format!(r##"<a href="#ID-{id}" onclick="acaoCancelar('{id}','{data}');">Cancelar Agendamento</a>"##)
    });
    let id = id.unwrap_or_default();
    Resposta::html(format!(
        r##"<html><head><script>
function acaoCancelar(id,desc){{
    if (confirm(desc)) {{
        document.getElementById('hdnInfraItemId').value=id;
        document.getElementById('frmPublicacaoLista').action='{cancelar}';
        document.getElementById('frmPublicacaoLista').submit();
    }}
}}
</script></head><body><form id="frmPublicacaoLista" method="post" action="{action}">
<input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="2">
<table summary="Tabela de Publicações."><caption>Lista de Publicações (1 registro):</caption>
<tr><th></th><th>Documento</th><th>Tipo</th><th>Veículo</th><th>Data</th><th>Motivo</th>
<th>Imprensa Nacional</th><th>Resumo</th><th>Ações</th></tr>
<tr><td>{selecao}</td><td>{numero}</td>
<td>{tipo}</td><td>{veiculo}</td><td>{data}</td><td>{motivo}</td><td></td><td>{resumo}</td>
<td>{link_cancelar}</td></tr>
</table>
<input type="hidden" id="hdnInfraNroItens" name="hdnInfraNroItens" value="1">
<input type="hidden" id="hdnInfraItemId" name="hdnInfraItemId" value="">
<input type="hidden" id="hdnInfraItens" name="hdnInfraItens" value="{id}">
<input type="hidden" id="hdnInfraItensHash" name="hdnInfraItensHash" value="{HASH}">
<input type="hidden" id="hdnInfraItensSelecionados" name="hdnInfraItensSelecionados" value="">
</form></body></html>"##
    ))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let acao = parametro_unico(alvo, "acao");
    if acao == Some(relacionada::GERAR) {
        return relacionada::responder(metodo, alvo, corpo, banco, instalacao, cenario);
    }
    let (Some(processo), Some(documento)) = (
        parametro_unico(alvo, "id_procedimento"),
        parametro_unico(alvo, "id_documento"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if parametro_unico(alvo, "infra_hash") != Some(HASH)
        || parametro_unico(alvo, "arvore") != Some("1")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match crate::documento_cancelar::estado(banco, instalacao, cenario, documento, processo) {
        Ok(Some(iesei::cancelamento_documento::Situacao::Disponivel)) => {}
        Ok(_) => return Resposta::nova(Estado::NaoEncontrado),
        Err(estado) => return Resposta::nova(estado),
    }
    match crate::documento_arvore::lista_visivel(banco, instalacao, cenario, processo) {
        Ok(true) => {}
        Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
        Err(estado) => return Resposta::nova(estado),
    }
    let publicacao =
        match publicacao_documento::ler(banco, instalacao, cenario, processo, documento) {
            Ok(Some(item)) => item,
            Ok(None) => return Resposta::nova(Estado::DadosInsuficientes),
            Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
        };
    let id = publicacao.agendamento.as_deref();
    let publicada = match publicacao_documento::relacionada::serie_oferecida(
        banco, instalacao, cenario, processo, documento,
    ) {
        Ok(serie) => serie.is_some(),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    if acao == Some(AGENDAR) {
        if id.is_some() || publicada {
            return Resposta::nova(Estado::MetodoNaoPermitido);
        }
        return agendamento::responder(
            metodo,
            alvo,
            corpo,
            banco,
            instalacao,
            cenario,
            &publicacao,
        );
    }
    if metodo == "GET" && acao == Some(LISTAR) && (id.is_some() || publicada) {
        return lista(processo, documento, &publicacao, id);
    }
    let Some(id) = id else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    match (metodo, acao) {
        ("POST", Some(CANCELAR)) => {
            let campos = [
                ("hdnInfraTipoPagina", "2"),
                ("hdnInfraNroItens", "1"),
                ("hdnInfraItemId", id),
                ("hdnInfraItens", id),
                ("hdnInfraItensHash", HASH),
                ("hdnInfraItensSelecionados", ""),
            ];
            if parametro_unico(alvo, "acao_origem") != Some(LISTAR)
                || corpo.split('&').count() != campos.len()
                || !campos.iter().all(|(nome, valor)| {
                    campo_formulario_unico(corpo, nome).as_deref() == Some(*valor)
                })
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            match publicacao_documento::cancelar(
                banco, instalacao, cenario, processo, documento, id,
            ) {
                Ok(true) => Resposta::redirecionar(url(LISTAR, CANCELAR, processo, documento)),
                Ok(false) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
