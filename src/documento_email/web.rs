//! Forma do envio de documento por e-mail observada no PEN1.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    barra_do_no, endereco::conferir_endereco_relativo_por, tela_do_no_do_documento,
};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    localizar_formulario, valor_da_lupa,
};
use crate::historico_processo::AndamentosLidos;
use crate::instalacao::Instalacao;
use crate::tela_html::{Documento, Elemento, HtmlServido, arvore};
use anyhow::{Context, Result, ensure};

pub(crate) const ACAO: AcaoDoSei = AcaoDoSei::DocumentoEnviarEmail;
const ACEITE: &str =
    r"alert('E-mail enviado.\n\nVerifique posteriormente a caixa postal da unidade";

const ENVIAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmEmail",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagEmail", "hdnDestinatario", "hdnDocumentos"],
    campos_ocultos_reescritos: &["hdnFlagEmail", "hdnDestinatario", "hdnDocumentos"],
    campos_usuario: &["selDe", "txtAssunto", "txaMensagem"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoEnviadoPorEmail,
    },
};

pub(crate) fn scripts(dom: &Documento) -> impl Iterator<Item = Elemento<'_>> {
    dom.elementos("script").filter(|no| {
        !no.presente("src")
            && no.atributo("type").is_none_or(|t| {
                t.eq_ignore_ascii_case("text/javascript")
                    || t.eq_ignore_ascii_case("application/javascript")
            })
    })
}

pub(crate) fn janela(
    instalacao: &Instalacao,
    html: &HtmlServido,
    (processo, documento): (&str, &str),
) -> Result<String> {
    let barra = barra_do_no(html.as_str(), documento)?.context("Barra documental ausente")?;
    let dom = arvore(&barra);
    ensure!(
        dom.elementos("a")
            .filter(|a| { a.atributo("onclick").map(str::trim) == Some("enviarEmailDocumento();") })
            .count()
            == 1,
        "Envio de documento não oferecido na barra"
    );
    tela_do_no_do_documento(instalacao, html.as_str(), processo, documento)
}

pub(crate) fn conferir_endereco(
    instalacao: &Instalacao,
    url: &str,
    (processo, documento): (&str, &str),
) -> Result<String> {
    conferir_endereco_relativo_por(instalacao, url, ACAO, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        url,
        ACAO,
        "id_documento",
        documento,
    )?)
}

pub(crate) fn link_do_formulario(
    instalacao: &Instalacao,
    tela: &HtmlServido,
    alvo: (&str, &str),
) -> Result<String> {
    let dom = arvore(tela);
    let mut urls = Vec::new();
    for no in scripts(&dom) {
        let texto = no.texto();
        let mut linhas = texto.lines().map(str::trim);
        while let Some(linha) = linhas.next() {
            if linha != "function enviarEmailDocumento(){" {
                continue;
            }
            let chamada = linhas.next().context("Função de e-mail sem janela")?;
            let (_, url) = chamada
                .strip_prefix("abrirJanela('")
                .and_then(|args| args.split_once("','"))
                .context("Janela de e-mail fora da forma observada")?;
            let (href, _) = url
                .split_once('\'')
                .context("Endereço da janela não literal")?;
            urls.push(conferir_endereco(instalacao, href, alvo)?);
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("Endereço de envio ausente ou ambíguo")
    };
    Ok(url.clone())
}

pub(crate) struct Email<'a> {
    pub(crate) de: &'a str,
    pub(crate) para: &'a str,
    pub(crate) assunto: &'a str,
    pub(crate) mensagem: &'a str,
}

fn seletor<'a>(form: Elemento<'a>, nome: &str) -> Result<Elemento<'a>> {
    let mut encontrados = form
        .elementos("select")
        .filter(|n| n.atributo("name") == Some(nome));
    let encontrado = encontrados.next().context("Seletor de e-mail ausente")?;
    ensure!(
        !encontrado.presente("disabled") && encontrados.next().is_none(),
        "Seletor de e-mail indisponível ou ambíguo"
    );
    Ok(encontrado)
}

