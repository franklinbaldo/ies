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
    campos_usuario: &["selDe", "txtAssunto", "txaMensagem", "chkSinCCO"],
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
            if let Some((_, url)) = chamada
                .strip_prefix("abrirJanela('")
                .and_then(|args| args.split_once("','"))
            {
                let (href, _) = url
                    .split_once('\'')
                    .context("Endereço da janela não literal")?;
                urls.push(conferir_endereco(instalacao, href, alvo)?);
            } else if chamada.starts_with("infraAbrirJanelaModal(linkDocumentoEnviarEmail")
                || chamada.starts_with("abrirJanela(linkDocumentoEnviarEmail")
            {
                // A variável `linkDocumentoEnviarEmail` é conferida abaixo.
            } else {
                anyhow::bail!("Janela de e-mail fora da forma observada");
            }
        }
    }
    for href in
        crate::tela_html::javascript::variaveis_ativas_inline(&dom, "linkDocumentoEnviarEmail")
            .context("Declaração de envio de e-mail inválida")?
    {
        urls.push(conferir_endereco(instalacao, &href, alvo)?);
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

fn verificar_cco(form: Elemento<'_>, cco: bool) -> Result<()> {
    if !cco {
        return Ok(());
    }
    let mut caixas = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some("chkSinCCO"));
    let caixa = caixas.next().context("OpcaoDeCcoAusente")?;
    ensure!(
        !caixa.presente("disabled") && caixas.next().is_none(),
        "OpcaoDeCcoIndisponivel"
    );
    Ok(())
}

#[cfg(test)]
pub(crate) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    alvo: (&str, &str),
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<SubmissaoDerivada> {
    derivar_com_opcoes(instalacao, tela, alvo, unidade, email, false)
}

