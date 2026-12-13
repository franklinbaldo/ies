//! Troca temporária da vista S/N; não altera o cadastro de marcadores.
use super::conferir_unidade_da_lista;
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao_com_action, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::{ErroCatalogo, Estado, Selecao, ler_para_listagem};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{self, envio_post, sessao::ReferenciasDaSessao};
use anyhow::{Context, bail, ensure};
use regex::Regex;

const CAMPO: &str = "hdnMarcadoresFiltro";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorListar,
    formulario: "frmMarcadorLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[CAMPO],
    campos_ocultos_reescritos: &[CAMPO],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

fn codigo(estado: Estado) -> &'static str {
    match estado {
        Estado::Ativo => "S",
        Estado::Inativo => "N",
    }
}

pub(super) fn valor(html: &HtmlServido) -> Result<Option<Estado>, ErroCatalogo> {
    let dom = arvore(html);
    let mut campos = dom
        .elementos("input")
        .filter(|e| e.atributo("id") == Some(CAMPO) || e.atributo("name") == Some(CAMPO));
    let Some(campo) = campos.next() else {
        return Ok(None);
    };
    let mut forms = dom.com_id(OPERACAO.formulario);
    let form = forms.next().ok_or(ErroCatalogo::FiltroPersistente)?;
    if campos.next().is_some()
        || forms.next().is_some()
        || form.nome() != "form"
        || campo.atributo("id") != Some(CAMPO)
        || campo.atributo("name") != Some(CAMPO)
        || campo.atributo("type") != Some("hidden")
        || campo.presente("disabled")
        || !form.elementos("input").any(|e| e == campo)
    {
        return Err(ErroCatalogo::FiltroPersistente);
    }
    match campo.atributo("value") {
        Some("S") => Ok(Some(Estado::Ativo)),
        Some("N") => Ok(Some(Estado::Inativo)),
        _ => Err(ErroCatalogo::FiltroPersistente),
    }
}

pub(crate) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    estado: Estado,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let formulario = localizar_formulario(&dom, OPERACAO.formulario)?;
    ensure!(
        formulario.atributo("onsubmit").is_none(),
        "Envio de filtro nao reconhecido"
    );
    let chamada = format!("filtrar('{}')", codigo(estado));
    let mut ofertas = formulario
        .elementos("a")
        .filter_map(|e| e.atributo("onclick"))
        .map(str::trim)
        .filter(|atributo| atributo.starts_with("filtrar("));
    ensure!(
        ofertas
            .next()
            .is_some_and(|oferta| oferta.trim_end_matches(';') == chamada)
            && ofertas.next().is_none(),
        "Vista de marcadores nao oferecida"
    );
    ensure!(
        formulario.elementos("input").all(|campo| {
            let marcado = campo.atributo("type") == Some("checkbox") && campo.presente("checked");
            let tem_alvo = matches!(
                campo.atributo("name"),
                Some("hdnInfraItemId" | "hdnInfraItensSelecionados")
            ) && campo
                .atributo("value")
                .is_some_and(|valor| !valor.is_empty());
            !(marcado || tem_alvo)
        }),
        "Selecao de marcadores incompatível com a troca de vista"
    );
    let funcao = Regex::new(r"(?s)function\s+filtrar\s*\([^)]*\)\s*\{([^{}]*)\}")?;
    let action = Regex::new(r#"\.action\s*=\s*['"]([^'"]+)['"]"#)?;
    let mut destinos = Vec::new();
    for script in dom.elementos("script") {
        for c in funcao.captures_iter(&script.texto()) {
            let corpo = &c[1];
            ensure!(
                corpo.contains(OPERACAO.formulario)
                    && corpo.contains(CAMPO)
                    && corpo.contains(".submit("),
                "Script de filtro nao reconhecido"
            );
            destinos.extend(
                action
                    .captures_iter(corpo)
                    .map(|m| m[1].replace("&amp;", "&")),
            );
        }
    }
    let [destino] = destinos.as_slice() else {
        bail!("Action de filtro ausente ou ambigua");
    };
    ensure!(
        formulario.atributo("action") == Some(destino.as_str()),
        "Formulario e script publicam acoes diferentes"
    );
    Ok(derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[(CAMPO, codigo(estado))],
        Some(destino),
    )?)
}

