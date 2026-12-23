//! Prévia e confirmação sintética da anotação de um documento no bloco.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao,
    enviar_submissao_via, localizar_formulario,
};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::{Cli, configuracao, transporte};
use crate::{indice_local::IndiceLocal, instalacao::Instalacao};
use anyhow::{Context, ensure};
use serde_json::json;

const LISTA: &str = "rel_bloco_protocolo_listar";
const ACAO: AcaoDoSei = AcaoDoSei::RelBlocoProtocoloAlterar;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmRelBlocoProtocoloCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarRelBlocoProtocolo"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdProtocolo", "hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtAnotacao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AnotacaoDeDocumentoNoBloco,
    },
};

#[derive(PartialEq, Eq)]
struct IdentidadeDoFormulario {
    id_documento: String,
    sistema: String,
    unidade: String,
}

struct Oferta {
    url: String,
    identidade: IdentidadeDoFormulario,
}

struct Foto {
    observada: super::documentos::Foto,
    alvo: usize,
    oferta: Oferta,
}

fn chave_decimal<'a>(
    consulta: &ConsultaDoControlador<'a>,
    chave: &'static str,
) -> anyhow::Result<&'a str> {
    let valor = consulta.unico(chave)?;
    ensure!(
        !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit()),
        "IdentidadeNaoDecimal"
    );
    Ok(valor)
}

fn oferta(
    instalacao: &Instalacao,
    html: &HtmlServido,
    alvo: usize,
    bloco: &str,
) -> anyhow::Result<Oferta> {
    let dom = arvore(html);
    let tabela =
        unico(dom.com_id("tblProtocolosBlocos")).context("TabelaDeDocumentosNaoReconhecida")?;
    let linha = tabela
        .elementos("tr")
        .filter(|tr| tr.filhos().any(|no| no.nome() == "td"))
        .nth(alvo)
        .context("LinhaDoDocumentoAusente")?;
    let link = unico(linha.elementos("a").filter(|a| {
        a.elementos("img")
            .any(|img| img.atributo("title") == Some("Anotações"))
    }))
    .context("AnotacaoNaoOferecida")?;
    ensure!(
        link.atributo("href") == Some("javascript:void(0);"),
        "LinkDeAnotacaoNaoReconhecido"
    );
    let href = link
        .atributo("onclick")
        .and_then(|v| {
            v.strip_prefix(
                "infraLimparFormatarTrAcessada(this.parentNode.parentNode);acaoAlterar('",
            )?
            .strip_suffix("');")
        })
        .context("LinkDeAnotacaoNaoReconhecido")?;
    let url = conferir_endereco_relativo_por(instalacao, href, ACAO, "id_bloco", bloco)?;
    let (_, consulta) = href.split_once('?').context("ConsultaDeAnotacaoAusente")?;
    let q = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        q.sem_chaves_repetidas()
            && consulta.split('&').count() == 9
            && q.unico("id_bloco_anotacao") == Ok(bloco)
            && q.acao_de_origem() == Ok(LISTA)
            && q.unico("acao_retorno") == Ok(LISTA),
        "LinkDeAnotacaoNaoReconhecido"
    );
    Ok(Oferta {
        url,
        identidade: IdentidadeDoFormulario {
            id_documento: chave_decimal(&q, "id_documento")?.to_owned(),
            sistema: chave_decimal(&q, "infra_sistema")?.to_owned(),
            unidade: chave_decimal(&q, "infra_unidade_atual")?.to_owned(),
        },
    })
}

fn conferir_foto(
    foto: super::documentos::Foto,
    bloco: &str,
    alvo_bloco: super::documentos::AlvoBloco<'_>,
) -> anyhow::Result<Foto> {
    let alvo = foto.alvo_generico(alvo_bloco)?;
    let oferta = oferta(&foto.instalacao, &foto.html, alvo, bloco)?;
    foto.conferir_contexto(&oferta.identidade.sistema, &oferta.identidade.unidade)?;
    Ok(Foto {
        observada: foto,
        alvo,
        oferta,
    })
}

