//! Formulário observado na UnB com submissão sintética e estado de bloco compartilhado.
use crate::{Estado, Resposta, escapar, processo_envio, protocolo_sintetico::INFRA_HASH};
use iesei::bloco_detalhe::{self, Detalhe, Item};
use iesei::blocos::Tipo;
use iesei::{banco_cassettes, documento_versoes, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

pub(crate) const ACAO: &str = "rel_bloco_protocolo_alterar";
pub(crate) const LIMITE_CORPO: usize = 19_000;
const LISTA: &str = "rel_bloco_protocolo_listar";
const ORIGEM: &str = "https://sei.test/sei";
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";

struct Escopo<'a> {
    banco: &'a Connection,
    instalacao: &'a Instalacao,
    cenario: &'a str,
    bloco: &'a str,
}

impl Escopo<'_> {
    fn gerado_na_geradora(&self) -> Option<String> {
        let controle = banco_cassettes::ler(self.banco, self.instalacao, self.cenario).ok()??;
        let (linhas, elegiveis): (i64, i64) = self.banco.query_row(
            "SELECT count(*), count(CASE WHEN l.tipo='assinatura' AND l.estado='Gerado' AND g.unidade=?4 THEN 1 END)
             FROM sim_bloco_linha l LEFT JOIN sim_bloco_geradora_sintetica g
               USING (origem,cenario,tipo,numero)
             WHERE l.origem=?1 AND l.cenario=?2 AND l.numero=?3",
            params![ORIGEM, self.cenario, self.bloco, controle.unidade.as_str()],
            |linha| Ok((linha.get(0)?, linha.get(1)?)),
        ).ok()?;
        ((linhas, elegiveis) == (1, 1)).then(|| controle.unidade.as_str().to_owned())
    }

    fn documento_do_item(&self, item: &Item) -> Option<String> {
        let numero = item.documento.as_deref()?;
        let ids =
            documento_versoes::ids_por_numero(self.banco, self.instalacao, self.cenario, numero)
                .ok()?;
        let [id] = ids.as_slice() else {
            return None;
        };
        let documento =
            documento_versoes::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        (documento.numero_processo == item.processo
            && item.tipo.as_deref() == Some(documento.tipo.as_str()))
        .then_some(documento.id_documento)
    }

    fn alvo(&self, detalhe: &Detalhe, id: &str) -> Option<Item> {
        let doc = documento_versoes::ler(self.banco, self.instalacao, self.cenario, id).ok()??;
        let mut itens = detalhe
            .itens
            .iter()
            .filter(|i| i.documento.as_deref() == Some(doc.numero.as_str()));
        let item = itens.next()?;
        (itens.next().is_none() && self.documento_do_item(item).as_deref() == Some(id))
            .then(|| item.clone())
    }
}

fn detalhe_integral(detalhe: &Detalhe) -> bool {
    detalhe.tipo == Tipo::Assinatura && detalhe.total != 0 && detalhe.total == detalhe.itens.len()
}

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

pub(crate) fn ofertas(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    detalhe: &Detalhe,
) -> Option<(String, Vec<Option<String>>)> {
    let escopo = Escopo {
        banco,
        instalacao,
        cenario,
        bloco: &detalhe.numero,
    };
    if instalacao.url_base() != ORIGEM || !detalhe_integral(detalhe) {
        return None;
    }
    let unidade = escopo.gerado_na_geradora()?;
    let links = detalhe.itens.iter().map(|item| {
        let numero = item.documento.as_deref()?;
        if detalhe.itens.iter().filter(|outro| outro.documento.as_deref() == Some(numero)).count() != 1 {
            return None;
        }
        let id = escopo.documento_do_item(item)?;
        let ancora = format!("ID-{id}-{}", detalhe.numero);
        let url = escapar(&url_formulario(&detalhe.numero, &id));
        Some(format!("<a name='{ancora}'></a><a href='javascript:void(0);' onclick=\"infraLimparFormatarTrAcessada(this.parentNode.parentNode);acaoAlterar('{url}');\"><img title='Anotações' alt='Anotações'></a>"))
    }).collect();
    Some((unidade, links))
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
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
    let escopo = Escopo {
        banco: &tx,
        instalacao,
        cenario,
        bloco,
    };
    if escopo.gerado_na_geradora().is_none() {
        return Resposta::nova(Estado::AcessoNegado);
    }
    let Ok(Some(detalhe)) = bloco_detalhe::ler(&tx, instalacao, cenario, Tipo::Assinatura, bloco)
    else {
        return Resposta::nova(dados);
    };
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
    if tx.commit().is_err() {
        return Resposta::nova(dados);
    }
    pagina(
        bloco,
        documento,
        texto.as_deref().unwrap_or(&item.anotacoes),
        post,
    )
}

#[cfg(test)]
mod tests;
