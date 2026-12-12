use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{id_decimal as id_da_url, menciona_acao};
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso, abrir_documento_na_arvore,
};
use crate::tela_html::{Documento as Dom, Elemento, HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::CookieLido;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;

mod cancelamento;
pub(crate) use cancelamento::tentar_cancelar;

pub(crate) mod liberacao;
mod liberacao_oferta;

const ACAO: AcaoDoSei = AcaoDoSei::AssinaturaExternaGerenciar;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Liberacao {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    usuario: String,
    unidade: String,
    liberacao: String,
    validade: String,
    visualizacao: String,
    utilizacao: String,
    cancelamento: String,
}

fn conferir_url(
    instalacao: &Instalacao,
    url: &str,
    identidade: (&str, &str),
) -> anyhow::Result<String> {
    let (documento, processo) = identidade;
    conferir_endereco_relativo_por(instalacao, url, ACAO, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        url,
        ACAO,
        "id_documento",
        documento,
    )?)
}

pub(crate) fn link(
    instalacao: &Instalacao,
    html: &str,
    identidade: (&str, &str),
) -> anyhow::Result<String> {
    let barra = barra_do_no(html, identidade.0)?.context("BarraDoDocumentoAusente")?;
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = links.next().context("AssinaturasExternasNaoOferecidas")?;
    ensure!(links.next().is_none(), "LinkDeAssinaturasExternasAmbiguo");
    conferir_url(instalacao, href, identidade)
}

struct LinhasPublicadas<'a> {
    linhas: Vec<Elemento<'a>>,
    unidade: Option<String>,
    sistema: Option<String>,
}

fn linhas_publicadas<'d>(
    instalacao: &Instalacao,
    dom: &'d Dom,
    identidade: (&str, &str),
) -> anyhow::Result<LinhasPublicadas<'d>> {
    let mut forms = dom.com_id("frmGerenciarAssinaturaExterna");
    let form = forms
        .next()
        .context("FormularioDeAssinaturasExternasAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDeAssinaturasExternasInvalido"
    );
    let acao = conferir_url(
        instalacao,
        form.atributo("action")
            .context("AcaoDeAssinaturasExternasAusente")?,
        identidade,
    )?;
    let unidade = unidade_dos_links(&acao).ok();
    let sistema = id_da_url(&acao, "infra_sistema").ok().map(str::to_owned);
    let mut areas = form.com_id("divInfraAreaTabela");
    let area = areas.next().context("AreaDeAssinaturasExternasAusente")?;
    ensure!(areas.next().is_none(), "AreaDeAssinaturasExternasAmbigua");
    let mut totais = form.com_id("hdnInfraNroItens");
    let mut tabelas = area.elementos("table");
    let Some(tabela) = tabelas.next() else {
        let sem_total = totais
            .next()
            .is_none_or(|no| no.atributo("value") == Some("0") && totais.next().is_none());
        ensure!(
            sem_total && area.texto().trim().is_empty(),
            "TabelaDeAssinaturasExternasAusenteOuParcial"
        );
        return Ok(LinhasPublicadas {
            linhas: Vec::new(),
            unidade,
            sistema,
        });
    };
    ensure!(
        tabelas.next().is_none(),
        "TabelaDeAssinaturasExternasAmbigua"
    );
    let total: usize = totais
        .next()
        .and_then(|no| no.atributo("value"))
        .context("TotalDeAssinaturasExternasNaoPublicado")?
        .parse()?;
    ensure!(totais.next().is_none(), "TotalDeAssinaturasExternasAmbiguo");
    let palavra = if total == 1 { "registro" } else { "registros" };
    let legenda = format!("Lista de Liberações de Assinatura Externa ({total} {palavra}):");
    ensure!(
        tabela
            .elementos("caption")
            .any(|no| no.texto().trim() == legenda),
        "TabelaDeAssinaturasExternasAusenteOuParcial"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas
        .next()
        .context("CabecalhoDeAssinaturasExternasAusente")?;
    let colunas: Vec<_> = cabecalho
        .elementos("th")
        .map(|no| no.texto().trim().to_owned())
        .collect();
    ensure!(
        colunas
            == [
                "",
                "Usuário",
                "Unidade",
                "Liberação",
                "Validade",
                "Visualização",
                "Utilização",
                "Cancelamento",
                "Ações"
            ],
        "ColunasDeAssinaturasExternasInvalidas"
    );
    let linhas: Vec<_> = linhas.collect();
    ensure!(
        linhas.len() == total,
        "TotalDeAssinaturasExternasDivergente"
    );
    Ok(LinhasPublicadas {
        linhas,
        unidade,
        sistema,
    })
}