fn unico<'a>(mut itens: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let item = itens.next()?;
    itens.next().is_none().then_some(item)
}

fn anotacao_do_formulario(
    html: &HtmlServido,
    bloco: &str,
    id_documento: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, OPERACAO.formulario)?;
    for (nome, valor) in [
        ("hdnIdBloco", bloco),
        ("hdnIdProtocolo", id_documento),
        ("hdnInfraTipoPagina", "2"),
    ] {
        let campo = unico(
            form.descendentes()
                .filter(|e| e.atributo("name") == Some(nome)),
        )
        .context("IdentidadeDoFormularioAusenteOuAmbigua")?;
        ensure!(
            campo.nome() == "input"
                && campo.atributo("type") == Some("hidden")
                && !campo.presente("disabled")
                && campo.atributo("value") == Some(valor),
            "IdentidadeDoFormularioDivergente"
        );
    }
    let texto = unico(
        form.descendentes()
            .filter(|e| e.atributo("name") == Some("txtAnotacao")),
    )
    .context("TextoDeAnotacaoAusenteOuAmbiguo")?;
    ensure!(
        texto.nome() == "textarea"
            && texto.atributo("maxlength") == Some("2000")
            && !texto.presente("readonly")
            && !texto.presente("disabled"),
        "AnotacaoNaoEditavel"
    );
    Ok(texto.texto().replace("\r\n", "\n").replace('\r', "\n"))
}

