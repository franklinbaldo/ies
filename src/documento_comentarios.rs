use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::instalacao::Instalacao;
use crate::processo_comentarios::{
    ComentariosLidos, TelaDosComentarios, VisaoDosComentarios, ler_tela,
};
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore,
};
use crate::tela_html::{HtmlServido, arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};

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

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    relacao: &str,
) -> anyhow::Result<ComentariosLidos> {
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
    let TelaDosComentarios::Lista(lista) = ler_tela(html)? else {
        anyhow::bail!("ListaDeComentariosDoDocumentoNaoPublicada");
    };
    ensure!(
        lista.visao == VisaoDosComentarios::Protocolo,
        "VisaoDosComentariosNaoDocumental"
    );
    Ok(lista)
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
) -> anyhow::Result<ComentariosLidos> {
    let resposta = rede.get_sem_seguir(url, cookie)?;
    if resposta.resposta.status_code == 302 {
        let cadastro = url_do_cadastro(
            instalacao,
            resposta.localizacao.as_deref(),
            url,
            processo,
            relacao,
        )?;
        let (html, _) = obter_tela(rede, cookie, &cadastro).map_err(|falha| match falha {
            FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
            FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
            FalhaDaTela::Redirecionada => {
                anyhow::anyhow!("RedirecionamentoDeComentariosNaoComprovado")
            }
        })?;
        return ler_cadastro_vazio(instalacao, &html, processo, relacao);
    }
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
    ler(instalacao, &html, processo, relacao)
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::Comentarios { numero }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        let (url, relacao) = link(
            &instalacao,
            &aberto.html,
            &aberto.id_documento,
            &aberto.processo.id,
        )?;
        let lista = consultar(
            &mut rede,
            &instalacao,
            (&aberto.processo.id, &relacao),
            &url,
            &aberto.cookie,
        )?;
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": aberto.numero, "id_documento": aberto.id_documento,
                "processo": {"nup": aberto.processo.nup, "id": aberto.processo.id},
                "visao": "A", "total": lista.total_declarado, "comentarios": lista.itens,
                "lista_completa": true, "origem": "web", "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{} comentários do documento {}",
                lista.total_declarado, aberto.numero
            );
            for item in &lista.itens {
                println!(
                    "{} | {} | {} | {} | {}",
                    item.id, item.data_hora, item.unidade, item.usuario, item.texto
                );
            }
        }
        Ok(())
    }))
}

pub(crate) mod comentar;

#[cfg(test)]
mod acervo;