pub(crate) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    alvo: (&str, &str),
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, ENVIAR.formulario)?;
    conferir_endereco(
        instalacao,
        form.atributo("action").context("Ação de envio ausente")?,
        alvo,
    )?;
    conferir_remetente_e_campos(form, email)?;
    let anexos = seletor(form, "selDocumentos")?;
    let mut anexos = anexos.elementos("option");
    let anexo = anexos
        .next()
        .context("Documento não está na lista de anexos")?;
    ensure!(
        anexo.atributo("value") == Some(alvo.1)
            && !anexo.presente("disabled")
            && anexos.next().is_none(),
        "Lista de anexos diferente do documento solicitado"
    );
    let rotulo = anexo
        .texto()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(
        !rotulo.is_empty() && !rotulo.contains(['±', '¥']),
        "Rótulo do anexo fora da forma observada"
    );
    let documentos = valor_da_lupa([(alvo.1, rotulo.as_str())]);
    Ok(derivar_submissao(
        &ENVIAR,
        instalacao,
        tela,
        unidade,
        &[
            ("selDe", email.de),
            ("hdnDestinatario", email.para),
            ("txtAssunto", email.assunto),
            ("txaMensagem", email.mensagem),
            ("hdnFlagEmail", "1"),
            ("hdnDocumentos", &documentos),
        ],
    )?)
}

pub(crate) fn aceita(tela: &HtmlServido) -> bool {
    let dom = arvore(tela);
    !dom.elementos("div").any(|no| {
        no.atributo("class")
            .is_some_and(|c| c.split_whitespace().any(|v| v == "alert-danger"))
    }) && scripts(&dom).any(|no| {
        no.texto()
            .lines()
            .any(|linha| linha.trim_start().starts_with(ACEITE))
    })
}

pub(crate) fn novo_registro(antes: AndamentosLidos, apos: AndamentosLidos) -> Result<String> {
    ensure!(
        antes.tipo == apos.tipo
            && antes.total_declarado == u64::try_from(antes.itens.len())?
            && apos.total_declarado == u64::try_from(apos.itens.len())?
            && antes.total_declarado.checked_add(1) == Some(apos.total_declarado),
        "Histórico incompleto ou alterado por outra operação"
    );
    let mut novos = apos.itens;
    for anterior in antes.itens {
        let indice = novos
            .iter()
            .position(|n| n == &anterior)
            .context("Histórico anterior divergente")?;
        novos.remove(indice);
    }
    let [novo] = novos.as_slice() else {
        anyhow::bail!("Histórico sem um único novo andamento")
    };
    let id = novo
        .descricao
        .strip_prefix("Envio de correspondência eletrônica ")
        .and_then(|d| d.split_whitespace().next())
        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .context("Novo andamento não é uma correspondência eletrônica")?;
    Ok(id.to_owned())
}

fn conferir_remetente_e_campos(form: Elemento<'_>, email: &Email<'_>) -> Result<()> {
    ensure!(
        form.elementos("button").any(|botao| {
            botao.atributo("name") == Some("btnEnviar")
                && botao.atributo("type") == Some("button")
                && botao.atributo("onclick") == Some("submeterFormulario();")
                && !botao.presente("disabled")
        }),
        "Botão de envio indisponível"
    );
    ensure!(
        seletor(form, "selDe")?
            .elementos("option")
            .filter(|n| { !n.presente("disabled") && n.atributo("value") == Some(email.de) })
            .count()
            == 1,
        "Remetente não oferecido ou ambíguo"
    );
    let assunto = form
        .elementos("input")
        .find(|n| n.atributo("name") == Some("txtAssunto"));
    if let Some(limite) = assunto
        .and_then(|n| n.atributo("maxlength"))
        .map(str::parse::<usize>)
        .transpose()?
    {
        ensure!(
            email.assunto.encode_utf16().count() <= limite,
            "Assunto excede o limite publicado"
        );
    }
    Ok(())
}

