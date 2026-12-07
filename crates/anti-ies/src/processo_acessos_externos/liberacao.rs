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

pub(super) fn formulario(id: &str, oferta: &Oferta) -> String {
    format!(
        "<script>
        function disponibilizar() {{
            document.getElementById('frmAcessoExternoGerenciar').action = '{}';
            document.getElementById('frmAcessoExternoGerenciar').submit();
        }}
        objAutoCompletarDestinatario = new infraAjaxAutoCompletar('hdnIdContato','txtDestinatario','{}');
        objAjaxComplementarDestinatario = new infraAjaxComplementar(null,'{}');
        </script>
        <select id='selEmailUnidade' name='selEmailUnidade'><option value='null'>Selecione</option>
        <option value='1' selected>{}</option></select>
        <input id='txtDestinatario' name='txtDestinatario'>
        <input id='txtEmailDestinatario' name='txtEmailDestinatario'>
        <textarea name='txaMotivo'></textarea>
        <input type='radio' name='rdoTipo' value='I' checked>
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
    if campos.len() != 12
        || campo("selEmailUnidade") != Some("1")
        || campo("rdoTipo") != Some("I")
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
    let pedido = Solicitacao {
        contato,
        email: &email,
        dias,
    };
    liberacao::liberar(banco, instalacao, cenario, processo, &unidade, pedido)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::RequisicaoInvalida)?;
    Ok(endereco(processo))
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
