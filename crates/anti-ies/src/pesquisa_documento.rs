//! Busca sintética de número SEI: rota de pesquisa rápida e estado SQLite.
//! Somente loopback; sem consultas externas ou credenciais verdadeiras.
use crate::{Estado, Resposta, despachar, eh_controlador_sei, parametro_unico};
use iesei::documento_versoes::{ids_da_pesquisa_por_numero, ids_por_numero, ler as ler_documento};
use iesei::documentos_simulados::ids_por_nup;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) mod avancada;
mod avancada_documental;
mod coorte_documental;
use coorte_documental::pesquisa_documental;
pub(crate) mod contato;
mod contato_documental;
mod orgaos;
mod paginas;
mod processos;
mod protocolo_processual;

/// Consulta o numero solicitado pela CLI. Nao cria documento nem
/// escolhe um ID arbitrario se a pesquisa encontra mais de um.
#[must_use]
pub fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !eh_controlador_sei(alvo)
        || parametro_unico(alvo, "acao") != Some("protocolo_pesquisa_rapida")
    {
        return despachar(metodo, alvo);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(numero) = super::documentos::campo_formulario_unico(corpo, "txtPesquisaRapida")
        .filter(|numero| !numero.is_empty())
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    // A pesquisa rápida da CLI recebe NUP pontuado ou número SEI.
    // Primeiro os processos registrados; documentos históricos continuam
    // sendo consultáveis pelo número decimal sem colisão de escopos.
    let (ids, chave) = match ids_por_nup(banco, instalacao, cenario, &numero) {
        Ok(ids) if !ids.is_empty() => (ids, "id_protocolo"),
        Ok(_) if numero.bytes().all(|b| b.is_ascii_digit()) => {
            match ids_da_pesquisa_por_numero(banco, instalacao, cenario, &numero) {
                Ok(ids) => (ids, "id_documento"),
                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        Ok(_) => (Vec::new(), "id_protocolo"),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    match ids.as_slice() {
        // SQLite parcial não prova a inexistência do NUP/documento.
        [] => {
            let excluido = iesei::banco_cassettes::ler(banco, instalacao, cenario)
                .ok()
                .flatten()
                .is_some_and(|controle| {
                    matches!(
                        iesei::processo_excluido::confirma_nup(
                            banco,
                            instalacao,
                            cenario,
                            &numero,
                            controle.unidade.as_str(),
                        ),
                        Ok(true)
                    )
                });
            if excluido {
                Resposta::html(
                    r#"<html><body><div class="pesquisaSemResultado">Nenhum resultado encontrado.</div></body></html>"#
                        .to_owned(),
                )
            } else {
                Resposta::nova(Estado::DadosInsuficientes)
            }
        }
        [id] => Resposta::redirecionar(format!(
            "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisa_rapida&{chave}={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "c".repeat(64)
        )),
        _ => Resposta::nova(Estado::RequisicaoInvalida),
    }
}

/// Página HTML da mesma pesquisa servida pela interface Web observada,
/// reconstruída do estado (não de uma cópia de HTML de cassette).
fn formulario_de_pesquisa(
    unidade: &str,
    termo: &str,
    texto_numero_nome: (&str, &str, &str, &str, &str, &str),
    conteudo: &str,
    periodo: Option<iesei::pesquisa_processo::Criterios<'_>>,
    tipos: &[(String, String)],
    contato: (&str, &str),
) -> String {
    let (q, numero_proprio, nome_na_arvore, tipo_documental, descricao_doc, observacao_doc) =
        texto_numero_nome;
    let gerados = if tipo_documental == "externos" {
        ""
    } else {
        " checked"
    };
    let externos = if tipo_documental == "gerados" {
        ""
    } else {
        " checked"
    };
    let hash = "c".repeat(64);
    let (id_contato, rotulo) = (crate::escapar(contato.0), crate::escapar(contato.1));
    let marcado = |papel| {
        if periodo.is_some_and(|p| p.papel.split(',').any(|v| v == papel)) {
            " checked"
        } else {
            ""
        }
    };
    let interessado = marcado("interessado");
    let remetente = marcado("remetente");
    let destinatario = marcado("destinatario");
    let (p, d, de, ate) = match periodo {
        Some(periodo) => (
            " checked",
            "",
            crate::escapar(periodo.de),
            crate::escapar(periodo.ate),
        ),
        None => ("", " checked", String::new(), String::new()),
    };
    let descricao = crate::escapar(periodo.map_or(descricao_doc, |p| p.descricao));
    let observacao = crate::escapar(periodo.map_or(observacao_doc, |p| p.observacao));
    let mut opcoes = String::from("<option value=''></option>");
    for (id, nome) in tipos {
        let selecionado = if periodo.is_some_and(|p| p.tipo_id == id) {
            " selected"
        } else {
            ""
        };
        let _ = write!(
            opcoes,
            "<option value='{}'{selecionado}>{}</option>",
            crate::escapar(id),
            crate::escapar(nome)
        );
    }
    format!(
        r#"<html><head><script>
        objAutoCompletarInteressadoRI1225 = new infraAjaxAutoCompletar('hdnIdContato','txtContato','controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={hash}');
        function navegar(inicio) {{
          document.getElementById('hdnInicio').value = inicio;
          document.getElementById('frmPesquisaProtocolo').submit();
        }}
        </script></head><body><a id="lnkInfraUnidade">{}</a>
        <form id="frmPesquisaProtocolo" name="frmPesquisaProtocolo" method="post"
        onsubmit="return onSubmitForm();"
        action="controlador.php?acao=protocolo_pesquisar&amp;acao_origem=protocolo_pesquisar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={hash}#ancoraBarraPesquisa">
        <input type="hidden" name="hdnInfraTipoPagina" id="hdnInfraTipoPagina" value="1"/>
        <button type="submit" name="sbmPesquisar" id="sbmPesquisar" value="Pesquisar">Pesquisar</button>
        <input type="radio" id="optProcessos" name="rdoPesquisarEm" value="P"{p}/>
        <input type="radio" id="optDocumentos" name="rdoPesquisarEm" value="D"{d}/>
        <input type="checkbox" id="chkSinDocumentosGerados" name="chkSinDocumentosGerados" value="S"{gerados}/>
        <input type="checkbox" id="chkSinDocumentosRecebidos" name="chkSinDocumentosRecebidos" value="S"{externos}/>
        <select multiple id="selOrgaoPesquisa" name="selOrgaoPesquisa[]">
        <option value="0" selected="selected">ORGAO</option></select>
        <input type="hidden" id="hdnIdUnidade" name="hdnIdUnidade" value=""/>
        <input type="hidden" id="hdnIdAssunto" name="hdnIdAssunto" value=""/>
        <input type="hidden" id="hdnIdAssinante" name="hdnIdAssinante" value=""/>
        <input type="hidden" id="hdnIdContato" name="hdnIdContato" value="{id_contato}"/>
        <input type="text" id="txtContato" name="txtContato" value="{rotulo}"/>
        <input type="checkbox" name="chkSinInteressado" id="chkSinInteressado" value="S"{interessado}/>
        <input type="checkbox" name="chkSinRemetente" id="chkSinRemetente" value="S"{remetente}/>
        <input type="checkbox" name="chkSinDestinatario" id="chkSinDestinatario" value="S"{destinatario}/>
        <input type="text" id="txtProtocoloPesquisa" name="txtProtocoloPesquisa" maxlength="50" value="{}"/>
        <input type="hidden" id="hdnIdUsuarioGerador1" name="hdnIdUsuarioGerador1" value=""/>
        <input type="hidden" id="hdnIdUsuarioGerador2" name="hdnIdUsuarioGerador2" value=""/>
        <input type="hidden" id="hdnIdUsuarioGerador3" name="hdnIdUsuarioGerador3" value=""/>
        <input type="text" id="q" name="q" value="{}"/>
        <input type="text" id="txtNumeroDocumentoPesquisa" name="txtNumeroDocumentoPesquisa" maxlength="50" value="{}"/>
        <input type="text" id="txtNomeArvoreDocumentoPesquisa" name="txtNomeArvoreDocumentoPesquisa" maxlength="50" value="{}"/>
        <input type="text" name="txtDescricaoPesquisa" id="txtDescricaoPesquisa" maxlength="250" value="{descricao}"/>
        <input type="text" name="txtObservacaoPesquisa" id="txtObservacaoPesquisa" maxlength="250" value="{observacao}"/>
        <select id="selTipoProcedimentoPesquisa" name="selTipoProcedimentoPesquisa">{opcoes}</select>
        <input type="text" name="txtDataInicio" id="txtDataInicio" value="{de}"/>
        <input type="text" name="txtDataFim" id="txtDataFim" value="{ate}"/>
        <select name="selData" id="selData"><option value="I" selected>Inclusão</option>
        <option value="G">Geração</option></select>
        <div id="conteudo">{conteudo}</div>
        <input type="hidden" id="hdnInicio" name="hdnInicio" value="0"/>
        </form></body></html>"#,
        crate::escapar(unidade),
        crate::escapar(termo),
        crate::escapar(q),
        crate::escapar(numero_proprio),
        crate::escapar(nome_na_arvore)
    )
}

/// O número SEI exato recupera a mesma identidade já presente nas versões.
/// Identidades ausentes ou ambíguas não são convertidas em "sem resultado".
fn documento_exato(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    termo: &str,
) -> Resposta {
    if !termo.bytes().all(|b| b.is_ascii_digit()) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let Ok(ids) = ids_por_numero(banco, instalacao, cenario, termo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let [id] = ids.as_slice() else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(Some(documento)) = ler_documento(banco, instalacao, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    redirecionar_documento(&documento.id_procedimento, id)
}

fn redirecionar_documento(id_procedimento: &str, id_documento: &str) -> Resposta {
    Resposta::redirecionar(format!(
        "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisar&id_procedimento={id_procedimento}&id_documento={id_documento}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    ))
}
fn campo_opcional(corpo: &str, nome: &str, padrao: &str) -> Option<String> {
    match corpo
        .split('&')
        .filter(|par| par.split('=').next() == Some(nome))
        .count()
    {
        0 => Some(padrao.to_owned()),
        1 => super::documentos::campo_formulario_unico(corpo, nome),
        _ => None,
    }
}

/// Hipótese sintética de busca processual por tipo e/ou período.
/// Não usa a tabela documental nem deduz zero da ausência de observação.
fn periodo_processual(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &iesei::observacao::UnidadeExibida,
) -> Resposta {
    use iesei::pesquisa_processo::{
        Coorte, Criterios, CriteriosComOrgaos, coorte_com_orgaos, tipos,
    };
    let campo = |nome: &str| campo_opcional(corpo, nome, "");
    let (Some(descricao), Some(observacao)) = (
        campo("txtDescricaoPesquisa"),
        campo("txtObservacaoPesquisa"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if [&descricao, &observacao].iter().any(|texto| {
        !texto.is_empty()
            && (texto.trim().is_empty()
                || texto.chars().any(char::is_control)
                || texto.encode_utf16().count() > 250)
    }) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let (Some(de), Some(ate), Some(tipo)) = (
        campo("txtDataInicio"),
        campo("txtDataFim"),
        campo("selTipoProcedimentoPesquisa"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(deslocamento) = campo("hdnInicio").and_then(|s| s.parse::<u64>().ok()) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (id, rotulo, papel) = match contato::criterio(corpo, banco, instalacao, cenario, unidade) {
        Ok(contato) => contato,
        Err(estado) => return Resposta::nova(estado),
    };
    let Ok(catalogo) = iesei::pesquisa_processo::listar_orgaos(banco, instalacao, cenario, unidade)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let ids = match orgaos::selecionados(corpo, &catalogo) {
        Ok(ids) => ids,
        Err(estado) => return Resposta::nova(estado),
    };
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    if (tipo.is_empty()
        && de.is_empty()
        && ate.is_empty()
        && id.is_empty()
        && descricao.is_empty()
        && observacao.is_empty()
        && !orgaos::restringe(&catalogo, &ids))
        || campo("txtProtocoloPesquisa").as_deref() != Some("")
        || campo("q").as_deref() != Some("")
        || campo("txtNumeroDocumentoPesquisa").as_deref() != Some("")
        || campo("txtNomeArvoreDocumentoPesquisa").as_deref() != Some("")
        || campo("chkSinConsiderarDocumentos").as_deref() != Some("")
        || [
            "hdnIdAssunto",
            "hdnIdUnidade",
            "hdnIdAssinante",
            "hdnIdUsuarioGerador1",
            "hdnIdUsuarioGerador2",
            "hdnIdUsuarioGerador3",
        ]
        .iter()
        .any(|nome| campo(nome).as_deref() != Some(""))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(tipos) = tipos(banco, instalacao, cenario, unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if !tipo.is_empty() && !tipos.iter().any(|(id, _)| id == &tipo) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let periodo = Criterios {
        tipo_id: &tipo,
        de: &de,
        ate: &ate,
        id_contato: &id,
        papel,
        descricao: &descricao,
        observacao: &observacao,
    };
    let criterios = CriteriosComOrgaos {
        base: periodo,
        orgaos: &ids,
    };
    let resposta = |conteudo: &str| {
        Resposta::html(orgaos::renderizar(
            formulario_de_pesquisa(
                unidade.as_str(),
                "",
                ("", "", "", "ambos", "", ""),
                conteudo,
                Some(periodo),
                &tipos,
                (&id, &rotulo),
            ),
            &catalogo,
            &ids,
        ))
    };
    match coorte_com_orgaos(banco, instalacao, cenario, unidade, criterios) {
        Ok(Coorte::Positiva) => {
            match processos::pagina(banco, instalacao, cenario, unidade, criterios, deslocamento) {
                Ok(Some(html)) => resposta(&html),
                _ => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        Ok(Coorte::Vazia) if deslocamento == 0 => {
            resposta("<div class='pesquisaSemResultado'>Nenhum resultado encontrado.</div>")
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Pesquisa por protocolo na forma documento. Estado desconhecido retorna
/// 503, nunca `sem_resultado` por omissão de registro no SQLite.
#[must_use]
pub fn responder_pesquisa(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !eh_controlador_sei(alvo) || parametro_unico(alvo, "acao") != Some("protocolo_pesquisar") {
        return despachar(metodo, alvo);
    }
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let escopo = iesei::pesquisa_avancada::Escopo {
        instalacao,
        cenario,
        unidade: &controle.unidade,
    };
    match metodo {
        "GET" => {
            let Ok(tipos) =
                iesei::pesquisa_processo::tipos(banco, instalacao, cenario, &controle.unidade)
            else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let Ok(catalogo) = iesei::pesquisa_processo::listar_orgaos(
                banco,
                instalacao,
                cenario,
                &controle.unidade,
            ) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let padrao: Vec<_> = catalogo
                .iter()
                .filter(|o| o.selecionado)
                .map(|o| o.id.as_str())
                .collect();
            let html = orgaos::renderizar(
                formulario_de_pesquisa(
                    controle.unidade.as_str(),
                    "",
                    ("", "", "", "ambos", "", ""),
                    "",
                    None,
                    &tipos,
                    ("", ""),
                ),
                &catalogo,
                &padrao,
            );
            avancada::publicar(html, banco, escopo, None)
                .and_then(|html| {
                    let documental = iesei::pesquisa_avancada_documental::oferece(banco, escopo)?;
                    if documental || iesei::pesquisa_avancada::oferece_restricao(banco, escopo)? {
                        Ok(avancada::publicar_restricao(html, false))
                    } else {
                        Ok(html)
                    }
                })
                .map_or_else(
                    |_| Resposta::nova(Estado::DadosInsuficientes),
                    Resposta::html,
                )
        }
        "POST" => {
            if let Some(resposta) = avancada::responder(corpo, banco, escopo) {
                return resposta;
            }
            if let Some(resposta) = avancada_documental::responder(corpo, banco, escopo) {
                return resposta;
            }
            if let Some(resposta) = contato_documental::responder(corpo, banco, escopo) {
                return resposta;
            }
            let radio = super::documentos::campo_formulario_unico(corpo, "rdoPesquisarEm");
            if avancada::excede_coorte_basica(corpo, radio.as_deref()) {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            if radio.as_deref() == Some("P") {
                match campo_opcional(corpo, "selSeriePesquisa", "") {
                    None => return Resposta::nova(Estado::RequisicaoInvalida),
                    Some(serie) if !serie.is_empty() => {
                        return Resposta::nova(Estado::DadosInsuficientes);
                    }
                    Some(_) => {}
                }
                if let Some(resposta) = protocolo_processual::responder(corpo, banco, escopo) {
                    return resposta;
                }
                return periodo_processual(corpo, banco, instalacao, cenario, &controle.unidade);
            }
            if corpo.split('&').any(|par| {
                par.split_once('=').is_some_and(|(nome, valor)| {
                    matches!(nome, "selOrgaoPesquisa%5B%5D" | "selOrgaoPesquisa[]") && valor != "0"
                })
            }) {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            pesquisa_documental(
                corpo,
                banco,
                instalacao,
                cenario,
                &controle.unidade,
                radio.as_deref(),
            )
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}

#[cfg(test)]
mod tests;
