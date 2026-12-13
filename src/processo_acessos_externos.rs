//! Consulta de disponibilizações de acesso externo, sem executar a ação de liberação.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{endereco::conferir_endereco_relativo, hrefs_da_barra};
use crate::consulta_do_controlador::{id_decimal, menciona_acao};
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso, abrir_para_escrever};
use crate::tela_html::{Elemento, HtmlServido, No, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::CookieLido;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context, ensure};
use serde::Serialize;

pub(crate) mod cancelamento;
pub(crate) mod cli;
pub(crate) use cli::LiberarAcessoExternoArgs;
pub(crate) mod liberacao;
mod liberacao_oferta;
#[cfg(test)]
mod liberar_acervo;
mod protocolos;

const ACAO: AcaoDoSei = AcaoDoSei::AcessoExternoGerenciar;
const TITULO: &str = "Lista de Disponibilizações de Acesso Externo";

#[derive(Debug, PartialEq, Eq, Serialize)]
struct AcessoExterno {
    id: String,
    destinatario: String,
    email: String,
    unidade: String,
    liberada_em: String,
    validade: String,
    visualizacao: String,
    cancelada_em: String,
    acoes: Vec<String>,
}

pub(crate) fn link_dos_acessos_externos(
    instalacao: &Instalacao,
    html: &str,
    processo: &str,
) -> anyhow::Result<String> {
    let hrefs = hrefs_da_barra(html)?;
    let mut links = hrefs.iter().filter(|href| menciona_acao(href, ACAO));
    let href = links.next().context("AcessoExternoNaoOferecido")?;
    ensure!(links.next().is_none(), "LinkDeAcessoExternoAmbiguo");
    Ok(conferir_endereco_relativo(
        instalacao, href, ACAO, processo,
    )?)
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn email_protegido(hexa: &str) -> Option<String> {
    let (pares, resto) = hexa.as_bytes().as_chunks::<2>();
    if !resto.is_empty() {
        return None;
    }
    let byte = |[a, b]: &[u8; 2]| {
        u8::try_from(char::from(*a).to_digit(16)? * 16 + char::from(*b).to_digit(16)?).ok()
    };
    let (chave, caracteres) = pares.split_first()?;
    let chave = byte(chave)?;
    let endereco = caracteres
        .iter()
        .map(|par| byte(par).map(|b| b ^ chave))
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(endereco).ok()
}

fn destinatario(celula: Elemento<'_>) -> (String, String) {
    let mut antes_br = Vec::new();
    let mut depois_br = Vec::new();
    let mut viu_br = false;
    for no in celula.nos() {
        match no {
            No::Elemento(elemento) if elemento.nome() == "br" => {
                if viu_br {
                    antes_br.append(&mut depois_br);
                }
                viu_br = true;
            }
            No::Texto(t) => {
                let s = t.trim();
                if !s.is_empty() {
                    if viu_br {
                        depois_br.push(s.to_owned());
                    } else {
                        antes_br.push(s.to_owned());
                    }
                }
            }
            No::Elemento(elemento) if !elemento.presente("data-cfemail") => {
                let s = texto(elemento);
                if !s.is_empty() {
                    if viu_br {
                        depois_br.push(s);
                    } else {
                        antes_br.push(s);
                    }
                }
            }
            _ => {}
        }
    }
    let partes = if viu_br && !depois_br.is_empty() {
        &depois_br
    } else {
        &antes_br
    };
    let conteudo_email = partes.join(" ");
    let conteudo = [antes_br.join(" "), depois_br.join(" ")]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let email = celula
        .descendentes()
        .filter_map(|no| no.atributo("data-cfemail"))
        .filter_map(email_protegido)
        .last()
        .or_else(|| {
            celula
                .elementos("a")
                .filter_map(|no| no.atributo("href"))
                .find_map(|href| href.strip_prefix("mailto:").map(str::to_owned))
        })
        .or_else(|| {
            conteudo_email
                .split_whitespace()
                .rfind(|parte| parte.contains('@'))
                .map(|parte| parte.trim_matches(['(', ')', '<', '>']).to_owned())
        })
        .unwrap_or_default();
    let nome = celula
        .elementos("a")
        .filter_map(|no| no.atributo("title"))
        .find(|titulo| !titulo.trim().is_empty())
        .map_or_else(
            || {
                if viu_br && !antes_br.is_empty() {
                    antes_br.join(" ")
                } else if !email.is_empty() && conteudo.ends_with(&email) {
                    conteudo[..conteudo.len() - email.len()]
                        .trim_matches(|c: char| c.is_whitespace() || ['(', ')', '-'].contains(&c))
                        .to_owned()
                } else {
                    conteudo
                        .replace(&email, "")
                        .trim_matches(|c: char| c.is_whitespace() || ['(', ')', '-'].contains(&c))
                        .to_owned()
                }
            },
            |titulo| titulo.trim().to_owned(),
        );
    (nome, email)
}

fn id_da_linha(selecao: Elemento<'_>) -> anyhow::Result<&str> {
    let mut ids = selecao
        .elementos("input")
        .filter(|no| no.atributo("type") == Some("checkbox"));
    let id = ids
        .next()
        .and_then(|no| no.atributo("value"))
        .context("AcessoExternoSemIdentidade")?;
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && ids.next().is_none(),
        "IdentidadeDeAcessoExternoInvalida"
    );
    Ok(id)
}

