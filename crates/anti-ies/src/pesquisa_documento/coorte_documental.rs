//! Critérios e resposta da coorte documental, sem inferir observações ausentes.
use super::super::documentos;
use super::{
    campo_opcional, documento_exato, formulario_de_pesquisa, paginas, redirecionar_documento,
};
use crate::{Estado, Resposta};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn pesquisa_documental(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &iesei::observacao::UnidadeExibida,
    radio: Option<&str>,
) -> Resposta {
    // A coorte básica só representa o órgão padrão, nunca a união com outro.
    // A ausência continua permitida para a pesquisa legada por protocolo.
    let mut orgao_padrao = false;
    for par in corpo.split('&') {
        let nome = par.split('=').next().unwrap_or_default();
        if crate::processo_envio::decodificar_formulario(nome).as_deref()
            != Some("selOrgaoPesquisa[]")
        {
            continue;
        }
        if orgao_padrao || documentos::campo_formulario_unico(par, nome).as_deref() != Some("0") {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
        orgao_padrao = true;
    }
    let mut textos = corpo
        .split('&')
        .filter(|par| par.split('=').next() == Some("q"));
    let _ = textos.next();
    if textos.next().is_some() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(q) = campo_opcional(corpo, "q", "") else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Some(numero_proprio) = campo_opcional(corpo, "txtNumeroDocumentoPesquisa", "") else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Some(nome_na_arvore) = campo_opcional(corpo, "txtNomeArvoreDocumentoPesquisa", "") else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let (Some(descricao), Some(observacao)) = (
        campo_opcional(corpo, "txtDescricaoPesquisa", ""),
        campo_opcional(corpo, "txtObservacaoPesquisa", ""),
    ) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if [&descricao, &observacao].iter().any(|texto| {
        !texto.is_empty()
            && (texto.trim().is_empty()
                || texto.chars().any(char::is_control)
                || texto.encode_utf16().count() > 250)
    }) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let termo = documentos::campo_formulario_unico(corpo, "txtProtocoloPesquisa");
    let caixa = |nome: &str| {
        if corpo
            .split('&')
            .any(|par| par.split('=').next() == Some(nome))
        {
            documentos::campo_formulario_unico(corpo, nome)
                .filter(|valor| valor == "S")
                .map(|_| true)
        } else {
            Some(false)
        }
    };
    let tipo_documental = match (
        caixa("chkSinDocumentosGerados"),
        caixa("chkSinDocumentosRecebidos"),
    ) {
        (Some(true), Some(true)) => "ambos",
        (Some(true), Some(false)) => "gerados",
        (Some(false), Some(true)) => "externos",
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    if (!q.is_empty()
        || !numero_proprio.is_empty()
        || !nome_na_arvore.is_empty()
        || !descricao.is_empty()
        || !observacao.is_empty()
        || tipo_documental != "ambos")
        && (termo.is_none()
            || (!q.is_empty() && q.trim().is_empty())
            || (!numero_proprio.is_empty() && numero_proprio.trim().is_empty())
            || (!nome_na_arvore.is_empty() && nome_na_arvore.trim().is_empty())
            || nome_na_arvore.encode_utf16().count() > 50
            || nome_na_arvore.chars().any(char::is_control)
            || numero_proprio.chars().any(char::is_control)
            || q.chars().any(char::is_control)
            || !orgao_padrao
            || [
                "hdnIdUnidade",
                "hdnIdAssunto",
                "hdnIdAssinante",
                "hdnIdUsuarioGerador1",
                "hdnIdUsuarioGerador2",
                "hdnIdUsuarioGerador3",
                "selTipoProcedimentoPesquisa",
                "chkSinConsiderarDocumentos",
            ]
            .iter()
            .any(|nome| campo_opcional(corpo, nome, "").as_deref() != Some("")))
    {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let Some(termo) = termo.filter(|t| {
        !t.trim().is_empty()
            || !q.is_empty()
            || !numero_proprio.is_empty()
            || !nome_na_arvore.is_empty()
            || !descricao.is_empty()
            || !observacao.is_empty()
    }) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if radio != Some("D") {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let criterios = iesei::pesquisa_documento::Criterios {
        termo: &termo,
        q: &q,
        numero_proprio: &numero_proprio,
        nome_na_arvore: &nome_na_arvore,
        tipo_documental,
        descricao: &descricao,
        observacao: &observacao,
    };
    // A chave documental ainda não distingue contato, data ou série.
    if [
        "hdnIdContato",
        "txtContato",
        "txtDataInicio",
        "txtDataFim",
        "selSeriePesquisa",
    ]
    .iter()
    .any(|nome| campo_opcional(corpo, nome, "").as_deref() != Some(""))
    {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    // O POST de navegar() repete o formulário, mudando só hdnInicio.
    // Sem a página observada, não inferimos uma faixa pelo total.
    let Some(deslocamento) =
        campo_opcional(corpo, "hdnInicio", "0").and_then(|s| s.parse::<u64>().ok())
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    responder_coorte_documental(
        banco,
        instalacao,
        cenario,
        unidade,
        criterios,
        deslocamento,
        corpo,
    )
}

fn responder_coorte_documental(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &iesei::observacao::UnidadeExibida,
    criterios: iesei::pesquisa_documento::Criterios<'_>,
    deslocamento: u64,
    corpo: &str,
) -> Resposta {
    let iesei::pesquisa_documento::Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
    } = criterios;
    use iesei::pesquisa_documento::Coorte;
    let Ok(coorte) =
        iesei::pesquisa_documento::coorte(banco, instalacao, cenario, unidade, criterios)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if let Coorte::Redirecionada(destino) = coorte {
        if deslocamento != 0 || !campos_do_redirecionamento(corpo) {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
        let mut resposta = redirecionar_documento(&destino.id_procedimento, &destino.id_documento);
        resposta.tipo_conteudo = "text/html; charset=iso-8859-1";
        return resposta;
    }
    let pagina = iesei::pesquisa_documento::consultar_por_inicio(
        banco,
        instalacao,
        cenario,
        unidade,
        criterios,
        deslocamento,
    );
    match pagina {
        Ok(Some(pagina)) => {
            let tamanho = if pagina.pagina == 1 {
                pagina.fim
            } else {
                let Ok(Some(primeira)) = iesei::pesquisa_documento::consultar_pagina(
                    banco, instalacao, cenario, unidade, criterios, 1,
                ) else {
                    return Resposta::nova(Estado::DadosInsuficientes);
                };
                if primeira.inicio != 1 || primeira.total_declarado != pagina.total_declarado {
                    return Resposta::nova(Estado::DadosInsuficientes);
                }
                primeira.fim
            };
            match paginas::renderizar(
                banco,
                instalacao,
                cenario,
                &pagina,
                tamanho,
                paginas::MetatagDaData::Inclusao,
            ) {
                Ok(html) => Resposta::html(formulario_de_pesquisa(
                    unidade.as_str(),
                    termo,
                    (
                        q,
                        numero_proprio,
                        nome_na_arvore,
                        tipo_documental,
                        descricao,
                        observacao,
                    ),
                    &html,
                    None,
                    &[],
                    ("", ""),
                )),
                Err(estado) => Resposta::nova(estado),
            }
        }
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        Ok(None) if deslocamento != 0 => Resposta::nova(Estado::DadosInsuficientes),
        Ok(None) => match coorte {
            Coorte::Vazia => Resposta::html(formulario_de_pesquisa(
                unidade.as_str(),
                termo,
                (
                    q,
                    numero_proprio,
                    nome_na_arvore,
                    tipo_documental,
                    descricao,
                    observacao,
                ),
                "<div class='pesquisaSemResultado'>Nenhum resultado encontrado.</div>",
                None,
                &[],
                ("", ""),
            )),
            Coorte::Desconhecida
                if q.is_empty()
                    && numero_proprio.is_empty()
                    && nome_na_arvore.is_empty()
                    && tipo_documental == "ambos"
                    && descricao.is_empty()
                    && observacao.is_empty() =>
            {
                documento_exato(banco, instalacao, cenario, termo)
            }
            _ => Resposta::nova(Estado::DadosInsuficientes),
        },
    }
}

fn campos_do_redirecionamento(corpo: &str) -> bool {
    let Ok(campos) = super::avancada::ler_campos(corpo) else {
        return false;
    };
    campos.iter().all(|(nome, valor)| {
        if valor.is_empty() {
            return true;
        }
        match nome.as_str() {
            "txtNomeArvoreDocumentoPesquisa" => true,
            "hdnInfraTipoPagina" => valor == "1",
            "rdoPesquisarEm" => valor == "D",
            "sbmPesquisar" => valor == "Pesquisar",
            "hdnInicio" => valor == "0",
            "selData" => valor == "I",
            "chkSinDocumentosRecebidos"
            | "chkSinInteressado"
            | "chkSinRemetente"
            | "chkSinDestinatario" => valor == "S",
            _ => false,
        }
    })
}
