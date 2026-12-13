//! Formulário observado na UnB com submissão sintética e estado de bloco compartilhado.
use super::escopo_documental::{
    Escopo, LISTA, ORIGEM, SISTEMA, UNIDADE, decimal, detalhe_integral,
};
use crate::{Estado, Resposta, escapar, processo_envio, protocolo_sintetico::INFRA_HASH};
use iesei::bloco_detalhe;
use iesei::blocos::Tipo;
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior};

pub(crate) const ACAO: &str = "rel_bloco_protocolo_alterar";
pub(crate) const LIMITE_CORPO: usize = 19_000;

fn contexto(bloco: &str) -> String {
    format!(
        "id_bloco_anotacao={bloco}&id_bloco={bloco}&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}"
    )
}

fn url_formulario(bloco: &str, id_documento: &str) -> String {
    format!(
        "controlador.php?acao={ACAO}&acao_origem={LISTA}&acao_retorno={LISTA}&id_documento={id_documento}&{}",
        contexto(bloco)
    )
}

pub(super) fn link(bloco: &str, id: &str) -> String {
    let ancora = format!("ID-{id}-{bloco}");
    let url = escapar(&url_formulario(bloco, id));
    format!(
        "<a name='{ancora}'></a><a href='javascript:void(0);' onclick=\"infraLimparFormatarTrAcessada(this.parentNode.parentNode);acaoAlterar('{url}');\"><img title='Anotações' alt='Anotações'></a>"
    )
}

fn consulta(alvo: &str, post: bool) -> Option<(&str, Option<&str>)> {
    let (caminho, consulta) = alvo.split_once('?')?;
    let pares = processo_envio::pares(consulta)?;
    let campo = |nome| processo_envio::campo_unico(&pares, nome);
    let bloco = campo("id_bloco").filter(|v| decimal(v))?;
    if caminho != "/sei/controlador.php"
        || campo("acao") != Some(ACAO)
        || campo("id_bloco_anotacao") != Some(bloco)
        || campo("infra_sistema") != Some(SISTEMA)
        || campo("infra_unidade_atual") != Some(UNIDADE)
        || campo("infra_hash") != Some(INFRA_HASH)
    {
        return None;
    }
    if post {
        return (pares.len() == 7 && campo("acao_origem") == Some(ACAO)).then_some((bloco, None));
    }
    let documento = campo("id_documento").filter(|v| decimal(v))?;
    (pares.len() == 9
        && campo("acao_origem") == Some(LISTA)
        && campo("acao_retorno") == Some(LISTA))
    .then_some((bloco, Some(documento)))
}

fn submissao<'a>(corpo: &'a str, bloco: &str) -> Option<(&'a str, String)> {
    if corpo.len() > LIMITE_CORPO {
        return None;
    }
    let pares: Vec<_> = corpo
        .split('&')
        .map(|p| p.split_once('='))
        .collect::<Option<_>>()?;
    let campo = |nome| processo_envio::campo_unico(&pares, nome);
    let documento = campo("hdnIdProtocolo").filter(|v| decimal(v))?;
    if pares.len() != 5
        || campo("hdnIdBloco") != Some(bloco)
        || campo("hdnInfraTipoPagina") != Some("2")
        || campo("sbmAlterarRelBlocoProtocolo") != Some("Salvar")
    {
        return None;
    }
    let texto = processo_envio::decodificar_formulario(campo("txtAnotacao")?)?
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    (!texto.contains('\0') && texto.encode_utf16().count() <= 2000).then_some((documento, texto))
}