fn enviar(pedido: SubmissaoDerivada, sessao: &ReferenciasDaSessao) -> anyhow::Result<HtmlServido> {
    match enviar_submissao_via(pedido, sessao.cookie(), envio_post::enviar_post)? {
        RespostaDoEnvio::Html(html) => Ok(html),
        RespostaDoEnvio::Redirecionamento(_) => bail!("Resposta de filtro redirecionada"),
    }
}

fn conferir(html: &HtmlServido, unidade: &str, estado: Estado) -> anyhow::Result<()> {
    conferir_unidade_da_lista(html, unidade)?;
    ensure!(valor(html)? == Some(estado), "Vista nao confirmada");
    Ok(())
}

fn conferir_restauracao(
    retorno: anyhow::Result<HtmlServido>,
    releitura: &HtmlServido,
    unidade: &str,
    anterior: Estado,
) -> anyhow::Result<()> {
    conferir(releitura, unidade, anterior)?;
    // O GET confirma a vista anterior mesmo quando o POST não entrega a resposta.
    if let Ok(retorno) = retorno {
        conferir(&retorno, unidade, anterior)?;
    }
    Ok(())
}

fn reler(
    sessao: &ReferenciasDaSessao,
    url: &str,
    unidade: &str,
) -> anyhow::Result<(HtmlServido, String)> {
    let resposta = transporte::get_https(url, sessao.cookie().valor()?)?;
    let mime = resposta.mime.clone();
    let html = transporte::decodificar_resposta(resposta)?;
    conferir_unidade_da_lista(&html, unidade)?;
    Ok((html, mime))
}

fn tela<'a>(url: &'a str, html: &'a HtmlServido, mime: &str) -> anyhow::Result<TelaServida<'a>> {
    Ok(TelaServida {
        url,
        html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(mime)
            .context("Charset nao comprovado")?,
    })
}

