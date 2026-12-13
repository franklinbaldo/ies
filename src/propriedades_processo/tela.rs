//! O formulário `form#frmProcedimentoCadastro` servido por
//! `procedimento_alterar` (ou `procedimento_consultar`), lido sem envio:
//! nenhum campo é reescrito e `btnSalvar` nunca participa. Atributos pelo
//! árvore `tela_html` (atributos e aninhamento como no navegador).
use super::{
    Assunto, ErroPropriedades, FonteDasPropriedades, Interessado, NivelDeAcesso, PropriedadesLidas,
};

use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, valor_da_lupa,
};

const FORMULARIO: &str = "frmProcedimentoCadastro";

type Tag<'p> = crate::tela_html::Elemento<'p>;

/// Lê a tela e confere a identidade (NUP e id, comparação opaca) antes de
/// qualquer outro campo.
pub(crate) fn ler_propriedades(
    html: &crate::tela_html::HtmlServido,
    nup: &str,
    id: &str,
    fonte: FonteDasPropriedades,
) -> Result<PropriedadesLidas, ErroPropriedades> {
    let dom = crate::tela_html::arvore(html);
    let formulario = match dom.com_id(FORMULARIO).collect::<Vec<_>>().as_slice() {
        [] => return Err(ErroPropriedades::FormularioDasPropriedadesAusente),
        [unico] => *unico,
        _ => return Err(ErroPropriedades::FormulariosDasPropriedadesRepetidos),
    };
    let campos = Campos { formulario };
    if valor(campos.unico("hdnProtocoloFormatado")?) != nup {
        return Err(ErroPropriedades::NumeroDasPropriedadesDiferenteDoSolicitado);
    }
    if valor(campos.unico("hdnIdProcedimento")?) != id {
        return Err(ErroPropriedades::IdDasPropriedadesDiferenteDoAberto);
    }
    for oculta in ["hdnAssuntos", "hdnInteressadosProcedimento"] {
        if let Some(tag) = campos.opcional(oculta)?
            && !valor(tag).is_empty()
        {
            return Err(ErroPropriedades::ListaOcultaDasPropriedadesPreenchida);
        }
    }
    let (id_tipo, tipo) = tipo(&campos)?;
    let especificacao = valor(campos.unico("txtDescricao")?);
    let interessados = interessados(&campos)?;
    let assuntos = assuntos(&campos)?;
    let observacoes = observacoes(&campos)?;
    let nivel_de_acesso = nivel_de_acesso(&campos)?;
    let (id_hipotese_legal, hipotese_legal) = marcada(campos.unico("selHipoteseLegal")?)?
        .map_or((None, None), |(id, texto)| (Some(id), Some(texto)));
    Ok(PropriedadesLidas {
        id_tipo,
        tipo,
        especificacao,
        interessados,
        assuntos,
        observacoes,
        nivel_de_acesso,
        id_hipotese_legal,
        hipotese_legal,
        data_de_geracao: data_de_geracao(&campos)?,
        fonte,
    })
}

struct Campos<'p> {
    formulario: Tag<'p>,
}

impl<'p> Campos<'p> {
    fn opcional(&self, id: &str) -> Result<Option<Tag<'p>>, ErroPropriedades> {
        let nos = self.formulario.com_id(id).collect::<Vec<_>>();
        match nos.as_slice() {
            [] => Ok(None),
            [unico] => Ok(Some(*unico)),
            _ => Err(ErroPropriedades::CampoDasPropriedadesRepetido),
        }
    }

    fn unico(&self, id: &str) -> Result<Tag<'p>, ErroPropriedades> {
        self.opcional(id)?
            .ok_or(ErroPropriedades::CampoDasPropriedadesAusente)
    }
}

