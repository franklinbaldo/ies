//! Criacao de processos em SQLite efemero: lista, cadastro, POST unico e
//! projecoes de processo/propriedades, sem acessar SEI externo.
//! A forma das telas e hipotese revisavel; o ID/NUP tem fonte unica no banco.
use crate::{
    Estado, Resposta, controlar, escapar, escopo_da_unidade as escopo, parametro_unico,
    protocolo_sintetico,
};
use iesei::criacao_processo::{self, Criado, TipoDeProcesso};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

mod alteracao;
mod assuntos;
mod assuntos_pen3;
mod cadastro_goias;
mod composta;
pub(crate) use assuntos::{
    CATALOGO_SINTETICO as ASSUNTOS_SINTETICOS, autocompletar as autocompletar_assunto,
};
mod interessados;
pub(crate) use interessados::autocompletar as autocompletar_interessado;
mod hipotese;
mod prioridade;
pub(crate) use hipotese::{consultar as consultar_hipotese, nome as nome_hipotese};

const HASH: &str = protocolo_sintetico::INFRA_HASH;

/// Um cenario sem tipos observados nao anuncia criacao no menu.
fn acrescentar_menu(
    resposta: Resposta,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok {
        return resposta;
    }
    match criacao_processo::listar(banco, instalacao, cenario) {
        Ok(Some(_)) => {
            let mut resposta = resposta;
            if resposta.corpo.contains("</body>") {
                let contexto =
                    escopo::do_alvo(alvo).map_or_else(String::new, escopo::Escopo::query_html);
                let link = format!(
                    "<a href='controlador.php?acao=procedimento_escolher_tipo{contexto}&amp;infra_hash={HASH}'>Iniciar Processo</a>"
                );
                resposta.corpo = resposta
                    .corpo
                    .replacen("</body>", &format!("{link}</body>"), 1);
            }
            resposta
        }
        Ok(None) => resposta,
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn tela_de_tipos(tipos: &[TipoDeProcesso], contexto: escopo::Html) -> Resposta {
    let escopo::Html { query, unidade } = contexto;
    let unidade_html = unidade.map_or_else(String::new, |unidade| {
        format!("<a id='lnkInfraUnidade'>{}</a>", escapar(&unidade))
    });
    let mut html = format!(
        "<html><body>{unidade_html}<form id='frmProcedimentoEscolherTipo' method='post' \
         action='controlador.php?acao=procedimento_escolher_tipo{query}&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnIdTipoProcedimento' value=''>\
         <input type='hidden' name='hdnFiltroTipoProcedimento' value='U'>\
         </form><button onclick=\"exibirTiposProcedimento('U')\">Todos</button>\
         <table id='tblTipoProcedimento'><tbody>"
    );
    for tipo in tipos {
        write!(
            html,
            "<tr><td><a class='ancoraOpcao' href='controlador.php?acao=procedimento_gerar&amp;id_tipo_procedimento={}&amp;infra_hash={HASH}'>{}</a></td></tr>",
            escapar(&tipo.id),
            escapar(&tipo.nome)
        )
        .expect("formatação String");
    }
    html.push_str("</tbody></table></body></html>");
    Resposta::html(html)
}

fn cadastro(tipo: &TipoDeProcesso) -> Resposta {
    Resposta::html(format!(
        "<html><body><form id='frmProcedimentoCadastro' method='post' \
         action='controlador.php?acao=procedimento_gerar&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnIdTipoProcedimento' value='{}'>\
         <input type='hidden' name='hdnFlagProcedimentoCadastro' value='0'>\
         <input type='hidden' name='hdnAssuntos' value=''>\
         <input type='text' name='txtDescricao' maxlength='250' value=''>\
         <textarea id='txaObservacoes' name='txaObservacoes'></textarea>\
         <input type='radio' name='rdoNivelAcesso' value='0' checked>\
         <input type='radio' id='optRestrito' name='rdoNivelAcesso' value='1'>\
         <select name='selAssuntos'><option value='{}'>{}</option></select>\
         <select name='selHipoteseLegal'><option value='31'>Base Legal Teste</option></select>\
         {}\
         </form><script>\nobjAjaxHipoteseLegal = new infraAjaxMontarSelect('selHipoteseLegal','controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal&infra_hash={HASH}');\nobjAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223&infra_hash={HASH}');\n</script></body></html>",
        escapar(&tipo.id),
        escapar(&tipo.id_assunto),
        escapar(&tipo.assunto),
        prioridade::select_html(None),
    ))
}

fn campo_unico<'a>(campos: &'a [(String, String)], nome: &str) -> Option<&'a str> {
    let mut valores = campos.iter().filter(|(chave, _)| chave == nome);
    let (_, valor) = valores.next()?;
    valores.next().is_none().then_some(valor.as_str())
}