fn linha(linha: Elemento<'_>) -> anyhow::Result<AcessoExterno> {
    let celulas: Vec<_> = linha.elementos("td").collect();
    let [
        selecao,
        contato,
        unidade,
        inicio,
        validade,
        visualizacao,
        cancelamento,
        acoes,
    ] = celulas.as_slice()
    else {
        anyhow::bail!("LinhaDeAcessoExternoInvalida");
    };
    let id = id_da_linha(*selecao)?;
    let (destinatario, email) = destinatario(*contato);
    let acoes = acoes
        .elementos("img")
        .filter_map(|no| no.atributo("title"))
        .map(str::trim)
        .filter(|titulo| !titulo.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(AcessoExterno {
        id: id.to_owned(),
        destinatario,
        email,
        unidade: texto(*unidade),
        liberada_em: texto(*inicio),
        validade: texto(*validade),
        visualizacao: texto(*visualizacao),
        cancelada_em: texto(*cancelamento),
        acoes,
    })
}

#[cfg(test)]
fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
) -> anyhow::Result<Vec<AcessoExterno>> {
    Ok(ler_lista(instalacao, html, processo)?.itens)
}

struct Lista {
    itens: Vec<AcessoExterno>,
    unidade: Option<String>,
    sistema: Option<String>,
}

impl Lista {
    fn confere_escopo(&self, url: &str) -> bool {
        id_decimal(url, "infra_sistema")
            .is_ok_and(|sistema| self.sistema.as_deref() == Some(sistema))
            && id_decimal(url, "infra_unidade_atual")
                .is_ok_and(|unidade| self.unidade.as_deref() == Some(unidade))
    }
}

fn mesmo_escopo(lista: &str, destino: &str) -> bool {
    ["infra_sistema", "infra_unidade_atual"]
        .into_iter()
        .all(|campo| {
            id_decimal(lista, campo).is_ok_and(|valor| id_decimal(destino, campo) == Ok(valor))
        })
}

fn ler_lista(instalacao: &Instalacao, html: &HtmlServido, processo: &str) -> anyhow::Result<Lista> {
    ler_lista_com_acao(instalacao, html, processo, ACAO)
}

pub(super) fn conferir_tela_apos_liberacao(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
) -> anyhow::Result<()> {
    let _ = ler_lista_com_acao(instalacao, html, processo, liberacao_oferta::ACAO)?;
    Ok(())
}