/// Identidade lexical de um tipo oferecido no próprio cadastro, sem submeter.
pub(super) fn tipo_oferecido(html: &crate::tela_html::HtmlServido, nome: &str) -> Option<String> {
    let dom = crate::tela_html::arvore(html);
    let mut formularios = dom.com_id(FORMULARIO);
    let formulario = formularios.next()?;
    if formularios.next().is_some() {
        return None;
    }
    let campos = Campos { formulario };
    let select = campos.unico("selTipoProcedimento").ok()?;
    if select.nome() != "select" || select.presente("disabled") {
        return None;
    }
    let mut candidatas = select
        .elementos("option")
        .filter(|no| espacos(&no.texto()) == nome);
    let opcao = candidatas.next()?;
    if candidatas.next().is_some() || opcao.presente("disabled") {
        return None;
    }
    let id = opcao.atributo("value")?;
    if id.is_empty()
        || id == "null"
        || id.contains('#')
        || select
            .elementos("option")
            .filter(|no| no.atributo("value") == Some(id))
            .count()
            != 1
    {
        return None;
    }
    Some(format!("{id}#{nome}"))
}

/// `(value, selected, texto)` de cada `option` de `select`, em ordem.
fn opcoes(select: Tag<'_>) -> Vec<(String, bool, String)> {
    let mut opcoes = Vec::new();
    for no in select.elementos("option") {
        let valor = no.atributo("value").unwrap_or_default().to_owned();
        let texto = espacos(&no.texto());
        opcoes.push((valor, no.presente("selected"), texto));
    }
    opcoes
}

pub(super) fn espacos(texto: &str) -> String {
    texto
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `value` decodificado; sem o atributo, vazio.
fn valor(tag: Tag<'_>) -> String {
    let bruto = tag.atributo("value");
    bruto.map(str::to_owned).unwrap_or_default()
}

/// A única `option` marcada com `value` diferente de `null`; duas: recusa.
fn marcada(select: Tag<'_>) -> Result<Option<(String, String)>, ErroPropriedades> {
    let marcadas: Vec<(String, String)> = opcoes(select)
        .into_iter()
        .filter(|(_, marcada, _)| *marcada)
        .map(|(valor, _, texto)| (valor, texto))
        .collect();
    match marcadas.as_slice() {
        [] => Ok(None),
        [(valor, _)] if valor == "null" => Ok(None),
        [unica] => Ok(Some(unica.clone())),
        _ => Err(ErroPropriedades::OpcoesMarcadasRepetidas),
    }
}

fn tipo(campos: &Campos<'_>) -> Result<(String, String), ErroPropriedades> {
    let Some((valor_marcado, texto)) = marcada(campos.unico("selTipoProcedimento")?)? else {
        return Err(ErroPropriedades::TipoDoProcessoNaoMarcado);
    };
    if let Some(oculto) = campos.opcional("hdnIdTipoProcedimento")?
        && valor(oculto) != valor_marcado
    {
        return Err(ErroPropriedades::TipoDoProcessoInconsistente);
    }
    Ok((valor_marcado, texto))
}

fn assuntos(campos: &Campos<'_>) -> Result<Vec<Assunto>, ErroPropriedades> {
    let select = campos.unico("selAssuntos")?;
    opcoes(select)
        .into_iter()
        .map(|(id, _, texto)| assunto_de_opcao(&id, &texto))
        .collect()
}

pub(super) fn assunto_de_opcao(id: &str, texto: &str) -> Result<Assunto, ErroPropriedades> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) || texto.is_empty() {
        return Err(ErroPropriedades::AssuntoForaDaFormaObservada);
    }
    let (codigo, descricao) = texto
        .split_once(" - ")
        .filter(|(codigo, descricao)| {
            let numeros = codigo
                .rsplit_once('.')
                .filter(|(_, sufixo)| matches!(sufixo.as_bytes(), [b'a'..=b'z']))
                .map_or(*codigo, |(numeros, _)| numeros);
            !descricao.is_empty()
                && numeros.bytes().any(|b| b.is_ascii_digit())
                && numeros.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        })
        .ok_or(ErroPropriedades::CodigoDoAssuntoNaoInterpretado)?;
    Ok(Assunto {
        id: id.to_owned(),
        codigo: codigo.to_owned(),
        descricao: descricao.to_owned(),
    })
}

fn interessados(campos: &Campos<'_>) -> Result<Vec<Interessado>, ErroPropriedades> {
    let select = campos.unico("selInteressadosProcedimento")?;
    opcoes(select)
        .into_iter()
        .map(|(id, _, texto)| {
            if texto.is_empty() {
                Err(ErroPropriedades::InteressadoForaDaFormaObservada)
            } else {
                Ok(Interessado { id, nome: texto })
            }
        })
        .collect()
}