pub(crate) fn derivar_processo(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<SubmissaoDerivada> {
    const PROCESSO: OperacaoDeFormulario = OperacaoDeFormulario {
        acao: AcaoDoSei::ProcedimentoEnviarEmail,
        campos_ocultos_reescritos: &["hdnFlagEmail", "hdnDestinatario"],
        ..ENVIAR
    };
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, PROCESSO.formulario)?;
    crate::processo_email::conferir_endereco(
        instalacao,
        form.atributo("action").context("Ação de envio ausente")?,
        processo,
    )?;
    conferir_remetente_e_campos(form, email)?;
    let anexos = seletor(form, "selDocumentos")?;
    let mut ocultos = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some("hdnDocumentos"));
    ensure!(
        ocultos.next().and_then(|n| n.atributo("value")) == Some("") && ocultos.next().is_none(),
        "O formulário do processo já contém anexos"
    );
    ensure!(
        anexos.elementos("option").next().is_none(),
        "O formulário do processo oferece anexos distintos do cenário observado"
    );
    Ok(derivar_submissao(
        &PROCESSO,
        instalacao,
        tela,
        unidade,
        &[
            ("selDe", email.de),
            ("hdnDestinatario", email.para),
            ("txtAssunto", email.assunto),
            ("txaMensagem", email.mensagem),
            ("hdnFlagEmail", "1"),
        ],
    )?)
}

fn endereco_de_email(endereco: &str) -> bool {
    let Some((antes, depois)) = endereco.split_once('@') else {
        return false;
    };
    !antes.is_empty()
        && depois.split('.').all(|parte| !parte.is_empty())
        && depois.contains('.')
        && endereco
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+_@".contains(&b))
        && !depois.contains('@')
}

pub(crate) fn validar(email: &Email<'_>) -> Result<()> {
    ensure!(
        endereco_de_email(email.de) && endereco_de_email(email.para),
        "Remetente ou destinatário inválido"
    );
    ensure!(
        !email.assunto.trim().is_empty()
            && !email.assunto.contains(['\r', '\n', '\0'])
            && !email.mensagem.trim().is_empty()
            && !email.mensagem.contains('\0'),
        "Informe assunto em uma linha e mensagem não vazia"
    );
    Ok(())
}

const INCERTO: &str = "EnvioDeEmailIncerto: confira o histórico e não repita a confirmação";

pub(crate) fn confirmar<V: crate::processo_obter::EnvioDoProcesso>(
    rede: &mut crate::processo_concluir::escrita::Contador<'_, V>,
    sessao: &crate::processo_obter::SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    (id, nup): (&str, &str),
    arvore: &HtmlServido,
    cookie: &str,
    post: SubmissaoDerivada,
) -> Result<String> {
    use crate::formulario_web::enviar_submissao_via;
    use crate::historico_processo::{ler_andamentos, ler_link_do_historico};
    use crate::processo_concluir::escrita::obter_tela;
    use crate::visao_do_controle::EnvioDoControle as _;
    let historico = ler_link_do_historico(instalacao, arvore, id)?;
    let (antes, _) = obter_tela(rede, cookie, historico.as_str())?;
    let antes = ler_andamentos(&antes, nup)?;
    ensure!(
        antes.total_declarado == u64::try_from(antes.itens.len())?,
        "Histórico inicial incompleto"
    );
    let resposta = enviar_submissao_via(post, sessao.cookie, |pedido, cookie| {
        rede.post(pedido, cookie)
    });
    // A leitura independe da resposta do único POST.
    let (depois, _) = obter_tela(rede, cookie, historico.as_str()).context(INCERTO)?;
    let depois = ler_andamentos(&depois, nup).context(INCERTO)?;
    conferir_envio_e_historico(resposta, antes, depois)
}

fn conferir_envio_e_historico(
    resposta: std::result::Result<
        crate::formulario_web::RespostaDoEnvio,
        crate::formulario_web::ErroSubmissaoFormulario,
    >,
    antes: crate::historico_processo::AndamentosLidos,
    depois: crate::historico_processo::AndamentosLidos,
) -> Result<String> {
    use crate::formulario_web::{ErroSubmissaoFormulario, RespostaDoEnvio};

    let aceite = match resposta {
        Err(erro @ ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_)) => {
            let recusa = anyhow::Error::new(erro).context("EnvioDeEmailRecusadoPeloSei");
            if antes == depois {
                return Err(recusa);
            }
            return Err(recusa.context(INCERTO));
        }
        Err(erro) => return Err(erro).context(INCERTO),
        Ok(RespostaDoEnvio::Html(aceite)) => aceite,
        Ok(RespostaDoEnvio::Redirecionamento(_)) => anyhow::bail!(INCERTO),
    };
    ensure!(aceita(&aceite), INCERTO);
    novo_registro(antes, depois).context(INCERTO)
}

#[cfg(test)]
#[path = "web/tests_confirmacao.rs"]
mod tests_confirmacao;
