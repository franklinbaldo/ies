//! Oferta, consultas auxiliares e confirmação de acesso integral na bancada.
use super::{endereco, observacao};
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::instalacao::Instalacao;
use iesei::processo_acessos_externos::liberacao::{self, Oferta, Solicitacao};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "acesso_externo_disponibilizar";
pub(crate) const AUTOCOMPLETE: &str = "contato_auto_completar_acesso_externo";
pub(crate) const COMPLEMENTO: &str = "acesso_externo_dados_destinatario";

fn destino(id: &str) -> String {
    format!(
        "controlador.php?acao={ACAO}&acao_origem=acesso_externo_gerenciar&arvore=1&id_procedimento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={INFRA_HASH}"
    )
}

fn ajax(id: &str, acao: &str) -> String {
    format!(
        "controlador_ajax.php?acao_ajax={acao}&acao_origem=acesso_externo_gerenciar&id_procedimento={id}&infra_hash={INFRA_HASH}"
    )
}

pub(crate) const ACAO_PROTOCOLOS: &str = "acesso_externo_protocolo_selecionar";

fn destino_protocolos(id: &str) -> String {
    format!(
        "controlador.php?acao={ACAO_PROTOCOLOS}&tipo_selecao=2&id_object=objLupaProtocolos&id_procedimento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "a".repeat(64)
    )
}

pub(super) fn formulario(id: &str, oferta: &Oferta) -> String {
    format!(
        "<script>
        function disponibilizar() {{
            document.getElementById('frmAcessoExternoGerenciar').action = '{}';
            document.getElementById('frmAcessoExternoGerenciar').submit();
        }}
        objAutoCompletarDestinatario = new infraAjaxAutoCompletar('hdnIdContato','txtDestinatario','{}');
        objAjaxComplementarDestinatario = new infraAjaxComplementar(null,'{}');
        objLupaProtocolos = new infraLupaSelect('selProtocolos','hdnProtocolos','{}');
        </script>
        <select id='selEmailUnidade' name='selEmailUnidade'><option value='null'>Selecione</option>
        <option value='1' selected>{}</option></select>
        <input id='txtDestinatario' name='txtDestinatario'>
        <input id='txtEmailDestinatario' name='txtEmailDestinatario'>
        <textarea name='txaMotivo'></textarea>
        <input id='optIntegral' type='radio' name='rdoTipo' value='I' checked>
        <input id='optParcial' type='radio' name='rdoTipo' value='P'>
        <select id='selProtocolos' name='selProtocolos' multiple></select>
        <input id='hdnProtocolos' name='hdnProtocolos' type='hidden' value=''>
        <input name='txtDias' type='text'>
        <input id='pwdSenha' name='pwdSenha' type='password'>
        <input id='hdnIdContato' name='hdnIdContato' type='hidden' value=''>
        <input name='hdnEmailDestinatario' type='hidden' value=''>
        <input name='hdnIdParticipante' type='hidden' value=''>
        <input name='hdnIdUsuarioExterno' type='hidden' value=''>
        <input name='hdnFlag' type='hidden' value='0'>
        <button type='button' id='btnDisponibilizar' onclick='disponibilizar();'>Disponibilizar</button>",
        destino(id),
        ajax(id, AUTOCOMPLETE),
        ajax(id, COMPLEMENTO),
        destino_protocolos(id),
        escapar(&oferta.remetente),
    )
}

fn identidade<'a>(alvo: &'a str, modo: Option<&str>) -> Option<&'a str> {
    let (caminho, consulta) = alvo.split_once('?')?;
    let arquivo = modo.map_or("controlador.php", |_| "controlador_ajax.php");
    if caminho.rsplit('/').next() != Some(arquivo) {
        return None;
    }
    let campos = pares(consulta)?;
    let id = campo_unico(&campos, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))?;
    let esperado = modo.map_or_else(|| destino(id), |acao| ajax(id, acao));
    let (_, consulta_esperada) = esperado.split_once('?')?;
    let esperados = pares(consulta_esperada)?;
    (campos.len() == esperados.len()
        && esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor)))
    .then_some(id)
}

fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
) -> Result<(String, Oferta), Estado> {
    let (unidade, _) = observacao(banco, instalacao, cenario, processo)?;
    let oferta = liberacao::ler(banco, instalacao, cenario, processo, &unidade)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::NaoEncontrado)?;
    Ok((unidade, oferta))
}

fn xml(corpo: String) -> Resposta {
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/xml; charset=utf-8",
        corpo,
        localizacao: None,
        corpo_binario: None,
    }
}

pub(crate) fn consultar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    modo: &str,
) -> Resposta {
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(processo) = identidade(alvo, Some(modo)) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(campos) = pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (_, oferta) = match oferta(banco, instalacao, cenario, processo) {
        Ok(oferta) => oferta,
        Err(estado) => return Resposta::nova(estado),
    };
    if modo == AUTOCOMPLETE {
        let Some(termo) = campo_unico(&campos, "palavras_pesquisa")
            .and_then(decodificar_formulario)
            .filter(|termo| !termo.trim().is_empty() && campos.len() == 1)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let termo = termo.to_lowercase();
        let mut resposta = String::from("<itens>");
        for contato in oferta
            .contatos
            .iter()
            .filter(|contato| contato.nome.to_lowercase().contains(&termo))
        {
            let _ = write!(
                resposta,
                "<item id='{}' descricao='{}'/>",
                escapar(&contato.id),
                escapar(&contato.nome)
            );
        }
        resposta.push_str("</itens>");
        return xml(resposta);
    }
    if campos.len() != 2 || campo_unico(&campos, "id_procedimento") != Some(processo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let id = campo_unico(&campos, "id_contato");
    let Some(contato) = oferta
        .contatos
        .iter()
        .find(|contato| id == Some(contato.id.as_str()))
    else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    xml(format!(
        "<complementos><complemento nome='IdUsuarioExterno'>{}</complemento>\
         <complemento nome='IdParticipante'>{}</complemento>\
         <complemento nome='Email'>{}</complemento></complementos>",
        escapar(&contato.externo),
        escapar(&contato.participante),
        escapar(&contato.email)
    ))
}

fn protocolos_escolhidos(
    hdn_protocolos: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
) -> Result<Vec<String>, Estado> {
    if hdn_protocolos.is_empty() {
        return Err(Estado::RequisicaoInvalida);
    }
    let disponiveis = liberacao::protocolos_selecionaveis(banco, instalacao, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let mut vistos = std::collections::HashSet::new();
    let mut ids = Vec::new();
    for item in hdn_protocolos.split('¥') {
        let Some((id, rotulo)) = item.split_once('±') else {
            return Err(Estado::RequisicaoInvalida);
        };
        if id.is_empty()
            || rotulo.is_empty()
            || !vistos.insert(id.to_owned())
            || !disponiveis.iter().any(|p| p.id_documento == id)
        {
            return Err(Estado::RequisicaoInvalida);
        }
        ids.push(id.to_owned());
    }
    Ok(ids)
}

fn salvar(
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<String, Estado> {
    let processo = identidade(alvo, None).ok_or(Estado::RequisicaoInvalida)?;
    let (unidade, oferta) = oferta(banco, instalacao, cenario, processo)?;
    let campos = pares(corpo).ok_or(Estado::RequisicaoInvalida)?;
    let campo = |nome| campo_unico(&campos, nome);
    let texto = |nome| campo(nome).and_then(decodificar_formulario);
    let contato = oferta
        .contatos
        .iter()
        .find(|contato| campo("hdnIdContato") == Some(contato.id.as_str()))
        .ok_or(Estado::RequisicaoInvalida)?;
    let dias = campo("txtDias")
        .and_then(|dias| dias.parse::<u32>().ok())
        .filter(|dias| *dias > 0)
        .ok_or(Estado::RequisicaoInvalida)?;
    let email = texto("txtEmailDestinatario")
        .filter(|email| {
            email
                .split_once('@')
                .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@'))
                && !email.chars().any(|c| c.is_control() || c.is_whitespace())
        })
        .ok_or(Estado::RequisicaoInvalida)?;
    let tipo = campo("rdoTipo");
    let hdn_protocolos = texto("hdnProtocolos").ok_or(Estado::RequisicaoInvalida)?;
    if campos.len() != 13
        || campo("selEmailUnidade") != Some("1")
        || !matches!(tipo, Some("I" | "P"))
        || campo("hdnFlag") != Some("1")
        || campo("hdnIdParticipante") != Some(contato.participante.as_str())
        || campo("hdnIdUsuarioExterno") != Some(contato.externo.as_str())
        || texto("txtDestinatario").as_deref() != Some(contato.nome.as_str())
        || texto("hdnEmailDestinatario").as_deref() != Some(email.as_str())
        || texto("txaMotivo").is_none_or(|texto| texto.trim().is_empty())
        || texto("pwdSenha").is_none_or(|senha| senha.is_empty())
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let ids_parciais = if tipo == Some("P") {
        Some(protocolos_escolhidos(
            &hdn_protocolos,
            banco,
            instalacao,
            cenario,
            processo,
        )?)
    } else {
        if !hdn_protocolos.is_empty() {
            return Err(Estado::RequisicaoInvalida);
        }
        None
    };
    let pedido = Solicitacao {
        contato,
        email: &email,
        dias,
    };
    let id_acesso = liberacao::liberar(banco, instalacao, cenario, processo, &unidade, pedido)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::RequisicaoInvalida)?;
    if let Some(ids) = ids_parciais {
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        liberacao::marcar_parcial(
            banco, instalacao, cenario, processo, &unidade, &id_acesso, &refs,
        )
        .map_err(|_| Estado::DadosInsuficientes)?;
    }
    Ok(endereco(processo))
}

fn identidade_protocolos(alvo: &str) -> Option<&str> {
    let (caminho, consulta) = alvo.split_once('?')?;
    if caminho.rsplit('/').next() != Some("controlador.php") {
        return None;
    }
    let campos = pares(consulta)?;
    let id = campo_unico(&campos, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))?;
    let esperado = destino_protocolos(id);
    let (_, consulta_esperada) = esperado.split_once('?')?;
    let esperados = pares(consulta_esperada)?;
    (campos.len() == esperados.len()
        && esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor)))
    .then_some(id)
}