pub(crate) fn derivar_com_opcoes(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    alvo: (&str, &str),
    unidade: Option<&str>,
    email: &Email<'_>,
    cco: bool,
) -> Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, ENVIAR.formulario)?;
    conferir_endereco(
        instalacao,
        form.atributo("action").context("Ação de envio ausente")?,
        alvo,
    )?;
    let sel_de = conferir_remetente_e_campos(form, email)?;
    verificar_cco(form, cco)?;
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
    let mut campos = vec![
        ("selDe", sel_de),
        ("hdnDestinatario", email.para),
        ("txtAssunto", email.assunto),
        ("txaMensagem", email.mensagem),
        ("hdnFlagEmail", "1"),
        ("hdnDocumentos", &documentos),
    ];
    if cco {
        campos.push(("chkSinCCO", "on"));
    }
    Ok(derivar_submissao(
        &ENVIAR, instalacao, tela, unidade, &campos,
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

fn extrair_email_entre_angulos(texto: &str) -> Option<&str> {
    let (_, resto) = texto.rsplit_once('<')?;
    let email = resto.strip_suffix('>')?;
    endereco_de_email(email).then_some(email)
}

fn remetente_corresponde(valor_opcao: &str, pedido: &str) -> bool {
    valor_opcao == pedido
        || extrair_email_entre_angulos(valor_opcao)
            .is_some_and(|email| email.eq_ignore_ascii_case(pedido))
}

fn conferir_remetente_e_campos<'a>(form: Elemento<'a>, email: &Email<'_>) -> Result<&'a str> {
    ensure!(
        form.elementos("button").any(|botao| {
            botao.atributo("name") == Some("btnEnviar")
                && botao.atributo("type") == Some("button")
                && botao.atributo("onclick") == Some("submeterFormulario();")
                && !botao.presente("disabled")
        }),
        "Botão de envio indisponível"
    );
    let opcoes: Vec<_> = seletor(form, "selDe")?
        .elementos("option")
        .filter(|n| !n.presente("disabled"))
        .filter_map(|n| {
            n.atributo("value")
                .filter(|v| !v.is_empty() && *v != "null")
        })
        .filter(|valor| remetente_corresponde(valor, email.de))
        .collect();
    let [sel_de] = opcoes.as_slice() else {
        anyhow::bail!("Remetente não oferecido ou ambíguo");
    };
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
    Ok(sel_de)
}

#[cfg(test)]
pub(crate) fn derivar_processo(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<SubmissaoDerivada> {
    derivar_processo_com_opcoes(instalacao, tela, processo, unidade, email, false, None)
}

pub(crate) fn derivar_processo_com_opcoes(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    unidade: Option<&str>,
    email: &Email<'_>,
    cco: bool,
    hdn_documentos: Option<&str>,
) -> Result<SubmissaoDerivada> {
    const PROCESSO: OperacaoDeFormulario = OperacaoDeFormulario {
        acao: AcaoDoSei::ProcedimentoEnviarEmail,
        ..ENVIAR
    };
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, PROCESSO.formulario)?;
    crate::processo_email::conferir_endereco(
        instalacao,
        form.atributo("action").context("Ação de envio ausente")?,
        processo,
    )?;
    let sel_de = conferir_remetente_e_campos(form, email)?;
    verificar_cco(form, cco)?;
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
    let mut campos = vec![
        ("selDe", sel_de),
        ("hdnDestinatario", email.para),
        ("txtAssunto", email.assunto),
        ("txaMensagem", email.mensagem),
        ("hdnFlagEmail", "1"),
    ];
    if let Some(docs) = hdn_documentos {
        campos.push(("hdnDocumentos", docs));
    }
    if cco {
        campos.push(("chkSinCCO", "on"));
    }
    Ok(derivar_submissao(
        &PROCESSO, instalacao, tela, unidade, &campos,
    )?)
}

pub(crate) fn endereco_de_email(endereco: &str) -> bool {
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

fn remetente_valido(remetente: &str) -> bool {
    if endereco_de_email(remetente) {
        return true;
    }
    let Some((rotulo, _)) = remetente.rsplit_once('<') else {
        return false;
    };
    !rotulo.trim().is_empty()
        && !rotulo.contains(['\r', '\n', '\0'])
        && extrair_email_entre_angulos(remetente).is_some()
}

pub(crate) fn validar(email: &Email<'_>) -> Result<()> {
    let destinatarios_ok = !email.para.is_empty() && email.para.split(';').all(endereco_de_email);
    ensure!(
        remetente_valido(email.de) && destinatarios_ok,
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

#[cfg(test)]
mod tests_remetente {
    use super::*;
    use crate::tela_html::HtmlServido;

    #[test]
    fn aceita_remetente_rotulado_e_resolve_pelo_valor_ou_email() {
        let instalacao = Instalacao::interpretar("https://sei.test").unwrap();
        let html = HtmlServido::de_teste(
            r#"<form id="frmEmail" method="post" action="controlador.php?acao=procedimento_enviar_email&amp;acao_origem=procedimento_enviar_email&amp;id_procedimento=10&amp;arvore=1&amp;infra_hash=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef">
            <button name="btnEnviar" type="button" onclick="submeterFormulario();">Enviar</button>
            <select name="selDe" id="selDe"><option value="null">&nbsp;</option><option value="ORGAO1/Unidade &lt;teste@dominio.gov.br&gt;">ORGAO1/Unidade</option></select>
            <input type="hidden" name="hdnDestinatario" value="">
            <input type="text" name="txtAssunto" maxlength="200">
            <textarea name="txaMensagem"></textarea>
            <input type="hidden" name="hdnFlagEmail" value="1">
            <input type="hidden" name="hdnDocumentos" value="">
            <select name="selDocumentos" id="selDocumentos" multiple></select>
            </form>"#,
        );
        let tela = TelaServida {
            url: "https://sei.test/controlador.php?acao=procedimento_enviar_email&id_procedimento=10",
            html: &html,
            codificacao: crate::formulario_web::CodificacaoDaTela::Iso88591,
        };
        for de in [
            "ORGAO1/Unidade <teste@dominio.gov.br>",
            "teste@dominio.gov.br",
        ] {
            let email = Email {
                de,
                para: "dest@example.test",
                assunto: "Assunto",
                mensagem: "Mensagem",
            };
            assert!(validar(&email).is_ok(), "{de}");
            let sub = derivar_processo(&instalacao, &tela, "10", None, &email).unwrap();
            let corpo = String::from_utf8_lossy(sub.corpo());
            assert!(
                corpo.contains("selDe=ORGAO1%2FUnidade+%3Cteste%40dominio.gov.br%3E"),
                "{corpo}"
            );
        }
        assert!(
            validar(&Email {
                de: " <teste@dominio.gov.br>",
                para: "dest@example.test",
                assunto: "Assunto",
                mensagem: "Mensagem",
            })
            .is_err()
        );
    }

    #[test]
    fn corresponde_var_link_documento_enviar_email() {
        let inst = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let html = HtmlServido::de_teste(&format!(
            "<script>var linkDocumentoEnviarEmail = 'controlador.php?acao=documento_enviar_email&id_procedimento=10&id_documento=20&infra_hash={}';</script>",
            "a".repeat(64)
        ));
        let url = link_do_formulario(&inst, &html, ("10", "20")).unwrap();
        assert!(
            url.starts_with("https://sei.test/sei/controlador.php?acao=documento_enviar_email")
        );
    }
}
