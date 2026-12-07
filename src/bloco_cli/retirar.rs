//! Prévia e confirmação da retirada singular de documento em bloco gerado.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, documentos};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, consulta_do_controlador,
    decodificar_atributo, derivar_submissao_com_action, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::legenda::Faixa;
use crate::tela_html::{Elemento, HtmlServido, arvore, javascript::destino_da_exclusao};
use crate::{Cli, configuracao};
use anyhow::{Context, ensure};
use serde_json::json;

#[cfg(test)]
mod acervo;

const ACAO: AcaoDoSei = AcaoDoSei::RelBlocoProtocoloExcluir;
const LISTA: AcaoDoSei = AcaoDoSei::RelBlocoProtocoloListar;
const FORM: &str = "frmRelBlocoProtocoloLista";
const FILTRO: &str = "txtPalavrasPesquisaRelBlocoProtocolo";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORM,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraNroItens",
        "hdnInfraItemId",
        "hdnInfraItensSelecionados",
        "hdnInfraPaginaAtual",
    ],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[FILTRO],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoRetiradoDoBloco,
    },
};

struct Oferta {
    destino: String,
    composta: String,
    sistema: String,
    unidade: String,
}

fn unica<'a>(mut tags: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let primeira = tags.next()?;
    tags.next().is_none().then_some(primeira)
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn campo(form: Elemento<'_>, nome: &str, tipo: &str, valor: &str) -> bool {
    unica(
        form.descendentes()
            .filter(|tag| tag.atributo("name") == Some(nome)),
    )
    .is_some_and(|tag| {
        tag.nome() == "input"
            && tag.atributo("type") == Some(tipo)
            && !tag.presente("disabled")
            && tag.atributo("value") == Some(valor)
    })
}

fn ler_oferta(
    instalacao: &Instalacao,
    html: &HtmlServido,
    bloco: &str,
    documento: &str,
    posicao: usize,
    total: usize,
) -> anyhow::Result<Oferta> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORM)?;
    let action = form
        .atributo("action")
        .context("FormularioDeRetiradaSemDestino")?;
    conferir_endereco_relativo_por(instalacao, action, LISTA, "id_bloco", bloco)?;
    let tabela =
        unica(form.com_id("tblProtocolosBlocos")).context("TabelaDeDocumentosNaoReconhecida")?;
    let linha = tabela
        .elementos("tr")
        .filter(|row| row.filhos().any(|e| e.nome() == "td"))
        .nth(posicao)
        .context("LinhaDoDocumentoAusente")?;
    let link = unica(linha.elementos("a").filter(|a| {
        a.elementos("img")
            .any(|img| img.atributo("title") == Some("Retirar Processo/Documento do Bloco"))
    }))
    .context("RetiradaNaoOferecida")?;
    let chamada = link
        .atributo("onclick")
        .and_then(|v| v.strip_prefix("acaoExcluir('"))
        .and_then(|v| v.strip_suffix("');"))
        .context("AcaoDeRetiradaNaoReconhecida")?;
    let sufixo = format!("','{documento}','G");
    let composta = chamada
        .strip_suffix(&sufixo)
        .context("DocumentoDaRetiradaDivergente")?;
    let (id, id_bloco) = composta
        .split_once('-')
        .context("IdentidadeDaRetiradaAusente")?;
    let ancora = format!("ID-{composta}");
    let checkbox = format!("chkInfraItem{posicao}");
    ensure!(
        decimal(id)
            && id_bloco == bloco
            && link.atributo("href") == Some(format!("#{ancora}").as_str())
            && unica(
                linha
                    .elementos("a")
                    .filter(|a| a.atributo("name") == Some(ancora.as_str()))
            )
            .is_some()
            && campo(linha, &checkbox, "checkbox", composta),
        "IdentidadeDaRetiradaDivergente"
    );
    for (nome, valor) in [
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraItemId", ""),
        ("hdnInfraItensSelecionados", ""),
        ("hdnInfraPaginaAtual", "0"),
        ("hdnInfraNroItens", &total.to_string()),
    ] {
        ensure!(
            campo(form, nome, "hidden", valor),
            "SelecaoDeRetiradaDivergente"
        );
    }
    ensure!(
        campo(form, FILTRO, "text", "")
            && !form
                .elementos("input")
                .any(|e| { e.atributo("type") == Some("checkbox") && e.presente("checked") }),
        "SelecaoDeRetiradaDivergente"
    );

    let mut destino = None;
    for script in dom.elementos("script").filter(|e| {
        !e.presente("src")
            && e.atributo("type")
                .is_none_or(|v| v.eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if !codigo.contains("function acaoExcluir(") {
            continue;
        }
        if let Some(url) =
            destino_da_exclusao(&codigo, FORM).context("AcaoDeRetiradaNaoReconhecida")?
        {
            ensure!(
                destino.replace(decodificar_atributo(url)).is_none(),
                "AcaoDeRetiradaAmbigua"
            );
        }
    }
    let destino = destino.context("DestinoDeRetiradaNaoOferecido")?;
    conferir_endereco_relativo_por(instalacao, &destino, ACAO, "id_bloco", bloco)?;
    let (_, query) = destino
        .split_once('?')
        .context("DestinoDeRetiradaNaoOferecido")?;
    let q = ConsultaDoControlador::ler(query)?;
    let sistema = q.unico("infra_sistema")?;
    let unidade = q.unico("infra_unidade_atual")?;
    ensure!(
        q.sem_chaves_repetidas()
            && query.split('&').count() == 6
            && q.acao_de_origem() == Ok(LISTA.como_na_url())
            && decimal(sistema)
            && decimal(unidade),
        "ContextoDaRetiradaDivergente"
    );
    Ok(Oferta {
        composta: composta.to_owned(),
        sistema: sistema.to_owned(),
        unidade: unidade.to_owned(),
        destino,
    })
}

fn conferir_retorno(
    resposta: RespostaDoEnvio,
    instalacao: &Instalacao,
    bloco: &str,
    oferta: &Oferta,
) -> anyhow::Result<()> {
    let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    let consulta = redir
        .localizacao()
        .and_then(|loc| consulta_do_controlador(loc, redir.url_do_envio()))
        .context("RetornoDeRetiradaAusente")?;
    conferir_endereco_relativo_por(
        instalacao,
        &format!("controlador.php?{consulta}"),
        LISTA,
        "id_bloco",
        bloco,
    )?;
    let q = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        q.sem_chaves_repetidas()
            && consulta.split('&').count() == 6
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("infra_sistema") == Ok(oferta.sistema.as_str())
            && q.unico("infra_unidade_atual") == Ok(oferta.unidade.as_str()),
        FalhaLeitura::NaoConfirmado
    );
    Ok(())
}