/// Inspeciona exclusivamente o corpo form-urlencoded; rejeita duplicidade,
/// codificacao malformada e campos faltantes antes de tocar no banco.
fn campos_do_formulario(corpo: &str) -> Option<Vec<(String, String)>> {
    campos_do_formulario_com_codificacao(corpo, false)
}

fn campos_do_formulario_com_codificacao(
    corpo: &str,
    latin1: bool,
) -> Option<Vec<(String, String)>> {
    if corpo.len() > 16_384 {
        return None;
    }
    let decodificar = if latin1 {
        crate::processo_envio::decodificar_formulario_latin1
    } else {
        crate::processo_envio::decodificar_formulario
    };
    corpo
        .split('&')
        .map(|parte| {
            let (nome, valor) = parte.split_once('=')?;
            Some((decodificar(nome)?, decodificar(valor)?))
        })
        .collect()
}

fn confirmar(corpo: &str, banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Resposta {
    let goias = cadastro_goias::da_instalacao(instalacao);
    let Some(campos) = campos_do_formulario_com_codificacao(corpo, goias) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (Some(id_tipo), Some(especificacao), Some("2"), Some("0"), Some(assunto)) = (
        campo_unico(&campos, "hdnIdTipoProcedimento"),
        campo_unico(&campos, "txtDescricao"),
        campo_unico(&campos, "hdnFlagProcedimentoCadastro"),
        campo_unico(&campos, "rdoNivelAcesso"),
        campo_unico(&campos, "hdnAssuntos"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if goias && !cadastro_goias::confere_envio(&campos, id_tipo) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if campos
        .iter()
        .any(|(nome, valor)| nome == "hdnInteressadosProcedimento" && !valor.is_empty())
    {
        // Resolucao de interessados nao faz parte desta fatia.
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(prioridade) = prioridade::resolver_enviada(campo_unico(&campos, "selTipoPrioridade"))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if goias && prioridade.is_some() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let observacoes = if campos.iter().any(|(n, _)| n == "txaObservacoes") {
        let Some(obs) = campo_unico(&campos, "txaObservacoes")
            .filter(|o| !o.contains('\0') && o.encode_utf16().count() <= 1000)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        obs.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        String::new()
    };
    let tipo = match criacao_processo::consultar(banco, instalacao, cenario, id_tipo) {
        Ok(Some(tipo)) => tipo,
        Ok(None) => return Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    let Some(assuntos_extras) =
        assuntos::validar_lupa(instalacao, &tipo.id_assunto, &tipo.assunto, assunto)
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let unidade = match iesei::banco_cassettes::ler(banco, instalacao, cenario) {
        Ok(Some(controle)) => controle.unidade.as_str().to_owned(),
        Ok(None) | Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    match criacao_processo::criar_com_metadados(
        banco,
        instalacao,
        cenario,
        id_tipo,
        especificacao,
        &unidade,
        &assuntos_extras,
        &observacoes,
    ) {
        Ok(criado) => {
            if let Some(prio) = prioridade
                && criacao_processo::definir_prioridade(
                    banco,
                    instalacao,
                    cenario,
                    &criado.id_procedimento,
                    Some(prio),
                )
                .is_err()
            {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            Resposta::redirecionar(format!(
                "controlador.php?acao=procedimento_trabalhar&id_procedimento={}&infra_hash={HASH}",
                criado.id_procedimento
            ))
        }
        Err(criacao_processo::ErroCriacaoProcesso::DadoInvalido) => {
            Resposta::nova(Estado::RequisicaoInvalida)
        }
        Err(criacao_processo::ErroCriacaoProcesso::Sqlite(_)) => {
            Resposta::nova(Estado::DadosInsuficientes)
        }
    }
}

/// Projeta propriedades somente de um processo realmente criado no SQLite.
/// A leitura do IES confere NUP, tipo, descricao e nivel nesta mesma identidade.
#[cfg(test)]
fn propriedades_html(criado: &Criado, tipos: &[TipoDeProcesso]) -> Resposta {
    propriedades_html_com_contexto(criado, tipos, "")
}

fn propriedades_html_com_contexto(
    criado: &Criado,
    tipos: &[TipoDeProcesso],
    contexto: &str,
) -> Resposta {
    let p = escapar(&criado.id_procedimento);
    let nup = escapar(&criado.nup);
    let tipo_id = escapar(&criado.id_tipo);
    let tipo = escapar(&criado.tipo);
    let mut opcoes_tipo = format!("<option value='{tipo_id}' selected>{tipo}</option>");
    for outro in tipos.iter().filter(|t| t.id != criado.id_tipo) {
        write!(
            opcoes_tipo,
            "<option value='{}'>{}</option>",
            escapar(&outro.id),
            escapar(&outro.nome)
        )
        .expect("formatação String");
    }
    let mut assuntos = String::new();
    for assunto in &criado.assuntos {
        write!(
            assuntos,
            "<option value='{}'>{}</option>",
            escapar(&assunto.id),
            escapar(&assunto.rotulo)
        )
        .expect("formatação String");
    }
    let mut interessados = String::new();
    for interessado in &criado.interessados {
        write!(
            interessados,
            "<option value='{}'>{}</option>",
            escapar(&interessado.id),
            escapar(&interessado.nome)
        )
        .expect("formatação String");
    }
    // HTML descarta a primeira quebra após <textarea>; preservar a quebra
    // inicial do dado, se houver, e deixar o parser normalizar CRLF/CR.
    let mut observacoes = escapar(&criado.observacoes);
    if criado.observacoes.starts_with(['\r', '\n']) {
        observacoes.insert(0, '\n');
    }
    let descricao = escapar(&criado.especificacao);
    let (publico, restrito, hipotese) = match (
        criado.nivel,
        criado.hipotese_id.as_deref(),
        criado.hipotese_nome.as_deref(),
    ) {
        (0, None, None) => (
            " checked",
            "",
            "<option value='null' selected>Selecione</option>".to_owned(),
        ),
        (1, Some(id), Some(nome)) => (
            "",
            " checked",
            format!(
                "<option value='null'>Selecione</option><option value='{}' selected>{}</option>",
                escapar(id),
                escapar(nome)
            ),
        ),
        _ => return Resposta::nova(Estado::DadosInsuficientes),
    };
    let prioridade_html = prioridade::select_html(criado.prioridade_id.as_deref());
    // Data fixa do relógio sintético (mesmo ano do NUP simulado).
    Resposta::html(format!(
        "<html><body><form id='frmProcedimentoCadastro' method='post' \
         action='controlador.php?acao=procedimento_alterar&amp;id_procedimento={p}{contexto}&amp;infra_hash={HASH}'>\
         <input type='hidden' id='hdnProtocoloFormatado' name='hdnProtocoloFormatado' value='{nup}'>\
         <input type='hidden' id='hdnIdProcedimento' name='hdnIdProcedimento' value='{p}'>\
         <input type='hidden' id='hdnIdTipoProcedimento' name='hdnIdTipoProcedimento' value='{tipo_id}'>\
         <input type='hidden' id='hdnDtaGeracao' name='hdnDtaGeracao' value='01/01/2026'>\
         <input type='hidden' id='hdnFlagProcedimentoCadastro' name='hdnFlagProcedimentoCadastro' value='1'>\
         <input type='hidden' id='hdnSinIndividual' name='hdnSinIndividual' value='N'>\
         <select id='selTipoProcedimento' name='selTipoProcedimento'>{opcoes_tipo}</select>\
         {prioridade_html}\
         <input type='text' id='txtDescricao' name='txtDescricao' value='{descricao}'>\
         <input type='hidden' id='hdnAssuntos' name='hdnAssuntos' value=''>\
         <input type='hidden' id='hdnInteressadosProcedimento' name='hdnInteressadosProcedimento' value=''>\
         <input type='text' id='txtAssunto' name='txtAssunto' value=''>\
         <select id='selAssuntos' name='selAssuntos' multiple>{assuntos}</select>\
         <input type='text' id='txtInteressadoProcedimento' name='txtInteressadoProcedimento' value=''>\
         <select id='selInteressadosProcedimento' name='selInteressadosProcedimento' multiple>{interessados}</select>\
         <textarea id='txaObservacoes' name='txaObservacoes'>{observacoes}</textarea>\
         <input type='radio' name='rdoNivelAcesso' id='optPublico' value='0'{publico}>\
         <input type='radio' name='rdoNivelAcesso' id='optRestrito' value='1'{restrito}>\
         <select id='selHipoteseLegal' name='selHipoteseLegal'>{hipotese}</select>\
         </form><script>\nobjAjaxHipoteseLegal = new infraAjaxMontarSelect('selHipoteseLegal','controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal&infra_hash={HASH}');\nobjAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223&infra_hash={HASH}');\nobjAutoCompletarInteressadoRI1225 = new infraAjaxAutoCompletar('hdnIdInteressadoProcedimento','txtInteressadoProcedimento','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&infra_hash={HASH}');\n</script></body></html>"
    ))
}

pub(crate) fn propriedades(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let contexto = escopo::do_alvo(alvo).map_or_else(String::new, escopo::Escopo::query_html);
    let alteracao =
        metodo == "POST" && parametro_unico(alvo, "acao") == Some("procedimento_alterar");
    if metodo != "GET" && !alteracao {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match criacao_processo::ler_criado(banco, instalacao, cenario, id) {
        Ok(Some(criado)) if alteracao => {
            alteracao::alterar_cadastro(alvo, corpo, banco, instalacao, cenario, &criado)
        }
        Ok(Some(criado))
            if assuntos_pen3::da_instalacao(instalacao)
                && criado.nivel == 0
                && criado.interessados.is_empty()
                && criado.observacoes.is_empty() =>
        {
            assuntos_pen3::formulario(&criado, &contexto)
        }
        Ok(Some(criado)) => match criacao_processo::listar(banco, instalacao, cenario) {
            Ok(tipos) => propriedades_html_com_contexto(
                &criado,
                tipos.as_deref().unwrap_or_default(),
                &contexto,
            ),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        },
        Ok(None) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Lista por GET, e permite uma unica escrita de cadastro pela CLI.
pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    match (metodo, parametro_unico(alvo, "acao")) {
        ("GET", Some("procedimento_escolher_tipo")) => {
            match criacao_processo::listar(banco, instalacao, cenario) {
                Ok(Some(tipos)) => {
                    let escopo = escopo::do_alvo(alvo);
                    let unidade = if escopo.is_some() {
                        match iesei::banco_cassettes::ler(banco, instalacao, cenario) {
                            Ok(Some(controle)) => Some(controle.unidade),
                            _ => return Resposta::nova(Estado::DadosInsuficientes),
                        }
                    } else {
                        None
                    };
                    tela_de_tipos(
                        &tipos,
                        escopo::html(escopo, unidade.as_ref().map(|u| u.as_str())),
                    )
                }
                Ok(None) | Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        ("GET", Some("procedimento_gerar")) => {
            let Some(id) = parametro_unico(alvo, "id_tipo_procedimento") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match criacao_processo::consultar(banco, instalacao, cenario, id) {
                Ok(Some(tipo)) if cadastro_goias::da_instalacao(instalacao) => {
                    cadastro_goias::formulario(&tipo)
                }
                Ok(Some(tipo)) => cadastro(&tipo),
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        ("POST", Some("procedimento_gerar")) => confirmar(corpo, banco, instalacao, cenario),
        ("GET" | "POST", _) => Resposta::nova(Estado::NaoImplementado),
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}

/// Rota do Controle com menu derivado da tabela de tipos.
pub(crate) fn controle_com_menu(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    crate::blocos::acrescentar_menu(
        crate::prazo_processo::acrescentar_menu(
            acrescentar_menu(
                controlar(metodo, alvo, banco, instalacao, cenario),
                alvo,
                banco,
                instalacao,
                cenario,
            ),
            banco,
            instalacao,
            cenario,
        ),
        alvo,
        banco,
        instalacao,
        cenario,
    )
}

#[cfg(test)]
#[path = "processo_criacao/tests_assuntos.rs"]
mod tests_assuntos;
