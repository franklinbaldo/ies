//! Oferta de correspondência eletrônica do processo (PEN1 e Goiás).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento_email::web::scripts;
use crate::documento_email::web::{self, Email};
use crate::formulario_web::TelaServida;
use crate::indice_local::{ChaveDoLink, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::{HtmlServido, arvore};
use anyhow::{Context, Result, ensure};

pub(crate) const ACAO: AcaoDoSei = AcaoDoSei::ProcedimentoEnviarEmail;

pub(crate) fn conferir_endereco(inst: &Instalacao, url: &str, processo: &str) -> Result<String> {
    let url = conferir_endereco_relativo_por(inst, url, ACAO, "id_procedimento", processo)?;
    let consulta = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q))?;
    ensure!(
        consulta.valores("id_documento").next().is_none(),
        "Oferta não corresponde ao processo inteiro"
    );
    Ok(url)
}

fn conferir_endereco_guardado(inst: &Instalacao, url: &str, processo: &str) -> Result<String> {
    let prefixo = format!("{}/", inst.url_base());
    let relativo = url
        .strip_prefix(&prefixo)
        .context("Oferta guardada fora da instalação")?;
    conferir_endereco(inst, relativo, processo)
}

pub(crate) fn link_do_formulario(
    inst: &Instalacao,
    tela: &HtmlServido,
    processo: &str,
) -> Result<String> {
    let dom = arvore(tela);
    let mut urls = Vec::new();
    for script in scripts(&dom) {
        let texto = script.texto();
        let mut linhas = texto.lines().map(str::trim);
        while let Some(linha) = linhas.next() {
            if let Some(literal) = linha.strip_prefix("var linkProcedimentoEnviarEmail = '") {
                let href = literal
                    .strip_suffix("';")
                    .context("Variável de envio fora da forma original")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            } else if linha == "function enviarEmailProcedimento(){" {
                let chamada = linhas.next().context("Função de envio sem janela")?;
                let (_, url) = chamada
                    .strip_prefix("abrirJanela('")
                    .and_then(|a| a.split_once("','"))
                    .context("Janela de envio fora da forma original")?;
                let (href, _) = url
                    .split_once('\'')
                    .context("Endereço de envio não literal")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            }
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("Endereço de envio do processo ausente ou ambíguo")
    };
    Ok(url.clone())
}

struct PedidoEnvio<'a> {
    processo: &'a str,
    unidade: Option<&'a str>,
    email: &'a Email<'a>,
    cco: bool,
    documentos: &'a [crate::documento::NumeroDocumento],
}

fn montar_submissao<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    pedido: PedidoEnvio<'_>,
) -> Result<(crate::formulario_web::SubmissaoDerivada, Vec<String>)> {
    if pedido.documentos.is_empty() {
        let post = web::derivar_processo_com_opcoes(
            instalacao,
            tela,
            pedido.processo,
            pedido.unidade,
            pedido.email,
            pedido.cco,
            None,
        )?;
        return Ok((post, Vec::new()));
    }
    let url_lupa =
        crate::documento_email::anexos::url_lupa_documentos(instalacao, tela, pedido.processo)?;
    let selecionados = crate::documento_email::anexos::selecionar_documentos(
        rede,
        cookie,
        &url_lupa,
        pedido.documentos,
    )?;
    let hdn = crate::formulario_web::valor_da_lupa(
        selecionados
            .iter()
            .map(|d| (d.id_documento.as_str(), d.rotulo.as_str())),
    );
    let numeros = selecionados.iter().map(|d| d.numero_sei.clone()).collect();
    let post = web::derivar_processo_com_opcoes(
        instalacao,
        tela,
        pedido.processo,
        pedido.unidade,
        pedido.email,
        pedido.cco,
        Some(&hdn),
    )?;
    Ok((post, numeros))
}

fn ler_formulario<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    url: &str,
    pedido: PedidoEnvio<'_>,
) -> Result<(crate::formulario_web::SubmissaoDerivada, Vec<String>)> {
    let (html, mime) = obter_tela(rede, cookie, url)?;
    let tela = TelaServida {
        url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Charset da tela de envio não reconhecido")?,
    };
    montar_submissao(rede, cookie, instalacao, &tela, pedido)
}