pub(super) fn executar(
    cli: &Cli,
    tipo: crate::bloco::TipoBloco,
    bloco: &str,
    documento: Option<&str>,
    processo: Option<&str>,
    texto: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    ensure!(
        !bloco.is_empty() && bloco.bytes().all(|b| b.is_ascii_digit()),
        "IdentidadeDoBlocoInvalida"
    );
    let alvo = super::documentos::resolver_alvo(tipo, documento, processo)?;
    let texto = texto.replace("\r\n", "\n").replace('\r', "\n");
    ensure!(
        !texto.contains('\0') && texto.encode_utf16().count() <= 2000,
        "TextoDeAnotacaoInvalido"
    );
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoAnotar,
            sessao.origem(),
        )?;
    }
    let mut envio = EnvioHttps;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let foto = super::documentos::observar_tipado(
        Abertura::nova(&sessao, &colheita, &mut envio),
        cli.unidade.as_deref(),
        tipo,
        bloco,
    )?;
    let foto = conferir_foto(foto, bloco, alvo)?;
    let mut requisicoes = foto.observada.requisicoes + 1;
    let resposta = envio.get(&foto.oferta.url, sessao.cookie().valor()?)?;
    let codificacao =
        super::codificacao_da_tela(&resposta.mime).context("CharsetDeAnotacaoNaoConfirmado")?;
    let html = transporte::decodificar_resposta(resposta)?;
    let identidade = &foto.oferta.identidade;
    let anterior = anotacao_do_formulario(&html, bloco, &identidade.id_documento)?;
    ensure!(
        foto.observada
            .detalhe
            .itens
            .get(foto.alvo)
            .is_some_and(|i| i.anotacoes == anterior),
        "AnotacaoDivergenteEntreListaEFormulario"
    );
    let submissao = derivar_submissao(
        &OPERACAO,
        &foto.observada.instalacao,
        &TelaServida {
            url: &foto.oferta.url,
            html: &html,
            codificacao,
        },
        Some(&foto.observada.unidade),
        &[("txtAnotacao", &texto)],
    )?;
    let (_, consulta) = submissao
        .url()
        .split_once('?')
        .context("ActionDeAnotacaoSemConsulta")?;
    let q = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        q.sem_chaves_repetidas()
            && consulta.split('&').count() == 7
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("id_bloco") == Ok(bloco)
            && q.unico("id_bloco_anotacao") == Ok(bloco)
            && q.unico("infra_sistema") == Ok(identidade.sistema.as_str())
            && q.unico("infra_unidade_atual") == Ok(identidade.unidade.as_str()),
        "ActionDeAnotacaoDivergente"
    );
    let mut nomes = submissao
        .nomes_dos_campos()
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    nomes.sort_unstable();
    ensure!(
        nomes
            == [
                "hdnIdBloco",
                "hdnIdProtocolo",
                "hdnInfraTipoPagina",
                "sbmAlterarRelBlocoProtocolo",
                "txtAnotacao"
            ],
        "CamposDaAnotacaoDivergentes"
    );

    let alterado = confirmar && texto != anterior;
    if alterado {
        let limite = "Anotação não confirmada. Consulte o bloco antes de repetir";
        let resposta = enviar_submissao_via(
            submissao,
            sessao.cookie(),
            transporte::envio_post::enviar_post,
        );
        let releitura = super::documentos::reler(
            Abertura::nova(&sessao, &colheita, &mut envio),
            &foto.observada,
            bloco,
        )
        .context(limite)?;
        requisicoes += 1 + releitura.requisicoes;
        let releitura = conferir_foto(releitura, bloco, alvo).context(limite)?;
        let RespostaDoEnvio::Html(resposta) = resposta.context(limite)? else {
            return Err(FalhaLeitura::NaoConfirmado).context(limite);
        };
        let retornado =
            anotacao_do_formulario(&resposta, bloco, &identidade.id_documento).context(limite)?;
        let mut esperado = foto.observada.detalhe;
        esperado.itens.get_mut(foto.alvo).context(limite)?.anotacoes = texto.clone();
        ensure!(
            retornado == texto
                && releitura.oferta.identidade == *identidade
                && releitura.observada.detalhe == esperado,
            limite
        );
    }
    if cli.json {
        let payload = match alvo {
            super::documentos::AlvoBloco::Documento(doc) => json!({
                "unidade": foto.observada.unidade, "bloco": bloco, "documento": doc,
                "anotacao_anterior": anterior, "anotacao": texto,
                "confirmado": confirmar, "alterado": alterado, "requisicoes": requisicoes,
            }),
            super::documentos::AlvoBloco::Processo(proc) => json!({
                "unidade": foto.observada.unidade, "tipo": tipo.rotulo(), "bloco": bloco, "processo": proc,
                "anotacao_anterior": anterior, "anotacao": texto,
                "confirmado": confirmar, "alterado": alterado, "requisicoes": requisicoes,
            }),
        };
        println!("{}", payload);
    } else if alterado {
        match alvo {
            super::documentos::AlvoBloco::Documento(doc) => {
                println!("Anotação do documento {doc} conferida no bloco {bloco}.")
            }
            super::documentos::AlvoBloco::Processo(proc) => println!(
                "Anotação do processo {proc} conferida no bloco {bloco} ({}).",
                tipo.rotulo()
            ),
        }
    } else if confirmar {
        match alvo {
            super::documentos::AlvoBloco::Documento(doc) => {
                println!("O documento {doc} já tem a anotação solicitada no bloco {bloco}.")
            }
            super::documentos::AlvoBloco::Processo(proc) => println!(
                "O processo {proc} já tem a anotação solicitada no bloco {bloco} ({}).",
                tipo.rotulo()
            ),
        }
    } else {
        let desc = match alvo {
            super::documentos::AlvoBloco::Documento(doc) => format!("o documento {doc}"),
            super::documentos::AlvoBloco::Processo(proc) => format!("o processo {proc}"),
        };
        println!(
            "Prévia para {desc} do bloco {bloco}\nAnotação anterior\n{anterior}\nAnotação solicitada\n{texto}"
        );
    }
    Ok(())
}
