//! Retirada singular da associação, derivada do formulário observado na UnB.
use super::escopo_documental::{
    Escopo, LISTA, ORIGEM, SISTEMA, UNIDADE, decimal, detalhe_integral,
};
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::bloco_detalhe::{self, retirar_documento_na_transacao, retirar_processo_na_transacao};
use iesei::blocos::{self, Tipo};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "rel_bloco_protocolo_excluir";
const FORM: &str = "frmRelBlocoProtocoloLista";
const CRITERIOS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn contexto(bloco: &str) -> String {
    format!(
        "id_bloco={bloco}&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}"
    )
}

fn url(bloco: &str, acao: &str, origem: &str) -> String {
    format!(
        "controlador.php?acao={acao}&acao_origem={origem}&{}",
        contexto(bloco)
    )
}

fn campos(bloco: &str, ids: &[String]) -> [(&'static str, String); 9] {
    let itens = ids
        .iter()
        .map(|id| format!("{id}-{bloco}"))
        .collect::<Vec<_>>()
        .join(",");
    [
        ("hdnInfraTipoPagina", "1".into()),
        ("hdnInfraNroItens", ids.len().to_string()),
        ("hdnInfraItemId", String::new()),
        ("hdnInfraItens", itens),
        (
            "hdnInfraItensHash",
            if ids.is_empty() {
                String::new()
            } else {
                INFRA_HASH.into()
            },
        ),
        ("hdnInfraItensSelecionados", String::new()),
        ("hdnInfraSelecoes", "Infra".into()),
        ("hdnInfraPaginaAtual", "0".into()),
        ("hdnInfraHashCriterios", CRITERIOS.into()),
    ]
}

pub(super) fn formulario(bloco: &str, ids: &[String], tabela: &str) -> String {
    let action = escapar(&url(bloco, LISTA, LISTA));
    let mut form = format!(
        "<form id='{FORM}' method='post' action='{action}'>\
        <input type='text' name='txtPalavrasPesquisaRelBlocoProtocolo' value=''>\
        <div id='divInfraAreaTabela'>{tabela}</div>"
    );
    for (nome, valor) in campos(bloco, ids) {
        write!(
            form,
            "<input type='hidden' id='{nome}' name='{nome}' value='{}'>",
            escapar(&valor)
        )
        .expect("escrever em String");
    }
    form.push_str("</form>");
    if !ids.is_empty() {
        let action = url(bloco, ACAO, LISTA);
        write!(
            form,
            "<script>function acaoExcluir(id,desc,tipo){{\n\
            if(confirm('Confirma retirada do documento do bloco?')){{\n\
            document.getElementById('hdnInfraItemId').value=id;\n\
            document.getElementById('{FORM}').target='_self';\n\
            document.getElementById('{FORM}').action='{action}';\n\
            document.getElementById('{FORM}').submit();\n}}}}</script>"
        )
        .expect("escrever em String");
    }
    form
}

pub(super) fn link(bloco: &str, id: &str, numero: &str) -> String {
    format!(
        r##"<a href="#ID-{id}-{bloco}" onclick="acaoExcluir('{id}-{bloco}','{numero}','G');"><img title="Retirar Processo/Documento do Bloco" alt="Retirar Processo/Documento do Bloco"></a>"##
    )
}

pub(super) fn link_processo(bloco: &str, id: &str, nup: &str) -> String {
    let nup = escapar(nup);
    format!(
        r##"<a href="#ID-{id}-{bloco}" onclick="acaoExcluir('{id}-{bloco}','{nup}','P');"><img title="Retirar Processo/Documento do Bloco" alt="Retirar Processo/Documento do Bloco"></a>"##
    )
}

pub(super) fn checkbox(bloco: &str, id: &str, posicao: usize) -> String {
    format!("<input type='checkbox' name='chkInfraItem{posicao}' value='{id}-{bloco}'>")
}

fn bloco_da_consulta(alvo: &str) -> Option<&str> {
    let (caminho, consulta) = alvo.split_once('?')?;
    let campos = pares(consulta)?;
    let campo = |nome| campo_unico(&campos, nome);
    let bloco = campo("id_bloco").filter(|v| decimal(v))?;
    (caminho == "/sei/controlador.php"
        && campos.len() == 6
        && campo("acao") == Some(ACAO)
        && campo("acao_origem") == Some(LISTA)
        && campo("infra_sistema") == Some(SISTEMA)
        && campo("infra_unidade_atual") == Some(UNIDADE)
        && campo("infra_hash") == Some(INFRA_HASH))
    .then_some(bloco)
}

fn alvo_da_submissao<'a>(bloco: &str, ids: &[String], corpo: &'a str) -> Option<&'a str> {
    let recebido = pares(corpo)?;
    let campo = |nome| campo_unico(&recebido, nome).and_then(decodificar_formulario);
    let (id, bloco_enviado) = campo_unico(&recebido, "hdnInfraItemId")?.split_once('-')?;
    if bloco_enviado != bloco || !ids.iter().any(|alvo| alvo == id) {
        return None;
    }
    let foto = campos(bloco, ids);
    (recebido.len() == foto.len() + 1
        && campo("txtPalavrasPesquisaRelBlocoProtocolo").as_deref() == Some("")
        && foto
            .iter()
            .filter(|(nome, _)| *nome != "hdnInfraItemId")
            .all(|(nome, valor)| campo(nome).as_deref() == Some(valor.as_str())))
    .then_some(id)
}

pub(crate) fn responder(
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
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    let Some(bloco) = bloco_da_consulta(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let dados = Estado::DadosInsuficientes;
    let Ok(tx) = Transaction::new_unchecked(banco, TransactionBehavior::Immediate) else {
        return Resposta::nova(dados);
    };
    let mut tipo_encontrado = None;
    for tipo in [Tipo::Assinatura, Tipo::Interno, Tipo::Reuniao] {
        let Ok(Some(pagina)) = blocos::ler(&tx, instalacao, cenario, tipo) else {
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
    let ids = if tipo == Tipo::Assinatura {
        if !detalhe_integral(&detalhe) {
            return Resposta::nova(dados);
        }
        escopo.ids_das_linhas(&detalhe)
    } else {
        escopo.ids_dos_processos(&detalhe)
    };
    let Some(ids) = ids.into_iter().collect::<Option<Vec<_>>>() else {
        return Resposta::nova(dados);
    };
    let Some(id) = alvo_da_submissao(bloco, &ids, corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if tipo == Tipo::Assinatura {
        let Some(numero_sei) = escopo
            .alvo(&detalhe, id)
            .and_then(|item| item.documento.as_deref())
        else {
            return Resposta::nova(dados);
        };
        if retirar_documento_na_transacao(&tx, instalacao, cenario, bloco, numero_sei).is_err()
            || tx.commit().is_err()
        {
            return Resposta::nova(dados);
        }
    } else {
        let Some(item) = escopo.alvo_processual(&detalhe, id) else {
            return Resposta::nova(dados);
        };
        if retirar_processo_na_transacao(&tx, instalacao, cenario, tipo, bloco, &item.processo)
            .is_err()
            || tx.commit().is_err()
        {
            return Resposta::nova(dados);
        }
    }
    Resposta::redirecionar(url(bloco, LISTA, ACAO))
}