/// O texto do `textarea` como o parser HTML o entrega: ele já descarta a
/// quebra logo depois da tag de abertura; cortar outra perderia dado (#918).
fn observacoes(campos: &Campos<'_>) -> Result<String, ErroPropriedades> {
    Ok(campos.unico("txaObservacoes")?.texto())
}

/// Os `rdoNivelAcesso` do formulário: um marcado, `value` e `id` observados.
fn nivel_de_acesso(campos: &Campos<'_>) -> Result<NivelDeAcesso, ErroPropriedades> {
    let mut marcados = Vec::new();
    for no in campos.formulario.elementos("input") {
        let nome = no.atributo("name");
        if nome != Some("rdoNivelAcesso") || !no.presente("checked") {
            continue;
        }
        let valor = no.atributo("value");
        let id = no.atributo("id");
        marcados.push((valor, id));
    }
    match marcados.as_slice() {
        [] => Err(ErroPropriedades::NivelDeAcessoNaoMarcado),
        [(Some("0"), Some("optPublico"))] => Ok(NivelDeAcesso::Publico),
        [(Some("1"), Some("optRestrito"))] => Ok(NivelDeAcesso::Restrito),
        [(Some("2"), Some("optSigiloso"))] => Ok(NivelDeAcesso::Sigiloso),
        _ => Err(ErroPropriedades::NivelDeAcessoForaDaFormaObservada),
    }
}

/// `hdnDtaGeracao` na forma `dd/mm/aaaa`; ausente ou vazio é recusa.
fn data_de_geracao(campos: &Campos<'_>) -> Result<String, ErroPropriedades> {
    let Some(tag) = campos.opcional("hdnDtaGeracao")? else {
        return Err(ErroPropriedades::DataDeGeracaoAusente);
    };
    let data = valor(tag);
    if data.is_empty() {
        return Err(ErroPropriedades::DataDeGeracaoAusente);
    }
    let forma = data.len() == 10
        && data.bytes().enumerate().all(|(i, b)| match i {
            2 | 5 => b == b'/',
            _ => b.is_ascii_digit(),
        });
    if !forma {
        return Err(ErroPropriedades::DataDeGeracaoForaDaFormaObservada);
    }
    Ok(data)
}

// Derivação da alteração cadastral: hipótese ainda sem replay original.
pub(super) const ALTERAR_CADASTRO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: crate::acao_do_sei::AcaoDoSei::ProcedimentoAlterar,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnFlagProcedimentoCadastro",
        "hdnIdProcedimento",
        "hdnProtocoloFormatado",
        "hdnIdTipoProcedimento",
        "hdnAssuntos",
        "hdnInteressadosProcedimento",
    ],
    campos_ocultos_reescritos: &[
        "hdnFlagProcedimentoCadastro",
        "hdnAssuntos",
        "hdnInteressadosProcedimento",
        "hdnIdAssunto",
    ],
    campos_usuario: &[
        "selTipoProcedimento",
        "selTipoPrioridade",
        "txtDescricao",
        "txtAssunto",
        "selAssuntos",
        "txtInteressadoProcedimento",
        "selInteressadosProcedimento",
        "txtInteressadoUsuario",
        "txaObservacoes",
        "selGrauSigilo",
        "rdoNivelAcesso",
        "selHipoteseLegal",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::CadastroAlterado,
    },
};