/// A resposta POST prova os itens (inclusive zero explícito); o GET posterior
/// prova o estado persistido. Restaurar antes de publicar qualquer resultado.
/// Nenhum retry ou relogin após o primeiro POST.
pub(super) fn consultar(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    estado: Estado,
) -> anyhow::Result<Selecao> {
    let (selecao, _) = consultar_com(
        sessao,
        instalacao,
        unidade,
        url,
        html,
        mime,
        estado,
        |post, _atual, _mime_atual| {
            ler_para_listagem(&post, estado)
                .map(|s| (s, 0))
                .map_err(Into::into)
        },
    )?;
    Ok(selecao)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn consultar_com<T>(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    estado: Estado,
    ler: impl FnOnce(HtmlServido, HtmlServido, &str) -> anyhow::Result<(T, u8)>,
) -> anyhow::Result<(T, u8)> {
    let anterior = valor(html)?.context("Filtro inicial ausente")?;
    ensure!(anterior != estado, "Troca desnecessaria");
    let aplicar = derivar(instalacao, &tela(url, html, mime)?, unidade, estado)?;
    let post = enviar(aplicar, sessao);
    // Mesmo quando a resposta POST não puder ser lida, consultar o estado
    // atual uma vez, para tentar restaurá-lo pelo formulário mais recente.
    let (atual, mime_atual) = reler(sessao, url, unidade)
        .context("Estado do filtro incerto; confira na interface antes de repetir")?;
    let observado = valor(&atual)
        .context("Filtro incerto apos POST; confira na interface antes de repetir")?
        .context("Filtro incerto apos POST; confira na interface antes de repetir")?;
    let mut extras = 0u8;
    let leitura = (|| -> anyhow::Result<T> {
        let post = post?;
        conferir(&post, unidade, estado)?;
        conferir(&atual, unidade, estado)?;
        let (resultado, reqs) = ler(post, atual.clone(), &mime_atual)?;
        extras = reqs;
        Ok(resultado)
    })();
    if observado == anterior {
        // O GET já confirma que não há estado a restaurar. Não publicar
        // resultado da troca nem enviar outro POST.
        bail!("Troca nao persistiu; filtro anterior confirmado");
    }
    let restaurar = (|| -> anyhow::Result<()> {
        let (para_voltar, mime_voltar) = if extras > 0 {
            reler(sessao, url, unidade)?
        } else {
            (atual, mime_atual)
        };
        let voltar = derivar(
            instalacao,
            &tela(url, &para_voltar, &mime_voltar)?,
            unidade,
            anterior,
        )?;
        let retorno = enviar(voltar, sessao);
        // Não repetir a restauração mesmo se a resposta ao POST falhar.
        let (final_, _) = reler(sessao, url, unidade)?;
        conferir_restauracao(retorno, &final_, unidade, anterior)
    })();
    restaurar
        .context("Restauracao do filtro nao confirmada; confira na interface antes de repetir")?;
    leitura.map(|valor| {
        let base = if extras > 0 { 5u8 } else { 4u8 };
        (valor, base.saturating_add(extras))
    })
}

pub(super) fn mudar(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    estado: Estado,
) -> anyhow::Result<(HtmlServido, String, u8)> {
    let aplicar = derivar(instalacao, &tela(url, html, mime)?, unidade, estado)?;
    let _post = enviar(aplicar, sessao)?;
    let (atual, mime_atual) = reler(sessao, url, unidade)?;
    conferir(&atual, unidade, estado)?;
    Ok((atual, mime_atual, 2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formulario_web::CodificacaoDaTela;

    #[test]
    fn get_confirma_restauracao_quando_post_nao_entrega_resposta() {
        let tela = |unidade, filtro| {
            HtmlServido::de_teste(&format!(
                "<a id='lnkInfraUnidade'>{unidade}</a><form id='frmMarcadorLista'>\
                 <input type='hidden' id='{CAMPO}' name='{CAMPO}' value='{filtro}'>\
                 </form>"
            ))
        };
        let sem_resposta = || Err(anyhow::anyhow!("corpo do POST indisponível"));
        assert!(conferir_restauracao(sem_resposta(), &tela("A", "S"), "A", Estado::Ativo).is_ok());
        for (unidade, filtro) in [("A", "N"), ("A", ""), ("B", "S")] {
            assert!(
                conferir_restauracao(sem_resposta(), &tela(unidade, filtro), "A", Estado::Ativo)
                    .is_err()
            );
        }
        assert!(
            conferir_restauracao(Ok(tela("A", "N")), &tela("A", "S"), "A", Estado::Ativo).is_err()
        );
    }

    #[test]
    fn deriva_oferta_e_preserva_ocultos() {
        let origem = "https://sei.test/sei";
        let instalacao = Instalacao::interpretar(origem).unwrap();
        let hash = "a".repeat(64);
        let acao = format!("controlador.php?acao=marcador_listar&infra_hash={hash}");
        let html = format!(
            r##"<form id="frmMarcadorLista" method="post" action="{acao}">
                <input type="hidden" id="hdnMarcadoresFiltro" name="hdnMarcadoresFiltro" value="S">
                <input type="hidden" name="hdnInfraItemId" value="">
                <a href="#" onclick="filtrar('N')">Inativos</a></form>
                <script>function filtrar(valor) {{
                    document.getElementById('hdnMarcadoresFiltro').value = valor;
                    document.getElementById('frmMarcadorLista').action = '{acao}';
                    document.getElementById('frmMarcadorLista').submit();
                }}</script>"##
        );
        let url = format!("{origem}/{acao}");
        for (texto, sucesso) in [
            (html.clone(), true),
            (html.replace("filtrar('N')", "filtrar('S')"), false),
            (
                html.replacen("acao=marcador_listar", "acao=marcador_cadastrar", 1),
                false,
            ),
            (html.replace("value=\"\">", "value=\"501\">"), false),
            (
                html.replace("controlador.php?", "https://outra.test/controlador.php?"),
                false,
            ),
        ] {
            let html = HtmlServido::de_teste(&texto);
            let tela = TelaServida {
                url: &url,
                html: &html,
                codificacao: CodificacaoDaTela::Utf8,
            };
            assert_eq!(valor(&html).unwrap(), Some(Estado::Ativo));
            let pedido = derivar(&instalacao, &tela, "A", Estado::Inativo);
            assert_eq!(pedido.is_ok(), sucesso);
            if let Ok(pedido) = pedido {
                assert_eq!(pedido.url(), url);
                assert_eq!(pedido.corpo(), b"hdnMarcadoresFiltro=N&hdnInfraItemId=");
            }
        }
    }
}