fn pagina(bloco: &str, documento: &str, texto: &str, confirmado: bool) -> Resposta {
    let parametros = contexto(bloco);
    let action = escapar(&format!(
        "controlador.php?acao={ACAO}&acao_origem={ACAO}&{parametros}"
    ));
    let retorno = if confirmado {
        format!(
            "controlador.php?acao={LISTA}&acao_origem={ACAO}&seiRandom=simulacao1234&{parametros}#ID-{documento}-{bloco}"
        )
    } else {
        String::new()
    };
    let anotacao = escapar(texto);
    Resposta::html(format!(
        "<html><body onload='inicializar();'><div id='divInfraBarraLocalizacao'>Anotações</div>\
         <form id='frmRelBlocoProtocoloCadastro' method='post' action='{action}' onsubmit='return OnSubmitForm();'>\
         <input type='hidden' name='hdnInfraTipoPagina' value='2'>\
         <textarea id='txtAnotacao' name='txtAnotacao' maxlength='2000'>\n{anotacao}</textarea>\
         <input type='hidden' name='hdnIdProtocolo' value='{documento}'>\
         <input type='hidden' name='hdnIdBloco' value='{bloco}'>\
         <button type='submit' name='sbmAlterarRelBlocoProtocolo' value='Salvar'>Salvar</button></form>\
         <script>function OnSubmitForm() {{ return true; }}\n\
         function inicializar() {{ if ('{retorno}' !== '') {{ window.parent.location = '{retorno}'; }} }}</script></body></html>"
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
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let post = metodo == "POST";
    let Some((bloco, id_url)) = consulta(alvo, post) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (documento, texto) = match id_url {
        Some(id) if corpo.is_empty() => (id, None),
        None => match submissao(corpo, bloco) {
            Some((id, texto)) => (id, Some(texto)),
            None => return Resposta::nova(Estado::RequisicaoInvalida),
        },
        Some(_) => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    let comportamento = if post {
        TransactionBehavior::Immediate
    } else {
        TransactionBehavior::Deferred
    };
    let dados = Estado::DadosInsuficientes;
    let Ok(tx) = Transaction::new_unchecked(banco, comportamento) else {
        return Resposta::nova(dados);
    };
    let mut tipo_encontrado = None;
    for tipo in [Tipo::Assinatura, Tipo::Interno, Tipo::Reuniao] {
        let Ok(Some(pagina)) = iesei::blocos::ler(&tx, instalacao, cenario, tipo) else {
            continue;
        };
        if pagina.linhas.iter().any(|linha| linha.numero == bloco)
            && tipo_encontrado.replace(tipo).is_some()
        {
            return Resposta::nova(dados);
        }
    }
    let Some(tipo) = tipo_encontrado else {
        return Resposta::nova(Estado::AcessoNegado);
    };
    let escopo = Escopo {
        banco: &tx,
        instalacao,
        cenario,
        bloco,
    };
    let autorizado = if tipo == Tipo::Assinatura {
        escopo.gerado_na_geradora().is_some()
    } else {
        escopo.processo_gerado_na_geradora(tipo).is_some()
    };
    if !autorizado {
        return Resposta::nova(Estado::AcessoNegado);
    }
    let Ok(Some(detalhe)) = bloco_detalhe::ler(&tx, instalacao, cenario, tipo, bloco) else {
        return Resposta::nova(dados);
    };
    if detalhe.total != detalhe.itens.len() {
        return Resposta::nova(dados);
    }
    let anterior = if tipo == Tipo::Assinatura {
        if !detalhe_integral(&detalhe) {
            return Resposta::nova(dados);
        }
        let Some(item) = escopo.alvo(&detalhe, documento) else {
            return Resposta::nova(dados);
        };
        let Some(numero_sei) = item.documento.as_deref() else {
            return Resposta::nova(dados);
        };
        if let Some(novo) = &texto
            && bloco_detalhe::anotar_documento_na_transacao(
                &tx, instalacao, cenario, bloco, numero_sei, novo,
            )
            .is_err()
        {
            return Resposta::nova(dados);
        }
        item.anotacoes.as_str()
    } else {
        let Some(item) = escopo.alvo_processual(&detalhe, documento) else {
            return Resposta::nova(dados);
        };
        if let Some(novo) = &texto
            && bloco_detalhe::anotar_processo_na_transacao(
                &tx,
                instalacao,
                cenario,
                tipo,
                bloco,
                &item.processo,
                novo,
            )
            .is_err()
        {
            return Resposta::nova(dados);
        }
        item.anotacoes.as_str()
    };
    let anotacao = texto.as_deref().unwrap_or(anterior).to_owned();
    if tx.commit().is_err() {
        return Resposta::nova(dados);
    }
    pagina(bloco, documento, &anotacao, post)
}

#[cfg(test)]
mod tests;
