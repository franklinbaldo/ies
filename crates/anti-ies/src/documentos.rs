//! Rotas de navegação e criação de documento no anti-IES (#246).
//! Modelo local sintético; HTML vem de SQLite, jamais de uma cassette congelada.
pub(crate) mod hipotese;
mod trabalho;
use super::{Estado, Resposta, eh_controlador_sei, escapar, parametro_unico};
use iesei::documentos_simulados::{self as modelo, ErroDocumentosSimulados};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;
use trabalho::pagina_do_processo;

fn id_da_rota<'a>(alvo: &'a str, nome: &str) -> Option<&'a str> {
    parametro_unico(alvo, nome).filter(|v| v.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn campo_formulario_unico(corpo: &str, nome: &str) -> Option<String> {
    let mut campos = corpo.split('&').filter_map(|campo| campo.split_once('='));
    let valor = campos.find(|(n, _)| *n == nome)?.1;
    let existe_repetido = corpo
        .split('&')
        .filter_map(|parte| parte.split_once('='))
        .filter(|(n, _)| *n == nome)
        .count()
        != 1;
    if existe_repetido {
        return None;
    }
    let mut bytes = Vec::new();
    let mut iter = valor.as_bytes().iter().copied();
    while let Some(byte) = iter.next() {
        match byte {
            b'+' => bytes.push(b' '),
            b'%' => {
                let a = iter.next()?;
                let b = iter.next()?;
                let digito = |c: u8| (c as char).to_digit(16);
                bytes.push(u8::try_from(digito(a)? * 16 + digito(b)?).ok()?);
            }
            c if c.is_ascii() => bytes.push(c),
            _ => return None,
        }
    }
    String::from_utf8(bytes).ok()
}

/// A descrição é opcional na CLI. Omitida equivale a texto vazio,
/// mas um campo apresentado duas vezes ou codificado incorretamente recusa.
fn descricao_do_cadastro(corpo: &str) -> Option<String> {
    if let Some(descricao) = campo_formulario_unico(corpo, "txtDescricao") {
        return Some(descricao);
    }
    (!corpo
        .split('&')
        .any(|campo| campo.split('=').next() == Some("txtDescricao")))
    .then(String::new)
}

pub(crate) fn erros_de_modelo(falha: &ErroDocumentosSimulados) -> Resposta {
    match falha {
        ErroDocumentosSimulados::ProcessoIndisponivel => Resposta::nova(Estado::NaoEncontrado),
        ErroDocumentosSimulados::TipoIndisponivel
        | ErroDocumentosSimulados::EntradaInvalida
        | ErroDocumentosSimulados::ProcessoNaoAbertoNaUnidade => {
            Resposta::nova(Estado::RequisicaoInvalida)
        }
        ErroDocumentosSimulados::Sqlite(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// A árvore de processo não deve tomar a rota de versões de documento.
pub(crate) fn eh_arvore_do_processo(alvo: &str) -> bool {
    eh_controlador_sei(alvo)
        && parametro_unico(alvo, "id_procedimento").is_some()
        && parametro_unico(alvo, "id_documento").is_none()
        && parametro_unico(alvo, "id_protocolo").is_none()
}

/// Rotas da criação: outras formas de `procedimento_visualizar`
/// continuam pertencendo ao leitor de versões, sem colisão por nome.
pub(crate) fn eh_rota_documentos(alvo: &str) -> bool {
    match parametro_unico(alvo, "acao") {
        Some("documento_escolher_tipo" | "documento_gerar" | "arvore_visualizar") => {
            eh_controlador_sei(alvo)
        }
        Some("procedimento_visualizar") => eh_arvore_do_processo(alvo),
        _ => false,
    }
}

/// A árvore é projetada dos documentos persistidos, não de HTML congelado.
/// A mesma leitura é usada antes e depois do POST criador da #246.
fn pagina_da_arvore(banco: &Connection, origem: &Instalacao, cenario: &str, id: &str) -> Resposta {
    let Ok(Some(processo)) = modelo::ler_processo(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    arvore_do_processo_cadastrado(banco, origem, cenario, &processo)
}

pub(crate) fn arvore_do_processo_cadastrado(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &modelo::Processo,
) -> Resposta {
    let id = &processo.id;
    let Ok(nos) = crate::documento_arvore::nos_do_processo(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let mut html =
        String::from("<html><head><script>\nvar Nos = new Array();\nvar NosAcoes = new Array();\n");
    let nup = escapar_js(&processo.nup);
    writeln!(
        html,
        "Nos[0] = new infraArvoreNo(\"PROCESSO\",\"{id}\",null,\
         \"controlador.php?acao=arvore_visualizar&id_procedimento={id}\",\
         \"ifrVisualizacao\",\"{nup}\",\"Processo simulado\",\
         \"svg/processo.svg\",\"svg/processo.svg\",\"svg/processo.svg\",\
         true,true,\"noVisitado\",null,\"noVisitado\",\"{nup}\");"
    )
    .expect("formatação String");
    let link = format!(
        "<a href=\"controlador.php?acao=documento_escolher_tipo&amp;id_procedimento={id}&amp;infra_hash={}\">Incluir Documento</a>",
        crate::protocolo_sintetico::INFRA_HASH
    );
    let unidade_html = escapar(&processo.unidade);
    let situacao = format!(
        "Processo aberto somente na unidade <a alt=\"{unidade_html}\" title=\"{unidade_html}\" class=\"ancoraSigla\">{unidade_html}</a>.<br />"
    );
    writeln!(html, "Nos[0].acoes = '{}';", escapar_js(&link)).expect("formatação String");
    html.push_str("Nos[0].src = '';\n");
    writeln!(html, "Nos[0].html = '{}';", escapar_js(&situacao)).expect("formatação String");
    html.push_str(&nos);
    html.push_str("</script></head><body><div id=\"divArvore\"></div></body></html>");
    Resposta::html(html)
}

/// Conteúdo do literal JS publicado no simulador, sem executar o script.
fn escapar_js(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn pagina_da_lista(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    mostrar_todos: bool,
) -> Resposta {
    if let Err(falha) = modelo::conferir_abertura(banco, origem, cenario, id) {
        return erros_de_modelo(&falha);
    }
    let Ok(tipos) = modelo::tipos(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    // A primeira tela simula a lista recente; o POST "Exibir todos" devolve
    // a lista completa sem criar documento nem modificar o SQLite.
    let tem_filtro = tipos.len() > 1;
    let hash = crate::protocolo_sintetico::INFRA_HASH; // Somente navegação sintética do simulador.
    let mut html = format!(
        "<html><head><script>function escolher(id) {{\
         document.getElementById('hdnIdSerie').value=id;\
         document.getElementById('frmDocumentoEscolherTipo').submit();\
         }}function exibirSeries(tipo) {{\
         document.getElementById('hdnFiltroSerie').value=tipo;\
         document.getElementById('frmDocumentoEscolherTipo').submit();\
         }}</script></head><body>\
         <form id='frmDocumentoEscolherTipo' method='post' \
         action='controlador.php?acao=documento_escolher_tipo&amp;id_procedimento={id}&amp;infra_hash={hash}'>\
         <input type='hidden' id='hdnIdSerie' name='hdnIdSerie' value=''>"
    );
    if tem_filtro {
        html.push_str("<input type='hidden' id='hdnFiltroSerie' name='hdnFiltroSerie' value='U'>");
    }
    html.push_str("</form><table id='tblSeries'>");
    for tipo in tipos
        .iter()
        .take(if mostrar_todos { tipos.len() } else { 1 })
    {
        write!(
            html,
            "<tr><td><a href='#' onclick='escolher({})'>{}</a></td></tr>",
            tipo.id,
            escapar(&tipo.nome)
        )
        .expect("formatação String");
    }
    html.push_str("</table>");
    if tem_filtro && !mostrar_todos {
        html.push_str(
            "<a id='ancExibirSeries' href='#' onclick=\"exibirSeries('T')\">Exibir todos</a>",
        );
    }
    html.push_str("</body></html>");
    Resposta::html(html)
}

pub(crate) fn cadastro(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    id_serie: &str,
    id_documento_origem: Option<&str>,
) -> Resposta {
    if let Err(falha) = modelo::conferir_abertura(banco, origem, cenario, id) {
        return erros_de_modelo(&falha);
    }
    let Ok(tipos) = modelo::tipos(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Some(tipo) = tipos.iter().find(|t| t.id == id_serie) else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    let hash = crate::protocolo_sintetico::INFRA_HASH; // Somente para a navegação no simulador.
    let (action, campos, nivel_padrao) = if let Some(documento) = id_documento_origem {
        let acao = crate::publicacao_documento::relacionada::GERAR;
        (
            format!(
                "controlador.php?acao={acao}&acao_origem={acao}&arvore=1&id_procedimento={id}&infra_hash={hash}"
            ),
            format!(
                "<input type='hidden' name='hdnIdDocumento' value='{documento}'>\
                     <input type='hidden' name='hdnIdProcedimento' value='{id}'>\
                     <input type='radio' id='optNenhum' name='rdoTextoInicial' value='N' checked>"
            ),
            " checked",
        )
    } else {
        (
            format!(
                "controlador.php?acao=documento_gerar&id_procedimento={id}&id_serie={id_serie}&infra_hash={hash}"
            ),
            String::new(),
            "",
        )
    };
    let mut resposta = Resposta::html(format!(
        "<html><head><script>function confirmarDados() {{ submeter(); }}\
         function submeter() {{ document.getElementById('hdnFlagDocumentoCadastro').value='2';\
         document.getElementById('frmDocumentoCadastro').submit(); }}</script></head><body>\
         <label id='lblSerieTitulo'>{}</label>\
         <form id='frmDocumentoCadastro' method='post' \
         action='{}'>\
         <input type='hidden' name='hdnIdSerie' value='{id_serie}'>\
         <input type='hidden' id='hdnFlagDocumentoCadastro' name='hdnFlagDocumentoCadastro' value='1'>\
         <input type='radio' id='optPublico' name='rdoNivelAcesso' value='0'{nivel_padrao}>\
         <input type='text' id='txtDescricao' name='txtDescricao'>\
         <input type='text' id='txtNumero' name='txtNumero' maxlength='50'>\
         <input type='text' id='txtNomeArvore' name='txtNomeArvore' maxlength='50'>\
         <textarea id='txaObservacoes' name='txaObservacoes'></textarea>\
         {campos}</form><button type='button' id='btnSalvar' name='btnSalvar' onclick='confirmarDados()'>Salvar</button></body></html>",
        escapar(&tipo.nome),
        escapar(&action),
    ));
    if id_documento_origem.is_some() {
        return resposta;
    }
    resposta.corpo =
        resposta
            .corpo
            .replacen("</form>", &format!("{}</form>", hipotese::campos_form()), 1);
    resposta.corpo = resposta.corpo.replacen(
        "</head>",
        &format!("<script>{}</script></head>", hipotese::script_ajax(hash)),
        1,
    );
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, origem, cenario) else {
        return resposta;
    };
    let Ok(textos) = modelo::textos_padrao(banco, origem, cenario, controle.unidade.as_str())
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if !textos.is_empty() {
        resposta.corpo = resposta.corpo.replacen(
            "</form>",
            "<input type='radio' name='rdoTextoInicial' value='N' checked>\
             <input type='radio' name='rdoTextoInicial' value='T'>\
             <input type='radio' name='rdoTextoInicial' value='D'>\
             <input type='text' name='txtProtocoloDocumentoTextoBase' maxlength='7'>\
             <input type='hidden' name='hdnIdDocumentoTextoBase'>\
             <input type='text' name='txtTextoPadrao'>\
             <input type='hidden' name='hdnIdTextoPadrao'></form>",
            1,
        );
        let script = format!(
            "<script>\nobjAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','controlador_ajax.php?acao_ajax=texto_padrao_auto_completar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={hash}');\n</script></head>"
        );
        resposta.corpo = resposta.corpo.replacen("</head>", &script, 1);
    }
    resposta
}

/// Hipótese sintética: autocomplete UTF-8 da unidade exibida no Controle R.
pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let caminho = alvo.split_once('?').map_or(alvo, |(caminho, _)| caminho);
    if !caminho.ends_with("/controlador_ajax.php") {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(termo) =
        campo_formulario_unico(corpo, "palavras_pesquisa").filter(|texto| !texto.trim().is_empty())
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, origem, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(textos) = modelo::textos_padrao(banco, origem, cenario, controle.unidade.as_str())
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let termo = termo.to_lowercase();
    let mut xml = String::from("<?xml version='1.0' encoding='UTF-8'?><itens>");
    for texto in textos {
        if texto.nome.to_lowercase().contains(&termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'></item>",
                escapar(&texto.id),
                escapar(&texto.nome)
            )
            .expect("formatação String");
        }
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "application/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

/// GET navega; POST altera apenas o estado SQLite da simulação.
/// Tipos, identidade e documentos pertencem ao mesmo cenário/instalação.
pub(crate) fn atender(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !eh_controlador_sei(alvo) {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    let Some(acao) = parametro_unico(alvo, "acao") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if !matches!(
        acao,
        "documento_gerar"
            | "documento_escolher_tipo"
            | "procedimento_trabalhar"
            | "procedimento_visualizar"
            | "arvore_visualizar"
    ) {
        return Resposta::nova(Estado::NaoImplementado);
    }
    let id_procedimento = id_da_rota(alvo, "id_procedimento");
    let id_protocolo = id_da_rota(alvo, "id_protocolo");
    let id = match (id_procedimento, id_protocolo) {
        (Some(id), None) => id,
        (None, Some(id)) if acao == "procedimento_trabalhar" => id,
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    match (acao, metodo) {
        ("procedimento_trabalhar" | "arvore_visualizar", "GET") => {
            pagina_do_processo(banco, origem, cenario, id)
        }
        ("procedimento_visualizar", "GET") => pagina_da_arvore(banco, origem, cenario, id),
        ("documento_escolher_tipo", "GET") => pagina_da_lista(banco, origem, cenario, id, false),
        ("documento_escolher_tipo", "POST") => {
            // Um filtro T pede a lista inteira; a escolha de série continua
            // sendo uma operação de navegação diferente da criação.
            let filtro_presente = corpo
                .split('&')
                .filter_map(|campo| campo.split_once('='))
                .any(|(nome, _)| nome == "hdnFiltroSerie");
            let filtro = campo_formulario_unico(corpo, "hdnFiltroSerie");
            if filtro_presente && filtro.is_none() {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            match filtro.as_deref() {
                Some("T") => {
                    if campo_formulario_unico(corpo, "hdnIdSerie")
                        .is_some_and(|serie| !serie.is_empty())
                    {
                        return Resposta::nova(Estado::RequisicaoInvalida);
                    }
                    return pagina_da_lista(banco, origem, cenario, id, true);
                }
                None | Some("U") => {}
                _ => return Resposta::nova(Estado::RequisicaoInvalida),
            }
            let Some(serie) = campo_formulario_unico(corpo, "hdnIdSerie") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if serie.is_empty() || !serie.bytes().all(|b| b.is_ascii_digit()) {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            // A mesma conferencia do cadastro valida processo e serie.
            let resposta = cadastro(banco, origem, cenario, id, &serie, None);
            if resposta.estado != Estado::Ok {
                return resposta;
            }
            Resposta::redirecionar(format!(
                "controlador.php?acao=documento_gerar&id_procedimento={id}&id_serie={serie}&infra_hash={}",
                crate::protocolo_sintetico::INFRA_HASH
            ))
        }
        ("documento_gerar", "GET") => {
            let Some(serie) = id_da_rota(alvo, "id_serie") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            cadastro(banco, origem, cenario, id, serie, None)
        }
        ("documento_gerar", "POST") => {
            let Some(serie) = id_da_rota(alvo, "id_serie") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if campo_formulario_unico(corpo, "hdnIdSerie").as_deref() != Some(serie)
                || campo_formulario_unico(corpo, "hdnFlagDocumentoCadastro").as_deref() != Some("2")
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            let Some((nivel, hipotese_escolhida)) = hipotese::extrair_do_post(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if let Err(estado) = trabalho::validar_texto_inicial(corpo, banco, origem, cenario) {
                return Resposta::nova(estado);
            }
            let Some(descricao) = descricao_do_cadastro(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match modelo::criar(banco, origem, cenario, id, serie, &descricao) {
                Ok(novo) => {
                    let hipotese_ref = hipotese_escolhida
                        .as_ref()
                        .map(|(h_id, h_nome)| (h_id.as_str(), *h_nome));
                    if iesei::documento_nivel::gravar(
                        banco,
                        origem,
                        cenario,
                        'I',
                        novo.id,
                        nivel,
                        hipotese_ref,
                    )
                    .is_err()
                    {
                        return Resposta::nova(Estado::DadosInsuficientes);
                    }
                    Resposta::redirecionar(format!(
                        "controlador.php?acao=arvore_visualizar&id_procedimento={id}&id_documento={}",
                        novo.id,
                    ))
                }
                Err(falha) => erros_de_modelo(&falha),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