/// Uma oferta guardada pode estar vencida, mas uma recusa de transporte não
/// autoriza nova navegação. Só 404/410 ou formulário/escopo desmentido permitem
/// voltar à janela publicada na árvore fresca.
fn tentar_formulario_guardado<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    url: &str,
    pedido: PedidoEnvio<'_>,
) -> Result<Option<(crate::formulario_web::SubmissaoDerivada, Vec<String>)>> {
    let Ok(url) = conferir_endereco_guardado(instalacao, url, pedido.processo) else {
        return Ok(None);
    };
    let (html, mime) = match obter_tela(rede, cookie, &url) {
        Ok(tela) => tela,
        Err(FalhaDaTela::Transporte(crate::transporte::FalhaTransporte::Status(status)))
            if matches!(status.status, 404 | 410) =>
        {
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Charset da tela de envio não reconhecido")?,
    };
    if pedido.documentos.is_empty() {
        return Ok(web::derivar_processo_com_opcoes(
            instalacao,
            &tela,
            pedido.processo,
            pedido.unidade,
            pedido.email,
            pedido.cco,
            None,
        )
        .ok()
        .map(|post| (post, Vec::new())));
    }
    Ok(Some(montar_submissao(
        rede, cookie, instalacao, &tela, pedido,
    )?))
}

pub(crate) fn tentar_enviar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    use crate::arvore_processo::janela_email_do_processo;
    use crate::cli_processo::{Processo, ProcessoAcao};
    use crate::documento_email::ProcessoEnviarEmailArgs;
    use crate::processo_concluir::escrita::{Contador, leitura};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::abrir_para_escrever;
    use crate::visao_do_controle::EnvioHttps;

    let crate::Domain::Processo(Processo {
        acao: Some(ProcessoAcao::EnviarEmail(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let ProcessoEnviarEmailArgs {
        numero,
        de,
        para,
        cco,
        documentos,
        assunto,
        mensagem,
        confirmar,
    } = args;
    Some((|| {
        let destinatarios = crate::documento_email::anexos::juntar_destinatarios(para)?;
        let email = Email {
            de,
            para: &destinatarios,
            assunto,
            mensagem,
        };
        web::validar(&email)?;
        com_sessao(cli, |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir(
                    crate::origem_de_treinamento::Escrita::ProcessoEnviarEmail,
                    sessao.origem,
                )?;
            }
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let (aberto, acoes) = abrir_para_escrever(
                sessao,
                &leitura(numero, cli.unidade.as_deref(), true),
                indice,
                &mut rede,
            )?;
            let alvo = aberto.arvore.processo.id.as_str();
            let janela =
                janela_email_do_processo(&instalacao, acoes.html_da_arvore.as_str(), alvo)?;
            let geracao = crate::sessao_login::geracao_da_sessao(&acoes.cookie);
            let unidade_id = unidade_dos_links(sessao.url_do_controle).ok();
            let chave = unidade_id.as_deref().map(|unidade| ChaveDoLink {
                geracao_sessao: &geracao,
                unidade,
                acao: ACAO,
                alvo,
            });
            let url_guardada = chave
                .and_then(|chave| indice.link(&instalacao, chave))
                .map(|url| url.url().to_owned());
            let pedido = || PedidoEnvio {
                processo: alvo,
                unidade: aberto.unidade.as_deref(),
                email: &email,
                cco: *cco,
                documentos,
            };
            let formulario = if let Some(url) = url_guardada {
                match tentar_formulario_guardado(
                    &mut rede,
                    &acoes.cookie,
                    &instalacao,
                    &url,
                    pedido(),
                )? {
                    Some(formulario) => Some(formulario),
                    None => {
                        if let Some(chave) = chave {
                            indice.esquecer_link_lido(&instalacao, chave, &url);
                        }
                        None
                    }
                }
            } else {
                None
            };
            let (post, anexos_selecionados) = if let Some(formulario) = formulario {
                formulario
            } else {
                let (tela, _) = obter_tela(&mut rede, &acoes.cookie, janela.as_str())?;
                let url = link_do_formulario(&instalacao, &tela, alvo)?;
                let res = ler_formulario(&mut rede, &acoes.cookie, &instalacao, &url, pedido())?;
                if let Some(chave) = chave {
                    indice.guardar_link(&instalacao, chave, &url);
                }
                res
            };
            let correspondencia = if *confirmar {
                Some(web::confirmar(
                    &mut rede,
                    sessao,
                    &instalacao,
                    (alvo, numero.as_str()),
                    &acoes.html_da_arvore,
                    &acoes.cookie,
                    post,
                )?)
            } else {
                None
            };
            let estado = if correspondencia.is_some() {
                "confirmado"
            } else {
                "previa"
            };
            if cli.json {
                let mut valor = serde_json::json!({
                    "processo": numero.as_str(),
                    "id_procedimento": alvo,
                    "para": para.iter().map(|p| p.trim()).collect::<Vec<_>>(),
                    "cco": cco,
                    "documentos": anexos_selecionados,
                    "correspondencia": correspondencia,
                    "estado": estado,
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!("Envio do processo {} ({estado})", numero.as_str());
            }
            Ok(())
        })
    })())
}