fn id_da_linha(celula: Elemento<'_>) -> anyhow::Result<Option<&str>> {
    let mut ancoras = celula.elementos("a").filter_map(|no| {
        let id = no.atributo("name")?.strip_prefix("ID-")?;
        (no.atributo("id")?.strip_prefix("lnkInfraID-")? == id).then_some(id)
    });
    let id = ancoras.next();
    ensure!(
        ancoras.next().is_none(),
        "AncorasDeAssinaturaExternaAmbiguas"
    );
    if let Some(id) = id {
        ensure!(id_decimal(id), "IdDeAssinaturaExternaInvalido");
    }
    Ok(id)
}

fn id_decimal(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
) -> anyhow::Result<Vec<Liberacao>> {
    Ok(ler_lista(instalacao, html, identidade)?.itens)
}

struct Lista<T = Vec<Liberacao>> {
    itens: T,
    unidade: Option<String>,
    sistema: Option<String>,
}

fn ler_lista(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
) -> anyhow::Result<Lista> {
    let dom = arvore(html);
    let LinhasPublicadas {
        linhas,
        unidade,
        sistema,
    } = linhas_publicadas(instalacao, &dom, identidade)?;
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in linhas {
        let celulas: Vec<_> = linha.elementos("td").collect();
        let textos: Vec<_> = celulas
            .iter()
            .map(|no| no.texto().trim().to_owned())
            .collect();
        let [
            _,
            usuario,
            unidade,
            liberacao,
            validade,
            visualizacao,
            utilizacao,
            cancelamento,
            _,
        ] = textos.as_slice()
        else {
            anyhow::bail!("LinhaDeAssinaturaExternaInvalida");
        };
        let id = id_da_linha(celulas[0])?;
        ensure!(
            id.is_none_or(|id| ids.insert(id)),
            "IdDeAssinaturaExternaRepetido"
        );
        itens.push(Liberacao {
            id: id.map(str::to_owned),
            usuario: usuario.clone(),
            unidade: unidade.clone(),
            liberacao: liberacao.clone(),
            validade: validade.clone(),
            visualizacao: visualizacao.clone(),
            utilizacao: utilizacao.clone(),
            cancelamento: cancelamento.clone(),
        });
    }
    Ok(Lista {
        itens,
        unidade,
        sistema,
    })
}

struct Consulta<T = Vec<Liberacao>> {
    nup: String,
    id_documento: String,
    id_processo: String,
    url: String,
    html: HtmlServido,
    mime: String,
    sigla: Option<String>,
    itens: T,
    cookie: CookieLido,
    oferta_guardada: bool,
}

fn consultar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    exigir_sigla_no_reuso: bool,
) -> anyhow::Result<Consulta> {
    consultar_com(
        sessao,
        pedido,
        indice,
        rede,
        exigir_sigla_no_reuso,
        |instalacao, html, identidade, _| ler_lista(instalacao, html, identidade),
    )
}

