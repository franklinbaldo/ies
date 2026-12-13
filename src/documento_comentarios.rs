use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::instalacao::Instalacao;
use crate::processo_comentarios::{
    ComentariosLidos, PaginaDaLista, TelaDosComentarios, VisaoDosComentarios, ler_pagina_da_lista,
    ler_tela,
};
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroDocumentoObter, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso,
    abrir_documento_na_arvore_com_controle,
};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain, configuracao, relogin_cli};
use anyhow::{Context, ensure};

mod paginacao;
mod reuso;

struct ConsultaDocumental {
    lista: ComentariosLidos,
    legenda: crate::legenda::Legenda,
    html: Option<HtmlServido>,
    mime: Option<String>,
    unidade: Option<String>,
    cadastro: Option<CadastroDoComentario>,
}

struct CadastroDoComentario {
    url: String,
    html: Option<HtmlServido>,
    mime: Option<String>,
}

fn unidade_do_formulario(html: &HtmlServido, formulario: &str) -> Option<String> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, formulario).ok()?;
    let action = form.atributo("action")?;
    crate::consulta_do_controlador::id_decimal(action, "infra_unidade_atual")
        .ok()
        .map(str::to_owned)
}

const RELACAO: &str = "id_rel_protocolo_protocolo";
const ACAO: AcaoDoSei = AcaoDoSei::ComentarioListar;

fn conferir_url(
    instalacao: &Instalacao,
    href: &str,
    acao: AcaoDoSei,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<String> {
    conferir_endereco_relativo_por(instalacao, href, acao, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao, href, acao, RELACAO, relacao,
    )?)
}

fn link(
    instalacao: &Instalacao,
    html: &str,
    documento: &str,
    processo: &str,
) -> anyhow::Result<(String, String)> {
    let barra = barra_do_no(html, documento)?.context("BarraDoDocumentoAusente")?;
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = links
        .next()
        .context("ComentariosDoDocumentoNaoOferecidos")?;
    ensure!(
        links.next().is_none(),
        "LinkDeComentariosDoDocumentoAmbiguo"
    );
    let query = href
        .strip_prefix("controlador.php?")
        .context("LinkDeComentariosDoDocumentoInvalido")?;
    let consulta = ConsultaDoControlador::ler(query)?;
    let relacao = consulta.unico(RELACAO)?;
    ensure!(
        !relacao.is_empty() && relacao.bytes().all(|b| b.is_ascii_digit()),
        "RelacaoDoDocumentoInvalida"
    );
    Ok((
        conferir_url(instalacao, href, ACAO, processo, relacao)?,
        relacao.to_owned(),
    ))
}

/// Endereço publicado pelo nó do documento e a chave usada pelo índice.
pub(crate) fn oferta_da_arvore(
    instalacao: &Instalacao,
    html: &str,
    documento: &str,
    processo: &str,
) -> Option<(String, String)> {
    let (url, _) = link(instalacao, html, documento, processo).ok()?;
    Some((reuso::alvo_documental(processo, documento), url))
}

