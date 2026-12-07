//! Páginas e autocompletes derivados da pesquisa processual gravada.
use super::{formulario_de_pesquisa, orgaos, processos};
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::pesquisa_avancada::{self as observada, Criterios, Escopo, Seletor};
use iesei::pesquisa_processo::{self, Orgao};
use rusqlite::Connection;
use std::{collections::BTreeMap, fmt::Write as _};

const UNIDADE: Selecao = Selecao {
    seletor: Seletor::Unidade,
    id: "hdnIdUnidade",
    texto: "txtUnidade",
    objeto: "objAutoCompletarUnidade",
    acao: "unidade_auto_completar_todas",
};
const ASSUNTO: Selecao = Selecao {
    seletor: Seletor::Assunto,
    id: "hdnIdAssunto",
    texto: "txtAssunto",
    objeto: "objAutoCompletarAssuntoRI1223",
    acao: "assunto_auto_completar_RI1223",
};

#[derive(Clone, Copy)]
struct Selecao {
    seletor: Seletor,
    id: &'static str,
    texto: &'static str,
    objeto: &'static str,
    acao: &'static str,
}

pub(super) type Campos = BTreeMap<String, String>;

pub(super) fn ler_campos(corpo: &str) -> Result<Campos, Estado> {
    use crate::processo_envio::{decodificar_formulario, decodificar_formulario_latin1};
    let mut campos = Campos::new();
    for par in corpo.split('&').filter(|par| !par.is_empty()) {
        let (nome, valor) = par.split_once('=').ok_or(Estado::RequisicaoInvalida)?;
        let nome = decodificar_formulario(nome).ok_or(Estado::RequisicaoInvalida)?;
        if nome == "selOrgaoPesquisa[]" {
            continue;
        }
        let valor = decodificar_formulario(valor)
            .or_else(|| decodificar_formulario_latin1(valor))
            .ok_or(Estado::RequisicaoInvalida)?;
        if campos.insert(nome, valor).is_some() {
            return Err(Estado::RequisicaoInvalida);
        }
    }
    Ok(campos)
}

pub(super) fn valor<'a>(campos: &'a Campos, nome: &str) -> &'a str {
    campos.get(nome).map_or("", String::as_str)
}

fn publicar_seletor(html: String, selecao: Selecao, id: &str, texto: &str) -> String {
    let Selecao {
        id: campo_id,
        texto: campo_texto,
        objeto,
        acao,
        ..
    } = selecao;
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let script = format!(
        "{objeto} = new infraAjaxAutoCompletar('{campo_id}','{campo_texto}','controlador_ajax.php?acao_ajax={acao}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={hash}');\n</script>"
    );
    let oculto =
        format!("<input type=\"hidden\" id=\"{campo_id}\" name=\"{campo_id}\" value=\"\"/>");
    let controles = format!(
        "<input type=\"hidden\" id=\"{campo_id}\" name=\"{campo_id}\" value=\"{}\"/>\
         <input type=\"text\" id=\"{campo_texto}\" name=\"{campo_texto}\" value=\"{}\"/>",
        escapar(id),
        escapar(texto),
    );
    html.replacen("</script>", &script, 1)
        .replacen(&oculto, &controles, 1)
}

pub(super) fn publicar(
    mut html: String,
    banco: &Connection,
    escopo: Escopo<'_>,
    campos: Option<&Campos>,
) -> rusqlite::Result<String> {
    for selecao in [UNIDADE, ASSUNTO] {
        if observada::oferece(banco, escopo, selecao.seletor)? {
            let id = campos.map_or("", |campos| valor(campos, selecao.id));
            let texto = campos.map_or("", |campos| valor(campos, selecao.texto));
            html = publicar_seletor(html, selecao, id, texto);
        }
    }
    Ok(html)
}

/// A tela de pesquisa compartilha a caixa entre processos e documentos.
pub(super) fn publicar_restricao(html: String, restringe: bool) -> String {
    let marcado = if restringe { " checked" } else { "" };
    html.replacen(
        r#"<input type="hidden" id="hdnIdUnidade""#,
        &format!(
            r#"<input type="checkbox" id="chkSinRestringirOrgao" name="chkSinRestringirOrgao" value="S"{marcado}/>
               <input type="hidden" id="hdnIdUnidade""#
        ),
        1,
    )
}

pub(crate) fn eh_autocomplete(alvo: &str) -> bool {
    match parametro_unico(alvo, "acao_ajax") {
        Some(acao) if acao == UNIDADE.acao => true,
        Some(acao) if acao == ASSUNTO.acao => parametro_unico(alvo, "infra_sistema").is_some(),
        _ => false,
    }
}

pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &iesei::instalacao::Instalacao,
    cenario: &str,
) -> Resposta {
    let caminho = alvo.split_once('?').map_or(alvo, |(caminho, _)| caminho);
    if !caminho.ends_with("/controlador_ajax.php") || parametro_unico(alvo, "acao").is_some() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Ok(campos) = ler_campos(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let termo = valor(&campos, "palavras_pesquisa");
    let (seletor, orgaos) = if parametro_unico(alvo, "acao_ajax") == Some(UNIDADE.acao) {
        let orgaos = valor(&campos, "id_orgao");
        if orgaos.is_empty() || campos.len() != 2 {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        (Seletor::Unidade, orgaos)
    } else {
        if campos.len() != 1 {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        (Seletor::Assunto, "")
    };
    if termo.trim().is_empty() || termo.chars().any(char::is_control) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        unidade: &controle.unidade,
    };
    let Ok(itens) = observada::sugestoes(banco, escopo, seletor, orgaos, termo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if itens.is_empty() {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let mut xml = String::from("<itens>");
    for item in itens {
        let _ = write!(
            xml,
            "<item id='{}' descricao='{}'/>",
            escapar(&item.id),
            escapar(&item.rotulo)
        );
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

fn neutralizado(nome: &str, valor: &str) -> bool {
    match nome {
        "hdnIdUnidade" | "txtUnidade" | "hdnIdAssunto" | "txtAssunto" | "txtDataInicio"
        | "txtDataFim" | "hdnInicio" => true,
        "rdoPesquisarEm" => valor == "P",
        "chkSinRestringirOrgao" => valor == "S",
        "hdnInfraTipoPagina" => valor == "1",
        "sbmPesquisar" => valor == "Pesquisar",
        "selData" => matches!(valor, "" | "I"),
        "chkSinDocumentosGerados"
        | "chkSinDocumentosRecebidos"
        | "chkSinInteressado"
        | "chkSinRemetente"
        | "chkSinDestinatario" => matches!(valor, "" | "S"),
        _ => valor.is_empty(),
    }
}

pub(super) fn pares_do_formulario(corpo: &str) -> impl Iterator<Item = (&str, &str)> {
    corpo.split('&').filter_map(|par| par.split_once('='))
}

/// Os leitores básicos procuram nomes literais; os avançados os decodificam.
/// Para P e D, use a mesma identidade de campo e dos controles enumerados desde o despacho.
pub(super) fn normalizar_nomes_pesquisa(corpo: &str) -> Option<String> {
    use crate::processo_envio::decodificar_formulario;

    if !pares_do_formulario(corpo).any(|(nome, valor)| {
        decodificar_formulario(nome).as_deref() == Some("rdoPesquisarEm")
            && matches!(decodificar_formulario(valor).as_deref(), Some("P" | "D"))
    }) {
        return None;
    }
    Some(
        corpo
            .split('&')
            .map(|par| {
                let (nome, valor) = par
                    .split_once('=')
                    .map_or((par, None), |(nome, valor)| (nome, Some(valor)));
                // Só nomes simples podem ser reinseridos sem nova codificação.
                // A lista de órgãos já tem leitor próprio de nomes codificados.
                let decodificado = decodificar_formulario(nome).filter(|nome| {
                    !nome.is_empty() && nome.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                });
                let nome = decodificado.as_deref().unwrap_or(nome);
                match valor {
                    Some(valor) => {
                        // Só os valores enumerados usados pelo despacho podem
                        // ser reinseridos literalmente. Texto e IDs continuam brutos.
                        let controle = match (nome, decodificar_formulario(valor).as_deref()) {
                            ("rdoPesquisarEm", Some("P")) => "P",
                            ("rdoPesquisarEm", Some("D")) => "D",
                            ("selData", Some("I")) => "I",
                            ("selData", Some("G")) => "G",
                            ("chkSinRemetente" | "chkSinDestinatario", Some("S")) => "S",
                            _ => valor,
                        };
                        format!("{nome}={controle}")
                    }
                    None => nome.to_owned(),
                }
            })
            .collect::<Vec<_>>()
            .join("&"),
    )
}

pub(super) fn excede_coorte_basica(corpo: &str, modo: Option<&str>) -> bool {
    let sem_contato = ["hdnIdContato", "txtContato"]
        .iter()
        .all(|nome| super::campo_opcional(corpo, nome, "").as_deref() == Some(""));
    pares_do_formulario(corpo).any(|(nome, valor)| {
        if matches!(modo, Some("P" | "D"))
            && (nome == "selData" && valor == "I"
                || (sem_contato || modo == Some("P"))
                    && valor == "S"
                    && matches!(nome, "chkSinRemetente" | "chkSinDestinatario"))
        {
            return super::campo_opcional(corpo, nome, "").as_deref() != Some(valor);
        }
        !valor.is_empty()
            && matches!(
                nome,
                "chkSinTramitacao"
                    | "chkSinRestringirOrgao"
                    | "chkSinConsiderarDocumentos"
                    | "chkSinRemetente"
                    | "chkSinDestinatario"
                    | "hdnIdUnidade"
                    | "hdnIdAssunto"
                    | "hdnIdAssinante"
                    | "hdnIdUsuarioGerador1"
                    | "hdnIdUsuarioGerador2"
                    | "hdnIdUsuarioGerador3"
                    | "txtDinValorInicio"
                    | "txtDinValorFim"
                    | "selData"
            )
    })
}
pub(super) fn responder(corpo: &str, banco: &Connection, escopo: Escopo<'_>) -> Option<Resposta> {
    let tem_selecao = pares_do_formulario(corpo).any(|(nome, valor)| {
        !valor.is_empty()
            && [UNIDADE, ASSUNTO]
                .iter()
                .any(|selecao| nome == selecao.id || nome == selecao.texto)
    });
    let tem_restricao = pares_do_formulario(corpo).any(|par| par == ("rdoPesquisarEm", "P"))
        && pares_do_formulario(corpo)
            .any(|(nome, valor)| nome == "chkSinRestringirOrgao" && !valor.is_empty());
    if !tem_selecao && !tem_restricao {
        return None;
    }
    let campos = match ler_campos(corpo) {
        Ok(campos) => campos,
        Err(estado) => return Some(Resposta::nova(estado)),
    };
    let resultado = pesquisar(corpo, &campos, banco, escopo);
    Some(resultado.map_or_else(Resposta::nova, Resposta::html))
}

fn pesquisar(
    corpo: &str,
    campos: &Campos,
    banco: &Connection,
    escopo: Escopo<'_>,
) -> Result<String, Estado> {
    if valor(campos, "rdoPesquisarEm") != "P"
        || !campos.iter().all(|(nome, valor)| neutralizado(nome, valor))
    {
        return Err(Estado::DadosInsuficientes);
    }
    for selecao in [UNIDADE, ASSUNTO] {
        let id = valor(campos, selecao.id);
        let texto = valor(campos, selecao.texto);
        if id.is_empty() != texto.is_empty()
            || [id, texto].iter().any(|s| s.chars().any(char::is_control))
        {
            return Err(Estado::RequisicaoInvalida);
        }
    }
    let deslocamento = valor(campos, "hdnInicio")
        .parse()
        .map_err(|_| Estado::RequisicaoInvalida)?;
    let catalogo: Vec<Orgao> =
        pesquisa_processo::listar_orgaos(banco, escopo.instalacao, escopo.cenario, escopo.unidade)
            .map_err(|_| Estado::DadosInsuficientes)?;
    let ids = orgaos::selecionados(corpo, &catalogo)?;
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    let filtros = Criterios {
        orgaos: &ids,
        unidade_geradora: valor(campos, UNIDADE.id),
        assunto: valor(campos, ASSUNTO.id),
        de: valor(campos, "txtDataInicio"),
        ate: valor(campos, "txtDataFim"),
        restringe_orgao: valor(campos, "chkSinRestringirOrgao") == "S",
    };
    if filtros.restringe_orgao
        && (filtros.de.is_empty()
            || filtros.ate.is_empty()
            || !filtros.unidade_geradora.is_empty()
            || !filtros.assunto.is_empty()
            || !campos.contains_key("hdnInfraTipoPagina")
            || (deslocamento == 0) != campos.contains_key("sbmPesquisar"))
    {
        return Err(Estado::DadosInsuficientes);
    }
    let consultar = |inicio| {
        observada::consultar_pagina(banco, escopo, filtros, inicio)
            .ok()
            .flatten()
            .ok_or(Estado::DadosInsuficientes)
    };
    let pagina = consultar(deslocamento)?;
    let conteudo = if pagina.total == 0 {
        "<div class='pesquisaSemResultado'>Nenhum resultado encontrado.</div>".to_owned()
    } else {
        let primeira = consultar(0)?;
        // Goiás também publicou apenas o total na última página por unidade.
        // Na hipótese sintética, só omitimos a faixa por unidade se todas
        // as linhas dessa página estiverem registradas.
        let ultima = deslocamento > 0 && pagina.fim == pagina.total;
        let unidade_completa = !filtros.unidade_geradora.is_empty()
            && u64::try_from(pagina.ids.len()).ok() == Some(pagina.fim - pagina.inicio + 1);
        let faixa_escrita = !(ultima && (filtros.restringe_orgao || unidade_completa));
        processos::renderizar(
            banco,
            escopo.instalacao,
            escopo.cenario,
            &pagina,
            &primeira,
            deslocamento,
            faixa_escrita,
        )?
    };
    let periodo = pesquisa_processo::Criterios {
        tipo_id: "",
        de: filtros.de,
        ate: filtros.ate,
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    let tipos = pesquisa_processo::tipos(banco, escopo.instalacao, escopo.cenario, escopo.unidade)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let html = formulario_de_pesquisa(
        escopo.unidade.as_str(),
        "",
        ("", "", "", "ambos", "", ""),
        &conteudo,
        Some(periodo),
        &tipos,
        ("", ""),
    );
    let html = if filtros.restringe_orgao {
        publicar_restricao(html, true)
    } else {
        html
    };
    publicar(
        orgaos::renderizar(html, &catalogo, &ids),
        banco,
        escopo,
        Some(campos),
    )
    .map_err(|_| Estado::DadosInsuficientes)
}
