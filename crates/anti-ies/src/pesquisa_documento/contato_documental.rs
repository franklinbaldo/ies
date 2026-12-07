//! Pesquisa D com contato ativo: hipótese sintética, distinta das coortes P.
use super::avancada::{ler_campos, pares_do_formulario, valor};
use super::{campo_opcional, contato, formulario_de_pesquisa, paginas};
use crate::{Estado, Resposta};
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_documento::{Coorte, contato as observada};
use rusqlite::Connection;

pub(super) fn responder(corpo: &str, banco: &Connection, escopo: Escopo<'_>) -> Option<Resposta> {
    if campo_opcional(corpo, "rdoPesquisarEm", "").as_deref() != Some("D")
        || ["hdnIdContato", "txtContato"]
            .iter()
            .all(|nome| campo_opcional(corpo, nome, "").as_deref() == Some(""))
    {
        return None;
    }
    Some(pesquisar(corpo, banco, escopo).map_or_else(Resposta::nova, Resposta::html))
}

fn pesquisar(corpo: &str, banco: &Connection, escopo: Escopo<'_>) -> Result<String, Estado> {
    let campos = ler_campos(corpo).map_err(|_| Estado::DadosInsuficientes)?;
    // Somente a primeira fatia (inclusão, órgão padrão, contato e filtros D básicos).
    // Critérios não representados não podem desaparecer da identidade.
    if !campos.iter().all(|(nome, v)| match nome.as_str() {
        "rdoPesquisarEm" => v == "D",
        "hdnInfraTipoPagina" => v == "1",
        "sbmPesquisar" => v == "Pesquisar",
        "selData" => matches!(v.as_str(), "" | "I"),
        "chkSinDocumentosGerados" | "chkSinDocumentosRecebidos" => v == "S",
        "hdnIdContato"
        | "txtContato"
        | "chkSinInteressado"
        | "chkSinRemetente"
        | "chkSinDestinatario"
        | "hdnInicio"
        | "txtProtocoloPesquisa"
        | "q"
        | "txtNumeroDocumentoPesquisa"
        | "txtNomeArvoreDocumentoPesquisa"
        | "txtDescricaoPesquisa"
        | "txtObservacaoPesquisa" => true,
        _ => v.is_empty(),
    }) {
        return Err(Estado::DadosInsuficientes);
    }
    let mut orgaos = pares_do_formulario(corpo).filter(|(nome, _)| {
        crate::processo_envio::decodificar_formulario(nome).as_deref() == Some("selOrgaoPesquisa[]")
    });
    if orgaos.next().is_some_and(|(_, id)| id != "0") || orgaos.next().is_some() {
        return Err(Estado::DadosInsuficientes);
    }
    let (id, rotulo, papel) = contato::criterio(
        corpo,
        banco,
        escopo.instalacao,
        escopo.cenario,
        escopo.unidade,
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    if id.is_empty() {
        return Err(Estado::DadosInsuficientes);
    }
    let tipo_documental = match (
        valor(&campos, "chkSinDocumentosGerados"),
        valor(&campos, "chkSinDocumentosRecebidos"),
    ) {
        ("S", "S") => "ambos",
        ("S", "") => "gerados",
        ("", "S") => "externos",
        _ => return Err(Estado::RequisicaoInvalida),
    };
    let criterios = observada::Criterios {
        termo: valor(&campos, "txtProtocoloPesquisa"),
        q: valor(&campos, "q"),
        numero_proprio: valor(&campos, "txtNumeroDocumentoPesquisa"),
        nome_na_arvore: valor(&campos, "txtNomeArvoreDocumentoPesquisa"),
        tipo_documental,
        descricao: valor(&campos, "txtDescricaoPesquisa"),
        observacao: valor(&campos, "txtObservacaoPesquisa"),
        id_contato: &id,
        papel,
    };
    let deslocamento = campo_opcional(corpo, "hdnInicio", "0")
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or(Estado::RequisicaoInvalida)?;
    let coorte = observada::coorte(
        banco,
        escopo.instalacao,
        escopo.cenario,
        escopo.unidade,
        criterios,
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    let consultar = |inicio| {
        observada::consultar_por_inicio(
            banco,
            escopo.instalacao,
            escopo.cenario,
            escopo.unidade,
            criterios,
            inicio,
        )
        .map_err(|_| Estado::DadosInsuficientes)
    };
    let conteudo = match coorte {
        Coorte::Vazia if deslocamento == 0 => {
            "<div class='pesquisaSemResultado'>Nenhum resultado encontrado.</div>".to_owned()
        }
        Coorte::Positiva => {
            let pagina = consultar(deslocamento)?.ok_or(Estado::DadosInsuficientes)?;
            let tamanho = if deslocamento == 0 {
                pagina.fim
            } else {
                let primeira = consultar(0)?.ok_or(Estado::DadosInsuficientes)?;
                if primeira.pagina != 1 || primeira.total_declarado != pagina.total_declarado {
                    return Err(Estado::DadosInsuficientes);
                }
                primeira.fim
            };
            paginas::renderizar(
                banco,
                escopo.instalacao,
                escopo.cenario,
                &pagina,
                tamanho,
                paginas::MetatagDaData::Inclusao,
            )?
        }
        _ => return Err(Estado::DadosInsuficientes),
    };
    let html = formulario_de_pesquisa(
        escopo.unidade.as_str(),
        criterios.termo,
        (
            criterios.q,
            criterios.numero_proprio,
            criterios.nome_na_arvore,
            tipo_documental,
            criterios.descricao,
            criterios.observacao,
        ),
        &conteudo,
        None,
        &[],
        (&id, &rotulo),
    );
    Ok(marcar_papeis(html, papel))
}

fn marcar_papeis(mut html: String, papeis: &str) -> String {
    for (papel, nome) in [
        ("interessado", "chkSinInteressado"),
        ("remetente", "chkSinRemetente"),
        ("destinatario", "chkSinDestinatario"),
    ] {
        if papeis.split(',').any(|p| p == papel) {
            let campo = format!("name=\"{nome}\" id=\"{nome}\" value=\"S\"");
            html = html.replacen(&campo, &format!("{campo} checked"), 1);
        }
    }
    html
}