fn ler_pagina_documental(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<PaginaDaLista> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmComentarioLista");
    let form = forms
        .next()
        .context("FormularioDeComentariosDoDocumentoAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDeComentariosDoDocumentoInvalido"
    );
    let action = form
        .atributo("action")
        .context("AcaoDosComentariosDoDocumentoAusente")?;
    conferir_url(instalacao, action, ACAO, processo, relacao)?;
    let pagina = ler_pagina_da_lista(html)?;
    ensure!(
        pagina.visao == VisaoDosComentarios::Protocolo,
        "VisaoDosComentariosNaoDocumental"
    );
    Ok(pagina)
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<ComentariosLidos> {
    let pagina = ler_pagina_documental(instalacao, html, processo, relacao)?;
    Ok(ComentariosLidos {
        visao: pagina.visao,
        total_declarado: pagina.legenda.total,
        itens: pagina.itens,
    })
}

fn url_do_cadastro(
    instalacao: &Instalacao,
    location: Option<&str>,
    lista: &str,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<String> {
    let consulta = location
        .and_then(|loc| crate::formulario_web::consulta_do_controlador(loc, lista))
        .context("RedirecionamentoDeComentariosNaoComprovado")?;
    conferir_url(
        instalacao,
        &format!("controlador.php?{consulta}"),
        AcaoDoSei::ComentarioCadastrar,
        processo,
        relacao,
    )
}

fn cadastro_publicado(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    relacao: &str,
    unidade: Option<&str>,
) -> Option<CadastroDoComentario> {
    let href = crate::processo_comentar_web::endereco_do_cadastro(html).ok()?;
    let url = conferir_url(
        instalacao,
        &href,
        AcaoDoSei::ComentarioCadastrar,
        processo,
        relacao,
    )
    .ok()?;
    if unidade.is_some_and(|unidade| {
        crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual") != Ok(unidade)
    }) {
        return None;
    }
    Some(CadastroDoComentario {
        url,
        html: None,
        mime: None,
    })
}

fn ler_cadastro_vazio(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<ComentariosLidos> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmComentarioCadastro");
    let form = forms
        .next()
        .context("CadastroDeComentariosDoDocumentoAusente")?;
    ensure!(
        forms.next().is_none(),
        "CadastroDeComentariosDoDocumentoAmbiguo"
    );
    let action = form
        .atributo("action")
        .context("AcaoDoCadastroDeComentariosAusente")?;
    conferir_url(
        instalacao,
        action,
        AcaoDoSei::ComentarioCadastrar,
        processo,
        relacao,
    )?;
    ensure!(
        matches!(ler_tela(html)?, TelaDosComentarios::CadastroSemComentarios),
        "CadastroSemComentariosNaoComprovado"
    );
    Ok(ComentariosLidos {
        visao: VisaoDosComentarios::Protocolo,
        total_declarado: 0,
        itens: Vec::new(),
    })
}

fn consultar<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    instalacao: &Instalacao,
    (processo, relacao): (&str, &str),
    url: &str,
    cookie: &str,
) -> anyhow::Result<ConsultaDocumental> {
    let resposta = rede.get_sem_seguir(url, cookie)?;
    if resposta.resposta.status_code == 302 {
        let cadastro = url_do_cadastro(
            instalacao,
            resposta.localizacao.as_deref(),
            url,
            processo,
            relacao,
        )?;
        let (html, mime) = obter_tela(rede, cookie, &cadastro).map_err(|falha| match falha {
            FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
            FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
            FalhaDaTela::Redirecionada => {
                anyhow::anyhow!("RedirecionamentoDeComentariosNaoComprovado")
            }
        })?;
        let lista = ler_cadastro_vazio(instalacao, &html, processo, relacao)?;
        let unidade = unidade_do_formulario(&html, "frmComentarioCadastro").filter(|unidade| {
            crate::consulta_do_controlador::id_decimal(&cadastro, "infra_unidade_atual")
                == Ok(unidade.as_str())
        });
        return Ok(ConsultaDocumental {
            lista,
            legenda: crate::legenda::Legenda {
                total: 0,
                faixa: None,
            },
            html: None,
            mime: None,
            unidade,
            cadastro: Some(CadastroDoComentario {
                url: cadastro,
                html: Some(html),
                mime: Some(mime),
            }),
        });
    }
    let mime = resposta.resposta.mime.clone();
    let html = crate::transporte::decodificar_resposta(resposta.resposta).map_err(|falha| {
        if matches!(
            falha,
            crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle
        ) {
            anyhow::Error::new(crate::erro_publico::SessaoEncerrada)
        } else {
            anyhow::Error::new(falha)
        }
    })?;
    let pagina = ler_pagina_documental(instalacao, &html, processo, relacao)?;
    let lista = ComentariosLidos {
        visao: pagina.visao,
        total_declarado: pagina.legenda.total,
        itens: pagina.itens,
    };
    let unidade = unidade_do_formulario(&html, "frmComentarioLista");
    let cadastro = cadastro_publicado(instalacao, &html, processo, relacao, unidade.as_deref());
    Ok(ConsultaDocumental {
        lista,
        legenda: pagina.legenda,
        html: Some(html),
        mime: Some(mime),
        unidade,
        cadastro,
    })
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Comentarios {
                numero,
                pagina,
                todas,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    let alcance = crate::paginacao_infra::AlcanceDaLista::de_opcoes(*pagina, *todas);
    Some(listar(cli, numero, processo.as_ref(), alcance))
}

struct LeituraDosComentarios {
    numero: String,
    id_documento: String,
    processo_nup: String,
    id_procedimento: String,
    lista: ComentariosLidos,
    legenda: crate::legenda::Legenda,
    html: Option<HtmlServido>,
    mime: Option<String>,
    faixa_observada: Option<crate::legenda::Faixa>,
    pagina_atual: Option<usize>,
    lista_completa: bool,
    url_lista: String,
    relacao: String,
    cadastro: Option<CadastroDoComentario>,
    requisicoes: u8,
}

#[derive(Debug, thiserror::Error)]
enum FalhaDaLeituraDosComentarios {
    #[error(transparent)]
    Transporte(#[from] FalhaTransporte),
    #[error(transparent)]
    Documento(#[from] ErroDocumentoObter),
    #[error(transparent)]
    SessaoEncerrada(#[from] crate::erro_publico::SessaoEncerrada),
    #[error("{0}")]
    Outra(String),
}

fn ler_documento(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &crate::indice_local::IndiceLocal,
    controle: Option<crate::transporte::envio_post::TelaDoControle>,
    alcance: crate::paginacao_infra::AlcanceDaLista,
) -> Result<LeituraDosComentarios, FalhaDaLeituraDosComentarios> {
    let instalacao = Instalacao::interpretar(sessao.origem)
        .ok_or_else(|| FalhaDaLeituraDosComentarios::Outra("InstalacaoInvalida".to_owned()))?;
    let mut envio = EnvioHttps;
    let mut rede = Contador::novo(&mut envio);
    if let Some(mut leitura) = reuso::tentar(sessao, pedido, indice, &instalacao, &mut rede)? {
        paginacao::aplicar_alcance(
            &mut leitura,
            &instalacao,
            sessao.cookie,
            pedido.unidade,
            alcance,
            &mut rede,
        )?;
        return Ok(leitura);
    }
    let aberto =
        abrir_documento_na_arvore_com_controle(sessao, pedido, indice, &mut rede, controle)?;
    let (url, relacao) = link(
        &instalacao,
        &aberto.html,
        &aberto.id_documento,
        &aberto.processo.id,
    )
    .map_err(|erro| FalhaDaLeituraDosComentarios::Outra(erro.to_string()))?;
    let consulta = consultar(
        &mut rede,
        &instalacao,
        (&aberto.processo.id, &relacao),
        &url,
        &aberto.cookie,
    )
    .map_err(|erro| {
        if erro
            .chain()
            .any(|causa| causa.is::<crate::erro_publico::SessaoEncerrada>())
        {
            FalhaDaLeituraDosComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        } else {
            FalhaDaLeituraDosComentarios::Outra(erro.to_string())
        }
    })?;
    if let Some(unidade) = consulta.unidade.as_deref() {
        reuso::guardar(sessao, indice, &instalacao, &aberto, &url, unidade);
    }
    let mut leitura = LeituraDosComentarios {
        numero: aberto.numero,
        id_documento: aberto.id_documento,
        processo_nup: aberto.processo.nup,
        id_procedimento: aberto.processo.id,
        lista: consulta.lista,
        legenda: consulta.legenda,
        html: consulta.html,
        mime: consulta.mime,
        faixa_observada: None,
        pagina_atual: None,
        lista_completa: true,
        url_lista: url,
        relacao,
        cadastro: consulta.cadastro,
        requisicoes: rede.feitas(),
    };
    paginacao::aplicar_alcance(
        &mut leitura,
        &instalacao,
        sessao.cookie,
        pedido.unidade.or(aberto.unidade.as_deref()),
        alcance,
        &mut rede,
    )?;
    Ok(leitura)
}

fn sessao_encerrada(erro: &FalhaDaLeituraDosComentarios) -> bool {
    match erro {
        FalhaDaLeituraDosComentarios::Documento(erro) => erro.sessao_encerrada(),
        FalhaDaLeituraDosComentarios::Transporte(erro) => erro.sessao_encerrada(),
        FalhaDaLeituraDosComentarios::SessaoEncerrada(_) => true,
        FalhaDaLeituraDosComentarios::Outra(_) => false,
    }
}

fn listar(
    cli: &Cli,
    numero: &crate::documento::NumeroDocumento,
    processo: Option<&crate::processo::NumeroProcesso>,
    alcance: crate::paginacao_infra::AlcanceDaLista,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let pedido = PedidoDoDocumento {
        numero,
        processo,
        unidade: cli.unidade.as_deref(),
        anexo: PedidoDoAnexo::default(),
    };
    let ler_com_controle = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let referencias =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
        let sessao = SessaoDoProcesso {
            url_do_controle: referencias.url_do_controle(),
            origem: referencias.origem(),
            cookie: referencias.cookie(),
        };
        let controle = relogin_cli::tela_do_proprio_relogin(&referencias, controle_login);
        ler_documento(&sessao, &pedido, &indice, controle, alcance)
    };
    let (mut leitura, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        cli.unidade.as_deref(),
        sessao_encerrada,
        || ler_com_controle(None),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                Some(ler_com_controle(Some(&controle)))
            }
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    leitura.requisicoes = relogin_cli::somar(leitura.requisicoes, nota.as_ref());
    if cli.json {
        let mut valor = serde_json::json!({
            "numero": leitura.numero, "id_documento": leitura.id_documento,
            "processo": {"nup": leitura.processo_nup, "id": leitura.id_procedimento},
            "visao": "A", "total": leitura.lista.total_declarado,
            "comentarios": leitura.lista.itens, "lista_completa": leitura.lista_completa,
            "origem": "web", "requisicoes": leitura.requisicoes,
        });
        if let Some(faixa) = leitura.faixa_observada {
            valor["faixa_observada"] = serde_json::json!({
                "inicio": faixa.inicio,
                "fim": faixa.fim,
            });
        }
        if let Some(pagina) = leitura.pagina_atual {
            valor["pagina"] = serde_json::json!(pagina);
        }
        relogin_cli::anotar(&mut valor, nota.as_ref());
        crate::indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        relogin_cli::avisar(cli.json, nota.as_ref());
        crate::indice_local::avisar_no_texto(&indice);
        println!(
            "{} comentários do documento {}",
            leitura.lista.total_declarado, leitura.numero
        );
        for item in &leitura.lista.itens {
            println!(
                "{} | {} | {} | {} | {}",
                item.id, item.data_hora, item.unidade, item.usuario, item.texto
            );
        }
    }
    Ok(())
}

pub(crate) mod comentar;

#[cfg(test)]
mod acervo;