fn ler_lista_com_acao(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    acao: AcaoDoSei,
) -> anyhow::Result<Lista> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmAcessoExternoGerenciar");
    let form = forms.next().context("FormularioDeAcessoExternoAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDeAcessoExternoInvalido"
    );
    let action = conferir_endereco_relativo(
        instalacao,
        form.atributo("action").context("AcaoDoFormularioAusente")?,
        acao,
        processo,
    )?;
    let unidade = unidade_dos_links(&action).ok();
    let sistema = id_decimal(&action, "infra_sistema").ok().map(str::to_owned);
    let mut areas = form.com_id("divInfraAreaTabela");
    let area = areas.next().context("AreaDeAcessoExternoAusente")?;
    ensure!(areas.next().is_none(), "AreaDeAcessoExternoAmbigua");
    let mut tabelas = area.elementos("table");
    let Some(tabela) = tabelas.next() else {
        ensure!(
            texto(area).is_empty(),
            "TabelaDeAcessoExternoAusenteOuParcial"
        );
        return Ok(Lista {
            itens: Vec::new(),
            unidade,
            sistema,
        });
    };
    ensure!(tabelas.next().is_none(), "TabelaDeAcessoExternoAmbigua");
    let mut legendas = tabela.elementos("caption");
    let legenda = texto(legendas.next().context("LegendaDeAcessoExternoAusente")?);
    ensure!(
        legenda.starts_with(&format!("{TITULO} (")) && legendas.next().is_none(),
        "LegendaDeAcessoExternoInvalida"
    );
    let total = crate::legenda::ler_legenda(&legenda)?.total;
    let mut totais = form.com_id("hdnInfraNroItens");
    let oculto = totais
        .next()
        .and_then(|no| no.atributo("value"))
        .context("TotalDeAcessosExternosAusente")?
        .parse::<usize>()?;
    ensure!(
        total == oculto && totais.next().is_none(),
        "TotalDeAcessosExternosDivergente"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("CabecalhoDeAcessoExternoAusente")?;
    let colunas: Vec<_> = cabecalho.elementos("th").map(texto).collect();
    ensure!(
        colunas
            == [
                "",
                "Destinatário",
                "Unidade",
                "Disponibilização",
                "Validade",
                "Visualização",
                "Cancelamento",
                "Ações"
            ],
        "ColunasDeAcessoExternoInvalidas"
    );
    let itens = linhas.map(linha).collect::<anyhow::Result<Vec<_>>>()?;
    let ids: std::collections::HashSet<_> = itens.iter().map(|item| &item.id).collect();
    ensure!(
        itens.len() == total && ids.len() == total,
        "ListaDeAcessoExternoIncompleta"
    );
    Ok(Lista {
        itens,
        unidade,
        sistema,
    })
}

enum UsoDaLista {
    Consulta,
    Revogacao,
    Liberacao,
}

struct ListaAberta {
    id_processo: String,
    url: String,
    html: HtmlServido,
    mime: String,
    sigla: Option<String>,
    itens: Vec<AcessoExterno>,
    cookie: CookieLido,
    de_oferta_guardada: bool,
}

