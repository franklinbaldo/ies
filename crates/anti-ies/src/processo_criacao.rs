//! Criacao de processos em SQLite efemero: lista, cadastro, POST unico e
//! projecoes de processo/propriedades, sem acessar SEI externo.
//! A forma das telas e hipotese revisavel; o ID/NUP tem fonte unica no banco.
use crate::{Estado, Resposta, controlar, escapar, parametro_unico, protocolo_sintetico};
use iesei::criacao_processo::{self, Criado, TipoDeProcesso};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const HASH: &str = protocolo_sintetico::INFRA_HASH;

/// Um cenario sem tipos observados nao anuncia criacao no menu.
pub(crate) fn acrescentar_menu(
    resposta: Resposta,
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
                let link = format!(
                    "<a href='controlador.php?acao=procedimento_escolher_tipo&amp;infra_hash={HASH}'>Iniciar Processo</a>"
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

fn tela_de_tipos(tipos: &[TipoDeProcesso]) -> Resposta {
    let mut html = format!(
        "<html><body><form id='frmProcedimentoEscolherTipo' method='post' \
         action='controlador.php?acao=procedimento_escolher_tipo&amp;infra_hash={HASH}'>\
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
         <input type='radio' name='rdoNivelAcesso' value='0' checked>\
         <input type='radio' name='rdoNivelAcesso' value='1'>\
         <select name='selAssuntos'><option value='{}'>{}</option></select>\
         <select name='selHipoteseLegal'><option value='31'>Base Legal Teste</option></select>\
         </form></body></html>",
        escapar(&tipo.id),
        escapar(&tipo.id_assunto),
        escapar(&tipo.assunto),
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
    if corpo.len() > 16_384 {
        return None;
    }
    corpo
        .split('&')
        .map(|parte| {
            let (nome, valor) = parte.split_once('=')?;
            Some((
                crate::processo_envio::decodificar_formulario(nome)?,
                crate::processo_envio::decodificar_formulario(valor)?,
            ))
        })
        .collect()
}

fn confirmar(corpo: &str, banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Resposta {
    let Some(campos) = campos_do_formulario(corpo) else {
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
    if campos
        .iter()
        .any(|(nome, valor)| nome == "hdnInteressadosProcedimento" && !valor.is_empty())
    {
        // Resolucao de interessados nao faz parte desta fatia.
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let tipo = match criacao_processo::consultar(banco, instalacao, cenario, id_tipo) {
        Ok(Some(tipo)) => tipo,
        Ok(None) => return Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    if assunto != format!("{}±{}", tipo.id_assunto, tipo.assunto) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let unidade = match iesei::banco_cassettes::ler(banco, instalacao, cenario) {
        Ok(Some(controle)) => controle.unidade.as_str().to_owned(),
        Ok(None) | Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    match criacao_processo::criar(banco, instalacao, cenario, id_tipo, especificacao, &unidade) {
        Ok(criado) => Resposta::redirecionar(format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento={}&infra_hash={HASH}",
            criado.id_procedimento
        )),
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
fn propriedades_html(criado: &Criado) -> Resposta {
    let p = escapar(&criado.id_procedimento);
    let nup = escapar(&criado.nup);
    let tipo_id = escapar(&criado.id_tipo);
    let tipo = escapar(&criado.tipo);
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
    let descricao = escapar(&criado.especificacao);
    // Data fixa do relógio sintético (mesmo ano do NUP simulado).
    Resposta::html(format!(
        "<html><body><form id='frmProcedimentoCadastro' method='post' \
         action='controlador.php?acao=procedimento_alterar&amp;id_procedimento={p}&amp;infra_hash={HASH}'>\
         <input type='hidden' id='hdnProtocoloFormatado' name='hdnProtocoloFormatado' value='{nup}'>\
         <input type='hidden' id='hdnIdProcedimento' name='hdnIdProcedimento' value='{p}'>\
         <input type='hidden' id='hdnIdTipoProcedimento' name='hdnIdTipoProcedimento' value='{tipo_id}'>\
         <input type='hidden' id='hdnDtaGeracao' name='hdnDtaGeracao' value='01/01/2026'>\
         <input type='hidden' id='hdnFlagProcedimentoCadastro' name='hdnFlagProcedimentoCadastro' value='1'>\
         <input type='hidden' id='hdnSinIndividual' name='hdnSinIndividual' value='N'>\
         <select id='selTipoProcedimento' name='selTipoProcedimento'><option value='{tipo_id}' selected>{tipo}</option></select>\
         <input type='text' id='txtDescricao' name='txtDescricao' value='{descricao}'>\
         <input type='hidden' id='hdnAssuntos' name='hdnAssuntos' value=''>\
         <input type='hidden' id='hdnInteressadosProcedimento' name='hdnInteressadosProcedimento' value=''>\
         <select id='selAssuntos' name='selAssuntos' multiple>{assuntos}</select>\
         <select id='selInteressadosProcedimento' name='selInteressadosProcedimento' multiple></select>\
         <textarea id='txaObservacoes' name='txaObservacoes'></textarea>\
         <input type='radio' name='rdoNivelAcesso' id='optPublico' value='0' checked>\
         <select id='selHipoteseLegal' name='selHipoteseLegal'><option value='null' selected>Selecione</option></select>\
         </form></body></html>"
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
            alterar_especificacao(corpo, banco, instalacao, cenario, &criado)
        }
        Ok(Some(criado)) => propriedades_html(&criado),
        Ok(None) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Hipótese sintética: valida o corpo contra o cadastro persistido e só
/// altera a especificação. Não interpreta nem substitui outras associações.
fn alterar_especificacao(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
) -> Resposta {
    let Some(campos) = campos_do_formulario(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(especificacao) = campo_unico(&campos, "txtDescricao") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let assuntos = criado
        .assuntos
        .iter()
        .map(|a| format!("{}±{}", a.id, a.rotulo))
        .collect::<Vec<_>>()
        .join("¥");
    for (nome, esperado) in [
        ("hdnIdProcedimento", criado.id_procedimento.as_str()),
        ("hdnProtocoloFormatado", criado.nup.as_str()),
        ("hdnIdTipoProcedimento", criado.id_tipo.as_str()),
        ("selTipoProcedimento", criado.id_tipo.as_str()),
        ("hdnFlagProcedimentoCadastro", "2"),
        ("hdnAssuntos", assuntos.as_str()),
        ("hdnInteressadosProcedimento", ""),
        ("txaObservacoes", ""),
        ("rdoNivelAcesso", "0"),
        ("selHipoteseLegal", "null"),
        ("hdnSinIndividual", "N"),
        ("hdnDtaGeracao", "01/01/2026"),
    ] {
        if campo_unico(&campos, nome) != Some(esperado) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
    }
    if especificacao.chars().any(char::is_control) || especificacao.encode_utf16().count() > 250 {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match banco.execute(
        "UPDATE processo_criado SET especificacao=?1
         WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4
           AND nivel=0 AND especificacao=?5",
        rusqlite::params![
            especificacao,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.especificacao
        ],
    ) {
        Ok(1) => Resposta::redirecionar(format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento={}&infra_hash={HASH}",
            criado.id_procedimento
        )),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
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
                Ok(Some(tipos)) => tela_de_tipos(&tipos),
                Ok(None) | Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        ("GET", Some("procedimento_gerar")) => {
            let Some(id) = parametro_unico(alvo, "id_tipo_procedimento") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match criacao_processo::consultar(banco, instalacao, cenario, id) {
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
                banco,
                instalacao,
                cenario,
            ),
            banco,
            instalacao,
            cenario,
        ),
        banco,
        instalacao,
        cenario,
    )
}

#[cfg(test)]
mod tests_assuntos {
    use super::*;
    use iesei::criacao_processo::AssuntoDoProcesso;

    #[test]
    fn propriedades_projetam_lista_vazia_e_identidades_lexicais_em_ordem() {
        let mut criado = Criado {
            id_procedimento: "91".to_owned(),
            nup: "00000.000001/2026-01".to_owned(),
            id_tipo: "12".to_owned(),
            tipo: "Ensaio".to_owned(),
            especificacao: "Cadastro".to_owned(),
            assuntos: Vec::new(),
        };
        let vazio = propriedades_html(&criado);
        assert!(
            vazio
                .corpo
                .contains("<select id='selAssuntos' name='selAssuntos' multiple></select>")
        );

        criado.assuntos = [
            ("022", "000.02 - A & B <C>"),
            ("0022", "000.02 - A & B <C>"),
            ("022", "000.02 - A & B <C>"),
        ]
        .map(|(id, rotulo)| AssuntoDoProcesso {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
        })
        .to_vec();
        let resposta = propriedades_html(&criado);
        let esperado = concat!(
            "<select id='selAssuntos' name='selAssuntos' multiple>",
            "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
            "<option value='0022'>000.02 - A &amp; B &lt;C&gt;</option>",
            "<option value='022'>000.02 - A &amp; B &lt;C&gt;</option>",
            "</select>"
        );
        assert!(resposta.corpo.contains(esperado));
        assert!(
            resposta
                .corpo
                .contains("<input type='hidden' id='hdnAssuntos' name='hdnAssuntos' value=''>")
        );
    }
}
