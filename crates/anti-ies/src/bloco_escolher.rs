//! Tela `bloco_escolher` ("Incluir em Bloco de Assinatura", #381) gerada do
//! SQLite: `frmBlocoEscolher` com `selBloco` (blocos de assinatura da
//! unidade) e as caixas dos documentos do processo, na forma do card
//! `bloco-incluir-anotar-retirar-unb`. POST de inclusão causal sintética;
//! nomes e seleção são derivados do conjunto de documentos no SQLite.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::bloco_detalhe::{self, Item};
use iesei::blocos::{self, Tipo};
use iesei::documento_versoes;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const HASH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" && metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let (Some(id_procedimento), Some(id_documento)) = (
        parametro_unico(alvo, "id_procedimento"),
        parametro_unico(alvo, "id_documento"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let documento = match documento_versoes::ler(banco, instalacao, cenario, id_documento) {
        Ok(Some(d)) if d.id_procedimento == id_procedimento => d,
        _ => return Resposta::nova(Estado::DadosInsuficientes),
    };
    let Ok(pagina) = blocos::ler(banco, instalacao, cenario, Tipo::Assinatura) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let linhas = pagina.map(|p| p.linhas).unwrap_or_default();
    // Documentos do processo publicados no mesmo estado derivado.
    let Ok(ids) = documento_versoes::ids_do_processo(banco, instalacao, cenario, id_procedimento)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let mut documentos = Vec::new();
    for id in ids {
        match documento_versoes::ler(banco, instalacao, cenario, &id) {
            Ok(Some(d)) if d.id_procedimento == id_procedimento => documentos.push(d),
            _ => return Resposta::nova(Estado::DadosInsuficientes),
        }
    }
    if documentos.is_empty() {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    if metodo == "POST" {
        let campo = |nome| crate::documentos::campo_formulario_unico(corpo, nome);
        let (Some(numero), Some(selecionados)) =
            (campo("selBloco"), campo("hdnDocumentosItensSelecionados"))
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let disponibilizar = match (campo("sbmIncluir"), campo("sbmIncluirDisponibilizar")) {
            (Some(v), None) if v == "Incluir" => false,
            (None, Some(v)) if v == "Incluir e Disponibilizar" => true,
            _ => return Resposta::nova(Estado::RequisicaoInvalida),
        };
        let marcados: Vec<_> = documentos
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let nome = format!("chkDocumentosItem{i}");
                crate::documentos::campo_formulario_unico(corpo, &nome).map(|id| (d, id))
            })
            .collect();
        let todos = documentos
            .iter()
            .map(|d| d.id_documento.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let marcados_ids = marcados
            .iter()
            .map(|(d, _)| d.id_documento.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let Some(linha) = linhas.iter().find(|b| b.numero == numero) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if marcados.is_empty()
            || marcados.iter().any(|(d, valor)| d.id_documento != *valor)
            || selecionados != marcados_ids
            || campo("hdnDocumentosItens").as_deref() != Some(todos.as_str())
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        let Ok(Some(detalhe_atual)) =
            bloco_detalhe::ler(banco, instalacao, cenario, Tipo::Assinatura, &numero)
        else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        if marcados.iter().any(|(d, _)| {
            detalhe_atual
                .itens
                .iter()
                .any(|i| i.documento.as_deref() == Some(d.numero.as_str()))
        }) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        if disponibilizar {
            let destinos_ok = matches!(
                iesei::bloco_destino_sintetico::ler(banco, instalacao, cenario, &numero),
                Ok(Some(cad)) if !cad.destinos.is_empty()
            );
            if linha.estado != "Gerado" || !destinos_ok {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
        }
        for (doc_marcado, _) in &marcados {
            let item = Item {
                processo: doc_marcado.numero_processo.clone(),
                documento: Some(doc_marcado.numero.clone()),
                tipo: Some(doc_marcado.tipo.clone()),
                anotacoes: String::new(),
            };
            match bloco_detalhe::incluir_documento(banco, instalacao, cenario, &numero, &item) {
                Ok(true) => {}
                Ok(false) => return Resposta::nova(Estado::RequisicaoInvalida),
                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        if disponibilizar {
            match iesei::bloco_disponibilizar_sintetico::confirmar(
                banco, instalacao, cenario, &numero,
            ) {
                Ok(true) => {}
                Ok(false) => return Resposta::nova(Estado::RequisicaoInvalida),
                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        return Resposta::redirecionar(format!(
            "controlador.php?acao=bloco_escolher&acao_origem=bloco_escolher&arvore=1&id_procedimento={id_procedimento}&id_documento={id_documento}&infra_hash={HASH}"
        ));
    }
    tela_de_escolha(id_procedimento, &documento, &linhas, &documentos)
}

/// Montagem da tela GET, distinta da confirmação POST.
fn tela_de_escolha(
    id_procedimento: &str,
    documento: &documento_versoes::DocumentoSimulado,
    linhas: &[blocos::Linha],
    documentos: &[documento_versoes::DocumentoSimulado],
) -> Resposta {
    let mut opcoes = String::from("<option value=\"null\" selected=\"selected\">&nbsp;</option>\n");
    for linha in linhas {
        writeln!(
            opcoes,
            "<option value=\"{n}\">{n} - {d}</option>",
            n = escapar(&linha.numero),
            d = escapar(&linha.descricao)
        )
        .expect("escrever em String");
    }
    let id = escapar(&documento.id_documento);
    let p = escapar(id_procedimento);
    let ids = documentos
        .iter()
        .map(|d| d.id_documento.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let mut caixas = String::new();
    for (i, d) in documentos.iter().enumerate() {
        writeln!(
            caixas,
            r#"<tr><td><input {marcado} class="infraCheckbox" id="chkDocumentosItem{i}" name="chkDocumentosItem{i}" title="{numero}" type="checkbox" value="{valor}"/></td></tr>"#,
            marcado = if i == 0 { "checked=\"checked\"" } else { "" },
            numero = escapar(&d.numero),
            valor = escapar(&d.id_documento),
        ).expect("escrever em String");
    }
    let Some(primeiro) = documentos.first().map(|d| escapar(&d.id_documento)) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    Resposta::html(format!(
        r#"<html><body>
<form id="frmBlocoEscolher" method="post" action="controlador.php?acao=bloco_escolher&acao_origem=bloco_escolher&arvore=1&id_procedimento={p}&id_documento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}">
<select id="selBloco" name="selBloco" class="infraSelect">
{opcoes}</select>
<button type="submit" name="sbmIncluir" id="sbmIncluir" value="Incluir">Incluir</button>
<button type="submit" name="sbmIncluirDisponibilizar" id="sbmIncluirDisponibilizar" value="Incluir e Disponibilizar">Incluir e Disponibilizar</button>
<table>{caixas}</table>
<input type="hidden" id="hdnDocumentosNroItens" name="hdnDocumentosNroItens" value="{quantos}" />
<input type="hidden" id="hdnDocumentosItens" name="hdnDocumentosItens" value="{ids}" />
<input type="hidden" id="hdnDocumentosItensSelecionados" name="hdnDocumentosItensSelecionados" value="{primeiro}" />
</form></body></html>"#,
        quantos = documentos.len(),
    ))
}