fn abrir_lista<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    uso: UsoDaLista,
) -> anyhow::Result<ListaAberta> {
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
    let sistema = id_decimal(sessao.url_do_controle, "infra_sistema").ok();
    let conferir_escopo = !matches!(uso, UsoDaLista::Consulta) || unidade.is_some();
    let sigla = conferir_escopo
        .then(|| indice.unidade_observada(&instalacao, &geracao))
        .flatten();
    let unidade_confirmada = !conferir_escopo
        || sistema.is_some()
            && sigla
                .as_deref()
                .is_some_and(|observada| unidade.is_none_or(|pedida| pedida == observada));
    if unidade_confirmada
        && let Some(id) = indice.id_por_nup(&instalacao, numero.as_str())
        && let Some((chave, link)) = escopo.and_then(|escopo| {
            let chave = ChaveDoLink {
                alvo: &id,
                ..escopo
            };
            indice.link(&instalacao, chave).map(|link| (chave, link))
        })
    {
        let prefixo = format!("{}/", instalacao.url_base());
        let conferido = link
            .url()
            .strip_prefix(&prefixo)
            .filter(|_| unidade_dos_links(link.url()).is_ok_and(|id| id == chave.unidade))
            .filter(|href| !conferir_escopo || id_decimal(href, "infra_sistema").ok() == sistema)
            .and_then(|href| conferir_endereco_relativo(&instalacao, href, ACAO, &id).ok());
        if let Some(url) = conferido {
            let resposta = rede.get(&url, &cookie)?;
            match decodificar_tela_get(&instalacao, &url, resposta) {
                Ok((html, mime)) => {
                    if let Ok(lista) = ler_lista(&instalacao, &html, &id)
                        && lista.unidade.as_deref() == Some(chave.unidade)
                        && (!conferir_escopo || lista.sistema.as_deref() == sistema)
                    {
                        return Ok(ListaAberta {
                            id_processo: id,
                            url,
                            html,
                            mime,
                            sigla,
                            itens: lista.itens,
                            cookie,
                            de_oferta_guardada: true,
                        });
                    }
                }
                Err(FalhaTransporte::Status(recusa)) if matches!(recusa.status, 302 | 404) => {}
                Err(erro) => return Err(erro.into()),
            }
        }
        indice.esquecer_link_lido(&instalacao, chave, link.url());
    }
    let (aberto, acoes) = abrir_para_escrever(
        sessao,
        &leitura(numero, unidade, matches!(uso, UsoDaLista::Liberacao)),
        indice,
        rede,
    )?;
    let id = aberto.arvore.processo.id;
    let url = link_dos_acessos_externos(&instalacao, &acoes.html_da_arvore, &id)?;
    let (html, mime) = obter_tela(rede, &acoes.cookie, &url).map_err(|falha| match falha {
        FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
        FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
        FalhaDaTela::Redirecionada => anyhow::anyhow!("ListaDeAcessosExternosRedirecionada"),
    })?;
    let lista = ler_lista(&instalacao, &html, &id)?;
    if let Some(escopo) = escopo
        && lista.unidade.as_deref() == Some(escopo.unidade)
        && unidade_dos_links(&url).is_ok_and(|id| id == escopo.unidade)
    {
        crate::processo_obter::consulta_parcial::guardar_oferta_do_gerenciador(
            &instalacao,
            indice,
            acoes.html_da_arvore.as_str(),
            ChaveDoLink {
                acao: AcaoDoSei::AndamentoSituacaoGerenciar,
                alvo: &id,
                ..escopo
            },
        );
        indice.guardar_link(
            &instalacao,
            ChaveDoLink {
                alvo: &id,
                ..escopo
            },
            &url,
        );
    }
    Ok(ListaAberta {
        id_processo: id,
        url,
        html,
        mime,
        sigla: aberto.unidade,
        itens: lista.itens,
        cookie: acoes.cookie,
        de_oferta_guardada: false,
    })
}

pub(crate) fn tentar_ler(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::AcessosExternos { numero }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let itens = abrir_lista(
            sessao,
            numero,
            cli.unidade.as_deref(),
            indice,
            &mut rede,
            UsoDaLista::Consulta,
        )?
        .itens;
        if cli.json {
            let mut valor = serde_json::json!({
                "processo": numero.as_str(), "itens": itens, "total": itens.len(),
                "requisicoes": rede.feitas(), "origem": "web",
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{} acessos externos do processo {}",
                itens.len(),
                numero.as_str()
            );
            for item in &itens {
                println!(
                    "{} | {} | {} | {} | {} | {} | {}",
                    item.id,
                    item.destinatario,
                    item.email,
                    item.unidade,
                    item.liberada_em,
                    item.validade,
                    item.cancelada_em
                );
            }
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confere_tela_200_apos_disponibilizacao() {
        let instalacao = Instalacao::interpretar("https://sei.exemplo.test/sei").unwrap();
        let hash = "a".repeat(64);
        let pagina = format!(
            r#"<form id="frmAcessoExternoGerenciar" action="controlador.php?acao=acesso_externo_disponibilizar&id_procedimento=10&infra_sistema=100&infra_unidade_atual=1&infra_hash={hash}"><div id="divInfraAreaTabela"><input type="hidden" id="hdnInfraNroItens" value="1"><table><caption>Lista de Disponibilizações de Acesso Externo (1 registro):</caption><tr><th></th><th>Destinatário</th><th>Unidade</th><th>Disponibilização</th><th>Validade</th><th>Visualização</th><th>Cancelamento</th><th>Ações</th></tr><tr><td><input type="checkbox" value="9"></td><td>ABACATI</td><td>TESTE</td><td>12/12/2026 10:39</td><td>13/12/2026</td><td></td><td></td><td></td></tr></table></div></form>"#,
        );
        let html = HtmlServido::de_teste(&pagina);
        conferir_tela_apos_liberacao(&instalacao, &html, "10").unwrap();
        let outro =
            HtmlServido::de_teste(&pagina.replace("id_procedimento=10", "id_procedimento=99"));
        assert!(conferir_tela_apos_liberacao(&instalacao, &outro, "10").is_err());
    }
}