pub(super) fn executar(
    cli: &Cli,
    bloco: &str,
    documento: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    ensure!(decimal(bloco), "IdentidadeDoBlocoInvalida");
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    ensure!(
        !confirmar || sessao.origem() == "https://sei.test/sei",
        "ConfirmacaoDeRetiradaRestritaABancada"
    );
    let mut envio = EnvioHttps;
    let foto = documentos::observar(&sessao, cli.unidade.as_deref(), bloco, &mut envio)?;
    let posicao = foto.alvo(documento)?;
    let total = foto.detalhe.total_declarado;
    let oferta = ler_oferta(
        &foto.instalacao,
        &foto.html,
        bloco,
        documento,
        posicao,
        total,
    )?;
    foto.conferir_contexto(&oferta.sistema, &oferta.unidade)?;
    let codificacao = foto.codificacao.context("CharsetDaRetiradaNaoConfirmado")?;
    let submissao = derivar_submissao_com_action(
        &OPERACAO,
        &foto.instalacao,
        &TelaServida {
            url: &foto.url,
            html: &foto.html,
            codificacao,
        },
        Some(&foto.unidade),
        &[("hdnInfraItemId", &oferta.composta), (FILTRO, "")],
        Some(&oferta.destino),
    )?;
    if confirmar {
        let limite = "Retirada não confirmada. Consulte o bloco antes de repetir";
        let resposta = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c));
        let releitura = documentos::observar(&sessao, Some(&foto.unidade), bloco, &mut envio)
            .context(limite)?;
        conferir_retorno(resposta.context(limite)?, &foto.instalacao, bloco, &oferta)
            .context(limite)?;
        let mut esperado = foto.detalhe;
        esperado.itens.remove(posicao);
        esperado.total_declarado -= 1;
        esperado.faixa_observada = (esperado.total_declarado > 0).then_some(Faixa {
            inicio: 1,
            fim: esperado.total_declarado,
        });
        ensure!(releitura.detalhe == esperado, limite);
    }
    if cli.json {
        println!(
            "{}",
            json!({
                "unidade": foto.unidade, "bloco": bloco, "documento": documento, "total_anterior": total,
                "confirmado": confirmar, "retirado": confirmar, "requisicoes": if confirmar { 7 } else { 3 },
            })
        );
    } else if confirmar {
        println!(
            "Documento {documento} retirado do bloco {bloco} na unidade {}.",
            foto.unidade
        );
    } else {
        println!(
            "Prévia de retirada do documento {documento} do bloco {bloco} na unidade {}.",
            foto.unidade
        );
    }
    Ok(())
}
