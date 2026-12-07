//! Oferta de correspondência eletrônica do processo (PEN1 e Goiás).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento_email::web::scripts;
use crate::instalacao::Instalacao;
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

pub(crate) fn tentar_enviar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    use crate::arvore_processo::janela_email_do_processo;
    use crate::cli_processo::{Processo, ProcessoAcao};
    use crate::documento_email::web::{self, Email};
    use crate::formulario_web::TelaServida;
    use crate::pagina_do_controle::codificacao_da_tela;
    use crate::processo_concluir::escrita::{Contador, leitura, obter_tela};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::abrir_para_escrever;
    use crate::visao_do_controle::EnvioHttps;

    let crate::Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::EnviarEmail {
                numero,
                de,
                para,
                assunto,
                mensagem,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let email = Email {
        de,
        para,
        assunto,
        mensagem,
    };
    Some(web::validar(&email).and_then(|()| {
        com_sessao(cli, |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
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
            let (janela, _) = obter_tela(&mut rede, &acoes.cookie, janela.as_str())?;
            let url = link_do_formulario(&instalacao, &janela, alvo)?;
            let (html, mime) = obter_tela(&mut rede, &acoes.cookie, &url)?;
            let post = web::derivar_processo(
                &instalacao,
                &TelaServida {
                    url: &url,
                    html: &html,
                    codificacao: codificacao_da_tela(&mime)
                        .context("Charset da tela de envio não reconhecido")?,
                },
                alvo,
                aberto.unidade.as_deref(),
                &email,
            )?;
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
    }))
}