/// A propriedade de domínio None não distingue select vazio de option null.
/// Preservar a presença da opção servida em vez de sintetizar "null".
fn pares_select(
    campos: &Campos<'_>,
    nome: &'static str,
    pares: &mut Vec<(&'static str, String)>,
) -> Result<(), ErroPropriedades> {
    if let Some(select) = campos.opcional(nome)? {
        if select.presente("disabled") {
            return Ok(());
        }
        let opcoes = opcoes(select);
        let mut marcadas = opcoes.iter().filter(|(_, marcada, _)| *marcada);
        if select.presente("multiple") {
            pares.extend(marcadas.map(|(id, _, _)| (nome, id.clone())));
        } else if let Some((id, _, _)) = marcadas.next_back().or_else(|| opcoes.first()) {
            pares.push((nome, id.clone()));
        }
    }
    Ok(())
}

pub(crate) fn normalizar_quebras(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

/// Controles do formulário PEN3 observados no POST cadastral de assunto.
pub(super) fn ajustar_assunto_pen3(
    html: &crate::tela_html::HtmlServido,
    id_inclusao: Option<&str>,
    pares: &mut Vec<(&'static str, String)>,
) -> Result<(), ErroPropriedades> {
    let dom = crate::tela_html::arvore(html);
    let formulario = dom
        .com_id(FORMULARIO)
        .next()
        .ok_or(ErroPropriedades::FormularioDasPropriedadesAusente)?;
    let campos = &Campos { formulario };
    let prioridade = campos.unico("selTipoPrioridade")?;
    let assunto = campos.unico("hdnIdAssunto")?;
    for nome in ["hdnContatoObject", "hdnAssuntoIdentificador"] {
        let _ = campos.unico(nome)?;
    }
    if prioridade.nome() != "select"
        || assunto.atributo("type") != Some("hidden")
        || !valor(assunto).is_empty()
        || valor(campos.unico("hdnInfraTipoPagina")?) != "2"
        || valor(campos.unico("hdnStaNivelAcessoGlobal")?) != "0"
        || pares.iter().any(|(nome, _)| *nome == "selAssuntos")
    {
        return Err(ErroPropriedades::CadastroDeAssuntoPen3Divergente);
    }
    pares_select(campos, "selTipoPrioridade", pares)?;
    for nome in ["selTipoPrioridade", "selGrauSigilo", "selHipoteseLegal"] {
        if !pares
            .iter()
            .any(|(chave, valor)| *chave == nome && valor == "null")
        {
            return Err(ErroPropriedades::CadastroDeAssuntoPen3Divergente);
        }
    }
    if let Some(id) = id_inclusao {
        pares.push(("hdnIdAssunto", id.to_owned()));
        pares.push(("selAssuntos", id.to_owned()));
    }
    Ok(())
}

pub(super) struct EdicaoDePares<'a> {
    pub(super) especificacao: &'a str,
    pub(super) observacao: Option<&'a str>,
    pub(super) retirar_interessados: &'a [String],
    pub(super) incluir_interessados: &'a [(String, String)],
    pub(super) incluir_assuntos: &'a [(String, String)],
    pub(super) retirar_assuntos: &'a [String],
    pub(super) nivel: Option<(&'a str, Option<&'a str>, bool)>,
}

/// Reusar o leitor local de campos, opções e observações, e o serializador
/// `valor_da_lupa` existente. A ordem final cabe a `derivar_submissao`.
pub(super) fn pares_de_alteracao(
    html: &crate::tela_html::HtmlServido,
    especificacao: &str,
    observacao: Option<&str>,
    retirar_interessado: Option<&str>,
    incluir_interessado: Option<(&str, &str)>,
    incluir_assunto: Option<(&str, &str)>,
    retirar_assunto: Option<&str>,
) -> Result<Vec<(&'static str, String)>, ErroPropriedades> {
    let ret_int: Vec<String> = retirar_interessado.into_iter().map(str::to_owned).collect();
    let inc_int: Vec<(String, String)> = incluir_interessado
        .into_iter()
        .map(|(id, n)| (id.to_owned(), n.to_owned()))
        .collect();
    let inc_ass: Vec<(String, String)> = incluir_assunto
        .into_iter()
        .map(|(id, r)| (id.to_owned(), r.to_owned()))
        .collect();
    let ret_ass: Vec<String> = retirar_assunto.into_iter().map(str::to_owned).collect();
    pares_de_alteracao_composta(
        html,
        &EdicaoDePares {
            especificacao,
            observacao,
            retirar_interessados: &ret_int,
            incluir_interessados: &inc_int,
            incluir_assuntos: &inc_ass,
            retirar_assuntos: &ret_ass,
            nivel: None,
        },
    )
}

pub(super) fn pares_de_alteracao_composta(
    html: &crate::tela_html::HtmlServido,
    edicao: &EdicaoDePares<'_>,
) -> Result<Vec<(&'static str, String)>, ErroPropriedades> {
    let dom = crate::tela_html::arvore(html);
    let formulario = match dom.com_id(FORMULARIO).collect::<Vec<_>>().as_slice() {
        [] => return Err(ErroPropriedades::FormularioDasPropriedadesAusente),
        [unico] => *unico,
        _ => return Err(ErroPropriedades::FormulariosDasPropriedadesRepetidos),
    };
    let campos = &Campos { formulario };
    if valor(campos.unico("hdnSinIndividual")?) != "N" {
        return Err(ErroPropriedades::CadastroIndividualNaoSuportado);
    }
    if nivel_de_acesso(campos)? == NivelDeAcesso::Sigiloso {
        return Err(ErroPropriedades::CadastroSigilosoNaoSuportado);
    }
    let observacao_anterior = observacoes(campos)?;
    let mut pares = vec![
        ("txtDescricao", edicao.especificacao.to_owned()),
        (
            "txaObservacoes",
            normalizar_quebras(edicao.observacao.unwrap_or(&observacao_anterior))
                .replace('\n', "\r\n"),
        ),
        ("hdnFlagProcedimentoCadastro", "2".to_owned()),
    ];
    for nome in [
        "txtAssunto",
        "txtInteressadoProcedimento",
        "txtInteressadoUsuario",
    ] {
        if let Some(tag) = campos.opcional(nome)?
            && !tag.presente("disabled")
        {
            pares.push((nome, valor(tag)));
        }
    }
    for nome in [
        "selTipoProcedimento",
        "selAssuntos",
        "selInteressadosProcedimento",
        "selGrauSigilo",
        "selHipoteseLegal",
    ] {
        pares_select(campos, nome, &mut pares)?;
    }
    if !edicao.retirar_interessados.is_empty() {
        pares.retain(|(nome, valor)| {
            *nome != "selInteressadosProcedimento"
                || !edicao.retirar_interessados.iter().any(|id| id == valor)
        });
    }
    if !edicao.retirar_assuntos.is_empty() {
        pares.retain(|(nome, valor)| {
            *nome != "selAssuntos" || !edicao.retirar_assuntos.iter().any(|id| id == valor)
        });
    }
    if let Some((radio_valor, hipotese_id, tem_placeholder)) = edicao.nivel {
        pares.retain(|(nome, _)| *nome != "selHipoteseLegal");
        pares.push(("rdoNivelAcesso", radio_valor.to_owned()));
        if let Some(id) = hipotese_id {
            pares.push(("selHipoteseLegal", id.to_owned()));
        } else if tem_placeholder {
            pares.push(("selHipoteseLegal", "null".to_owned()));
        }
    } else {
        let nivel = match nivel_de_acesso(campos)? {
            NivelDeAcesso::Publico => "0",
            NivelDeAcesso::Restrito => "1",
            NivelDeAcesso::Sigiloso => "2",
        };
        pares.push(("rdoNivelAcesso", nivel.to_owned()));
    }
    for (select, oculto) in [
        ("selAssuntos", "hdnAssuntos"),
        ("selInteressadosProcedimento", "hdnInteressadosProcedimento"),
    ] {
        // A projeção de consulta normaliza espaços; a derivação candidata
        // conserva o texto DOM. A semântica do JavaScript original ainda
        // precisa ser confrontada antes de habilitar a escrita.
        let retirados = if select == "selAssuntos" {
            edicao.retirar_assuntos
        } else {
            edicao.retirar_interessados
        };
        let inclusoes = if select == "selAssuntos" {
            edicao.incluir_assuntos
        } else {
            edicao.incluir_interessados
        };
        let mut itens: Vec<(String, String)> = campos
            .unico(select)?
            .elementos("option")
            .map(|no| {
                (
                    no.atributo("value").unwrap_or_default().to_owned(),
                    no.texto(),
                )
            })
            .filter(|(id, _)| !retirados.iter().any(|rem| rem == id))
            .collect();
        for (id, nome) in inclusoes {
            if !itens.iter().any(|(existente, _)| existente == id) {
                itens.push((id.clone(), nome.clone()));
            }
        }
        pares.push((
            oculto,
            valor_da_lupa(
                itens
                    .iter()
                    .map(|(id, rotulo)| (id.as_str(), rotulo.as_str())),
            ),
        ));
    }
    Ok(pares)
}

// Testes sintéticos da derivação, sem acesso remoto.
#[cfg(test)]
#[path = "tests_derivacao.rs"]
mod testes_derivacao;
