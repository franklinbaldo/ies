//! Hipótese funcional de envio e anotação com estado derivado em SQLite.
//! Não representa a identidade exata do HTML de nenhuma instalação real.
use crate::{Estado, Resposta, despachar};
use iesei::instalacao::Instalacao;
use iesei::processos::{
    ErroProcessos, PedidoEnvio, ProcessoSimulado, ler, prioridade_anotacao,
    registrar_anotacao_com_prioridade,
};
use rusqlite::Connection;
use std::fmt::Write;

mod formulario;
mod navegacao;
use formulario::pagina_de_envio;
pub use navegacao::navegacao;
pub(crate) use navegacao::{link_consulta_historico, nos_e_proximo_indice};

fn unico<'a>(alvo: &'a str, chave: &str) -> Option<&'a str> {
    let (_, query) = alvo.split_once('?')?;
    let mut valores = query
        .split('&')
        .filter_map(|p| p.split_once('='))
        .filter(|(k, _)| *k == chave)
        .map(|(_, v)| v);
    let valor = valores.next()?;
    (!valor.is_empty() && valores.next().is_none()).then_some(valor)
}

fn html(texto: &str) -> String {
    super::escapar(texto)
}

/// A unidade ativa vem da fotografia do Controle R; cenários antigos sem
/// Controle R conservam a origem do processo como unidade da sessão.
pub(crate) fn unidade_da_sessao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &ProcessoSimulado,
) -> Result<String, Estado> {
    match iesei::banco_cassettes::ler(banco, instalacao, cenario) {
        Ok(Some(controle)) => Ok(controle.unidade.as_str().to_owned()),
        Ok(None) => Ok(processo.unidade_origem.clone()),
        Err(_) => Err(Estado::DadosInsuficientes),
    }
}

fn pagina_anotacao(processo: &ProcessoSimulado, prioridade: bool) -> Option<String> {
    let texto = processo.anotacao_origem.as_deref()?;
    let marcado = if prioridade { " checked='checked'" } else { "" };
    Some(format!(
        "<html><body><form id='frmAnotacaoCadastro' method='post'          action='controlador.php?acao=anotacao_registrar&id_procedimento={}&infra_hash={}'>         <input type='hidden' name='hdnIdProtocolo' value='{}'>         <textarea id='txaDescricao' name='txaDescricao'>{}</textarea>         <input type='checkbox' id='chkSinPrioridade' name='chkSinPrioridade'{}>         <button type='submit' name='sbmRegistrarAnotacao'>Salvar</button>         </form></body></html>",
        html(&processo.id),
        "a".repeat(64),
        html(&processo.id),
        html(texto),
        marcado,
    ))
}

pub(crate) fn pares(corpo: &str) -> Option<Vec<(&str, &str)>> {
    if corpo.len() > 16_384 {
        return None;
    }
    corpo
        .split('&')
        .map(|campo| campo.split_once('='))
        .collect::<Option<Vec<_>>>()
}

pub(crate) fn campo_unico<'a>(campos: &[(&str, &'a str)], chave: &str) -> Option<&'a str> {
    let mut valores = campos.iter().filter(|(k, _)| *k == chave).map(|(_, v)| *v);
    let valor = valores.next()?;
    valores.next().is_none().then_some(valor)
}

fn checar_checkbox(campos: &[(&str, &str)], chave: &str) -> Option<bool> {
    match campo_unico(campos, chave) {
        None if campos.iter().all(|(k, _)| *k != chave) => Some(false),
        Some("on") => Some(true),
        _ => None,
    }
}

fn destinos_indicados<'a>(
    campos: &[(&str, &'a str)],
    processo: &ProcessoSimulado,
) -> Option<Vec<&'a str>> {
    let unidades = campo_unico(campos, "hdnUnidades")?;
    // Hipótese plural baseada no relato PEN1. Separar a lista antes
    // da descrição impede que o segundo destino vire parte do nome.
    let separador = if unidades.contains("%C2%A5") {
        "%C2%A5"
    } else {
        "%A5"
    };
    unidades
        .split(separador)
        .map(|item| destino_indicado(item, processo))
        .collect()
}

fn destino_indicado<'a>(item: &'a str, processo: &ProcessoSimulado) -> Option<&'a str> {
    // O sufixo %B1 está contido em %C2%B1: testar UTF-8 primeiro evita
    // interpretar "2%C2" como identificador do destino.
    let (id, descricao) = item
        .split_once("%C2%B1")
        .or_else(|| item.split_once("%B1"))?;
    if descricao.contains("%A5") {
        return None;
    }
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // A escolha efetiva é o par id/sigla publicado pelo autocomplete,
    // não apenas um id verdadeiro acompanhado de um rótulo inventado.
    // A descrição pode seguir a sigla ("SIGLA - Nome") ou ser só a sigla.
    let sigla = descricao
        .split_once("+-+")
        .or_else(|| descricao.split_once("%20-%20"))
        .map_or(descricao, |(sigla, _)| sigla);
    let sigla = decodificar_formulario(sigla)?;
    processo
        .destinos
        .iter()
        .any(|destino| destino.id == id && destino.sigla == sigla)
        .then_some(id)
}