fn consultar_com<V: EnvioDoProcesso, T>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    exigir_sigla_no_reuso: bool,
    ler: impl Fn(&Instalacao, &HtmlServido, (&str, &str), Option<&str>) -> anyhow::Result<Lista<T>>,
) -> anyhow::Result<Consulta<T>> {
    let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
    let cookie = sessao.cookie.lido()?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let unidade_id = unidade_dos_links(sessao.url_do_controle).ok();
    let escopo = unidade_id.as_deref().map(|unidade| ChaveDoLink {
        geracao_sessao: &geracao,
        unidade,
        acao: ACAO,
        alvo: "",
    });
    let sistema = id_da_url(sessao.url_do_controle, "infra_sistema").ok();
    let conferir_escopo = exigir_sigla_no_reuso || pedido.unidade.is_some();
    let sigla = conferir_escopo
        .then(|| indice.unidade_observada(&instalacao, &geracao))
        .flatten();
    let unidade_confirmada = !conferir_escopo
        || sistema.is_some()
            && sigla
                .as_deref()
                .is_some_and(|observada| pedido.unidade.is_none_or(|pedida| pedida == observada));
    if unidade_confirmada
        && let Some(doc) = indice.documento_por_numero(&instalacao, pedido.numero.as_str())
        && let Some(nup) = indice.nup_por_id(&instalacao, &doc.id_procedimento)
        && pedido
            .processo
            .is_none_or(|processo| processo.as_str() == nup)
        && let Some((chave, link)) = escopo.and_then(|escopo| {
            let chave = ChaveDoLink {
                alvo: &doc.id_documento,
                ..escopo
            };
            indice.link(&instalacao, chave).map(|link| (chave, link))
        })
    {
        let identidade = (doc.id_documento.as_str(), doc.id_procedimento.as_str());
        let prefixo = format!("{}/", instalacao.url_base());
        let conferido = link
            .url()
            .strip_prefix(&prefixo)
            .filter(|_| unidade_dos_links(link.url()).is_ok_and(|id| id == chave.unidade))
            .filter(|href| !conferir_escopo || id_da_url(href, "infra_sistema").ok() == sistema)
            .and_then(|href| conferir_url(&instalacao, href, identidade).ok());
        if let Some(url) = conferido {
            let resposta = rede.get(&url, &cookie)?;
            match decodificar_tela_get(&instalacao, &url, resposta) {
                Ok((html, mime)) => {
                    if let Ok(lista) = ler(&instalacao, &html, identidade, Some(&url))
                        && lista.unidade.as_deref() == Some(chave.unidade)
                        && (!conferir_escopo || lista.sistema.as_deref() == sistema)
                    {
                        return Ok(Consulta {
                            nup,
                            id_documento: doc.id_documento,
                            id_processo: doc.id_procedimento,
                            url,
                            html,
                            mime,
                            sigla,
                            itens: lista.itens,
                            cookie,
                            oferta_guardada: true,
                        });
                    }
                }
                Err(FalhaTransporte::Status(recusa)) if matches!(recusa.status, 302 | 404) => {}
                Err(erro) => return Err(erro.into()),
            }
        }
        indice.esquecer_link_lido(&instalacao, chave, link.url());
    }
    let aberto = abrir_documento_na_arvore(sessao, pedido, indice, rede)?;
    let identidade = (aberto.id_documento.as_str(), aberto.processo.id.as_str());
    let url = link(&instalacao, &aberto.html, identidade)?;
    let (html, mime) = obter_tela(rede, &aberto.cookie, &url).map_err(|falha| match falha {
        FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
        FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
        FalhaDaTela::Redirecionada => anyhow::anyhow!("ListaDeAssinaturasExternasRedirecionada"),
    })?;
    let lista = ler(&instalacao, &html, identidade, None)?;
    if let Some(escopo) = escopo
        && lista.unidade.as_deref() == Some(escopo.unidade)
        && unidade_dos_links(&url).is_ok_and(|id| id == escopo.unidade)
    {
        indice.guardar_link(
            &instalacao,
            ChaveDoLink {
                alvo: &aberto.id_documento,
                ..escopo
            },
            &url,
        );
    }
    Ok(Consulta {
        nup: aberto.processo.nup,
        id_documento: aberto.id_documento,
        id_processo: aberto.processo.id,
        url,
        html,
        mime,
        sigla: aberto.unidade,
        itens: lista.itens,
        cookie: aberto.cookie,
        oferta_guardada: false,
    })
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::AssinaturasExternas { numero }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let Consulta { nup, itens, .. } = consultar(sessao, &pedido, indice, &mut rede, false)?;
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": numero.as_str(), "processo": nup, "liberacoes": itens,
                "total": itens.len(), "requisicoes": rede.feitas(), "origem": "web",
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{} liberações de assinatura externa do documento {}",
                itens.len(),
                numero.as_str()
            );
            for item in &itens {
                if let Some(id) = &item.id {
                    print!("{id} | ");
                }
                println!(
                    "{} | {} | {} | {} | {} | {} | {}",
                    item.usuario,
                    item.unidade,
                    item.liberacao,
                    item.validade,
                    item.visualizacao,
                    item.utilizacao,
                    item.cancelamento
                );
            }
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod replay_liberacao;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aceita_lista_vazia_sem_tabela_nem_hdn_infra_nro_itens() {
        let instalacao = Instalacao::interpretar("https://sei.exemplo.test/sei").unwrap();
        let hash = "a".repeat(64);
        let pagina = format!(
            r#"<form id="frmGerenciarAssinaturaExterna" action="controlador.php?acao=assinatura_externa_gerenciar&id_procedimento=10&id_documento=20&infra_sistema=100&infra_unidade_atual=1&infra_hash={hash}"><div id="divInfraAreaTabela" class="infraAreaTabela"></div></form>"#
        );
        let html = HtmlServido::de_teste(&pagina);
        let lista = ler_lista(&instalacao, &html, ("20", "10")).unwrap();
        assert!(lista.itens.is_empty());
        assert_eq!(lista.unidade.as_deref(), Some("1"));
    }
}