pub(super) fn responder_protocolos(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(processo) = identidade_protocolos(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if let Err(estado) = oferta(banco, instalacao, cenario, processo) {
        return Resposta::nova(estado);
    }
    let Ok(protocolos) = liberacao::protocolos_selecionaveis(banco, instalacao, cenario, processo)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let n = protocolos.len();
    let reg = if n == 1 { "registro" } else { "registros" };
    let mut linhas = String::new();
    for (idx, proto) in protocolos.iter().enumerate() {
        let titulo = escapar(&format!("{} ({})", proto.tipo, proto.numero_sei));
        let id = escapar(&proto.id_documento);
        let num = escapar(&proto.numero_sei);
        let tipo = escapar(&proto.tipo);
        linhas.push_str(&format!(
            "<tr class='infraTrClara'><td><input class='infraCheckbox' id='chkInfraItem{idx}' name='chkInfraItem{idx}' title='{titulo}' type='checkbox' value='{id}'></td><td data-label='Protocolo'><a href='#'>{num}</a></td><td>{tipo}</td></tr>"
        ));
    }
    Resposta::html(format!(
        "<html><head><meta charset='utf-8'></head><body><table class='infraTable'><caption class='infraCaption'>Lista de Protocolos ({n} {reg}):</caption><tr><th></th><th>Protocolo</th><th>Tipo</th></tr>{linhas}</table></body></html>"
    ))
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    salvar(alvo, corpo, banco, instalacao, cenario)
        .map_or_else(Resposta::nova, Resposta::redirecionar)
}