fn resposta_html(corpo: String) -> Resposta {
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/html; charset=utf-8",
        corpo,
        localizacao: None,
        corpo_binario: None,
    }
}

fn redirecionado(acao: &str, id: &str) -> Resposta {
    Resposta {
        estado: Estado::Redirecionamento,
        tipo_conteudo: "text/html; charset=utf-8",
        corpo: String::new(),
        localizacao: Some(format!(
            "controlador.php?acao=arvore_visualizar&acao_origem={acao}&id_procedimento={id}"
        )),
        corpo_binario: None,
    }
}

fn estado_da_falha(falha: &ErroProcessos) -> Estado {
    match falha {
        ErroProcessos::ProcessoNaoEncontrado | ErroProcessos::Sqlite(_) => {
            Estado::DadosInsuficientes
        }
        ErroProcessos::DadoInvalido
        | ErroProcessos::OrigemNaoAberta
        | ErroProcessos::DestinoNaoOferecido
        | ErroProcessos::DestinoJaAberto
        | ErroProcessos::AnotacaoNaoObservada => Estado::RequisicaoInvalida,
    }
}

/// Serve a prévia do envio e executa uma transição única, verificável por GET.
///
/// # Cautela
/// É um simulador offline. Não confirma compatibilidade com uma instalação SEI.
#[must_use]
pub fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !super::eh_controlador_sei(alvo) {
        return despachar(metodo, alvo);
    }
    let Some(acao @ ("procedimento_enviar" | "anotacao_registrar")) = unico(alvo, "acao") else {
        return despachar(metodo, alvo);
    };
    let Some(id) =
        unico(alvo, "id_procedimento").filter(|id| id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(processo)) = ler(banco, instalacao, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade_atual = match unidade_da_sessao(banco, instalacao, cenario, &processo) {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    // A anotacao continua legivel apos a saida da origem: o GET permite
    // verificar a remocao por releitura independente. Um POST novo, porem,
    // nao pode editar uma unidade que ja foi fechada pela tramitacao.
    if (acao == "procedimento_enviar" && !processo.aberto_em.contains(&unidade_atual))
        || (acao == "anotacao_registrar"
            && (unidade_atual != processo.unidade_origem
                || (metodo == "POST" && !processo.aberto_em.contains(&unidade_atual))))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if metodo == "GET" {
        return match acao {
            "procedimento_enviar" => resposta_html(pagina_de_envio(&processo, &unidade_atual)),
            "anotacao_registrar" => {
                let Ok(prioridade) = prioridade_anotacao(banco, instalacao, cenario, id) else {
                    return Resposta::nova(Estado::DadosInsuficientes);
                };
                pagina_anotacao(&processo, prioridade)
                    .map_or_else(|| Resposta::nova(Estado::DadosInsuficientes), resposta_html)
            }
            _ => unreachable!(),
        };
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(campos) = pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if acao == "anotacao_registrar" {
        let Some(texto) = campo_unico(&campos, "txaDescricao").and_then(decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let Some(prioridade) = checar_checkbox(&campos, "chkSinPrioridade") else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if campo_unico(&campos, "hdnIdProtocolo") != Some(id) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return match registrar_anotacao_com_prioridade(
            banco, instalacao, cenario, id, &texto, prioridade,
        ) {
            Ok(()) => redirecionado(acao, id),
            Err(falha) => Resposta::nova(estado_da_falha(&falha)),
        };
    }
    if campo_unico(&campos, "hdnIdProtocolos") != Some(id) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let (
        Some(ids),
        Some(manter_aberto),
        Some(remover_anotacoes),
        Some(notificar_email),
        Some(()),
        Some(reabertura),
    ) = (
        destinos_indicados(&campos, &processo),
        checar_checkbox(&campos, "chkSinManterAberto"),
        checar_checkbox(&campos, "chkSinRemoverAnotacoes"),
        checar_checkbox(&campos, "chkSinEnviarEmailNotificacao"),
        validar_retorno_programado(&campos),
        validar_reabertura_programada(&campos, false),
    )
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if reabertura.is_some() && manter_aberto {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match iesei::processos::enviar_destinos_da_unidade_com_opcoes(
        banco,
        instalacao,
        cenario,
        PedidoEnvio {
            id,
            id_destino: &ids,
            manter_aberto,
            remover_anotacoes,
        },
        &unidade_atual,
        iesei::processos::OpcoesEnvio {
            notificar_email,
            reabertura: reabertura.as_ref(),
        },
    ) {
        Ok(_) => redirecionado(acao, id),
        Err(falha) => Resposta::nova(estado_da_falha(&falha)),
    }
}

fn validar_reabertura_programada(
    campos: &[(&str, &str)],
    _manter_aberto: bool,
) -> Option<Option<iesei::conclusoes::ReaberturaProgramada>> {
    let rdo = campo_unico(campos, "rdoPrazoReaberturaProgramada");
    let data = campo_unico(campos, "txtPrazoReaberturaProgramada").and_then(decodificar_formulario);
    let dias = campo_unico(campos, "txtDiasReaberturaProgramada").and_then(decodificar_formulario);
    let uteis = checar_checkbox(campos, "chkSinDiasUteisReaberturaProgramada")?;
    let sem_texto = |valor: Option<&String>| valor.is_none_or(String::is_empty);
    match rdo {
        None if sem_texto(data.as_ref()) && sem_texto(dias.as_ref()) && !uteis => Some(None),
        Some("1") => {
            let data = data?;
            iesei::calendario::DataCivil::ler(&data)?;
            (sem_texto(dias.as_ref()) && !uteis)
                .then_some(Some(iesei::conclusoes::ReaberturaProgramada::Data(data)))
        }
        Some("2") => {
            let dias = dias?;
            let numero = dias.parse::<u16>().ok()?;
            (sem_texto(data.as_ref()) && (1..=999).contains(&numero)).then_some(Some(
                iesei::conclusoes::ReaberturaProgramada::Dias {
                    dias: numero,
                    uteis,
                },
            ))
        }
        _ => None,
    }
}

fn validar_retorno_programado(campos: &[(&str, &str)]) -> Option<()> {
    let (radio, campo_data, campo_dias, checkbox_uteis) = if campos.iter().any(|(k, _)| {
        matches!(
            *k,
            "rdoPrazoRetornoProgramado"
                | "txtPrazoRetornoProgramado"
                | "txtDiasRetornoProgramado"
                | "chkSinDiasUteisRetornoProgramado"
        )
    }) {
        (
            "rdoPrazoRetornoProgramado",
            "txtPrazoRetornoProgramado",
            "txtDiasRetornoProgramado",
            "chkSinDiasUteisRetornoProgramado",
        )
    } else {
        ("rdoPrazo", "txtPrazo", "txtDias", "chkSinDiasUteis")
    };
    let rdo = campo_unico(campos, radio);
    let data = campo_unico(campos, campo_data).and_then(decodificar_formulario);
    let dias = campo_unico(campos, campo_dias).and_then(decodificar_formulario);
    let uteis = checar_checkbox(campos, checkbox_uteis)?;
    let sem_texto = |valor: Option<&String>| valor.is_none_or(String::is_empty);
    match rdo {
        None if sem_texto(data.as_ref()) && sem_texto(dias.as_ref()) && !uteis => Some(()),
        Some("1") => {
            let data = data?;
            iesei::calendario::DataCivil::ler(&data)?;
            (sem_texto(dias.as_ref()) && !uteis).then_some(())
        }
        Some("2") => {
            let dias = dias?;
            let numero = dias.parse::<u16>().ok()?;
            (sem_texto(data.as_ref()) && (1..=999).contains(&numero)).then_some(())
        }
        _ => None,
    }
}

/// Responde ao autocomplete publicado na tela de envio a partir do SQLite.
///
/// O pedido consulta a instalação/cenário, não depende de um HTML fixo nem
/// altera estado. A filtragem é uma hipótese revisável para o anti-IES.
#[must_use]
pub fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let caminho = alvo.split_once('?').map_or(alvo, |(caminho, _)| caminho);
    if !caminho.ends_with("/controlador_ajax.php")
        || unico(alvo, "acao_ajax") != Some("unidade_auto_completar_envio_processo")
    {
        return despachar(metodo, alvo);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(campos) = pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(termo) = campo_unico(&campos, "palavras_pesquisa")
        .and_then(decodificar_formulario)
        .filter(|texto| !texto.trim().is_empty())
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campo_unico(&campos, "id_orgao").is_none()
        || !matches!(campo_unico(&campos, "unidade_atual"), None | Some("0"))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(destinos)) = iesei::processos::destinos_do_cenario(banco, instalacao, cenario)
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let termo = termo.to_lowercase();
    let mut xml = String::from("<?xml version='1.0' encoding='UTF-8'?><itens>");
    for destino in destinos {
        if destino.descricao.to_lowercase().contains(&termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'></item>",
                html(&destino.id),
                html(&destino.descricao)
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

/// Decodifica o corpo de consulta form-urlencoded, inclusive escape percentual.
pub(crate) fn decodificar_formulario(texto: &str) -> Option<String> {
    String::from_utf8(bytes_do_formulario(texto)?).ok()
}

pub(crate) fn decodificar_formulario_latin1(texto: &str) -> Option<String> {
    Some(
        bytes_do_formulario(texto)?
            .into_iter()
            .map(char::from)
            .collect(),
    )
}

fn bytes_do_formulario(texto: &str) -> Option<Vec<u8>> {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut posicao = 0;
    while let Some(&byte) = bytes.get(posicao) {
        match byte {
            b'+' => saida.push(b' '),
            b'%' => {
                let alto = (char::from(*bytes.get(posicao + 1)?)).to_digit(16)?;
                let baixo = (char::from(*bytes.get(posicao + 2)?)).to_digit(16)?;
                saida.push(u8::try_from((alto << 4) + baixo).ok()?);
                posicao += 2;
            }
            byte => saida.push(byte),
        }
        posicao += 1;
    }
    Some(saida)
}
