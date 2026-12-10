//! Leitura da oferta e da tela de pontos de controle registrada na UFRJ.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::{EnderecoRecusado, conferir_endereco_relativo};
use crate::arvore_processo::{
    ErroBarraDoProcesso, conferir_link_dos_pontos, link_dos_pontos_de_controle,
};
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::legenda::{Legenda, ler_legenda};
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use iesei::pontos_de_controle::{Observacao as PontosDeControle, Ponto, Registro};
use serde_json::json;

pub(crate) mod alterar;

const ACAO: AcaoDoSei = AcaoDoSei::AndamentoSituacaoGerenciar;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum Erro {
    Abertura(#[from] ErroProcessoObter),
    Barra(#[from] ErroBarraDoProcesso),
    Endereco(#[from] EnderecoRecusado),
    Transporte(#[from] FalhaTransporte),
    SessaoEncerrada(#[source] crate::erro_publico::SessaoEncerrada),
    PontosDeControleNaoOferecidos,
    LinkDePontosDeControleAmbiguo,
    ContextoDoLinkDePontosDeControleInvalido,
    RedirecionamentoNaoComprovado,
    TelaDePontosDeControleInvalida,
    IdentidadeDoProcessoDivergente,
    SelecaoDePontoDeControleInvalida,
    HistoricoDePontosDeControleInvalido,
}

impl From<FalhaDaTela> for Erro {
    fn from(falha: FalhaDaTela) -> Self {
        match falha {
            FalhaDaTela::Transporte(erro) => Self::Transporte(erro),
            FalhaDaTela::Redirecionada => Self::RedirecionamentoNaoComprovado,
            FalhaDaTela::SessaoEncerrada(erro) => Self::SessaoEncerrada(erro),
        }
    }
}

fn texto(tag: Elemento<'_>) -> String {
    tag.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn unico<'a>(mut tags: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let tag = tags.next()?;
    tags.next().is_none().then_some(tag)
}

fn ler_opcoes(select: Elemento<'_>) -> Result<(Option<String>, Vec<Ponto>), Erro> {
    let invalido = || Erro::SelecaoDePontoDeControleInvalida;
    if select.nome() != "select"
        || select.atributo("name") != Some("selSituacao")
        || select.presente("multiple")
        || select.presente("disabled")
    {
        return Err(invalido());
    }
    let mut opcoes = Vec::<Ponto>::new();
    let mut sem_ponto = false;
    let mut selecionado = None;
    for opcao in select.elementos("option") {
        let id = opcao.atributo("value").ok_or_else(invalido)?;
        let rotulo = texto(opcao);
        if opcao.presente("disabled") {
            return Err(invalido());
        }
        if id == "null" && !sem_ponto && rotulo.is_empty() {
            sem_ponto = true;
        } else if !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && !rotulo.is_empty()
            && !opcoes.iter().any(|ponto| ponto.id == id)
        {
            opcoes.push(Ponto {
                id: id.into(),
                rotulo,
            });
        } else {
            return Err(invalido());
        }
        if opcao.presente("selected") && selecionado.replace(id).is_some() {
            return Err(invalido());
        }
    }
    let selecionado = selecionado.ok_or_else(invalido)?;
    if !sem_ponto || opcoes.is_empty() {
        return Err(invalido());
    }
    Ok((
        (selecionado != "null").then(|| selecionado.to_owned()),
        opcoes,
    ))
}

fn ler_historico(tabela: Elemento<'_>) -> Result<Vec<Registro>, Erro> {
    let invalido = || Erro::HistoricoDePontosDeControleInvalido;
    const TITULO: &str = "Histórico de Pontos de Controle";
    if tabela.nome() != "table" || tabela.atributo("summary") != Some(TITULO) {
        return Err(invalido());
    }
    let legenda = texto(unico(tabela.elementos("caption")).ok_or_else(invalido)?);
    let Legenda { total, faixa: None } = ler_legenda(&legenda).map_err(|_| invalido())? else {
        return Err(invalido());
    };
    if legenda.split_once('(').map(|(titulo, _)| titulo.trim()) != Some(TITULO) {
        return Err(invalido());
    }
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().ok_or_else(invalido)?;
    if !cabecalho
        .filhos()
        .map(texto)
        .eq(["Data/Hora", "Usuário", "Ponto de Controle"])
    {
        return Err(invalido());
    }
    let historico: Vec<Registro> = linhas
        .map(|linha| {
            let campos = linha
                .filhos()
                .filter(|item| item.nome() == "td")
                .map(texto)
                .collect::<Vec<_>>();
            let [data_hora, usuario, ponto_de_controle] =
                <[String; 3]>::try_from(campos).map_err(|_| invalido())?;
            if data_hora.is_empty() || usuario.is_empty() || ponto_de_controle.is_empty() {
                return Err(invalido());
            }
            Ok(Registro {
                data_hora,
                usuario,
                ponto_de_controle,
            })
        })
        .collect::<Result<_, Erro>>()?;
    if historico.len() != total {
        return Err(invalido());
    }
    Ok(historico)
}

fn ler_tela(
    html: &HtmlServido,
    instalacao: &Instalacao,
    id: &str,
    link: &str,
) -> Result<PontosDeControle, Erro> {
    let dom = arvore(html);
    let invalida = || Erro::TelaDePontosDeControleInvalida;
    let titulo = unico(dom.com_id("divInfraBarraLocalizacao")).ok_or_else(invalida)?;
    let form = unico(dom.com_id("frmGerenciarSituacao")).ok_or_else(invalida)?;
    if texto(titulo) != "Gerenciar Ponto de Controle"
        || form.nome() != "form"
        || form.atributo("method") != Some("post")
    {
        return Err(invalida());
    }
    let action = form.atributo("action").ok_or_else(invalida)?;
    conferir_endereco_relativo(instalacao, action, ACAO, id)?;
    let consulta = action
        .split_once('?')
        .and_then(|(_, c)| ConsultaDoControlador::ler(c).ok())
        .ok_or_else(invalida)?;
    let consulta_oferta = link
        .split_once('?')
        .and_then(|(_, c)| ConsultaDoControlador::ler(c).ok())
        .ok_or_else(invalida)?;
    if !consulta.sem_chaves_repetidas()
        || consulta.acao_de_origem() != Ok(ACAO.como_na_url())
        || consulta.unico("arvore") != Ok("1")
    {
        return Err(invalida());
    }
    for chave in ["infra_sistema", "infra_unidade_atual"] {
        let valor = consulta_oferta.unico(chave).map_err(|_| invalida())?;
        if valor.is_empty()
            || !valor.bytes().all(|b| b.is_ascii_digit())
            || consulta.unico(chave) != Ok(valor)
        {
            return Err(invalida());
        }
    }
    let identidade = unico(
        form.descendentes()
            .filter(|e| e.atributo("name") == Some("hdnIdProtocolo")),
    )
    .ok_or(Erro::IdentidadeDoProcessoDivergente)?;
    if identidade.nome() != "input"
        || identidade.atributo("type") != Some("hidden")
        || identidade.atributo("value") != Some(id)
    {
        return Err(Erro::IdentidadeDoProcessoDivergente);
    }
    let select = unico(form.com_id("selSituacao")).ok_or_else(invalida)?;
    let (ponto_atual, opcoes) = ler_opcoes(select)?;
    let tabelas = dom.com_id("tblHistorico").collect::<Vec<_>>();
    let historico = match tabelas.as_slice() {
        [] => None,
        [tabela] => Some(ler_historico(*tabela)?),
        _ => return Err(Erro::HistoricoDePontosDeControleInvalido),
    };
    Ok(PontosDeControle {
        ponto_atual,
        opcoes,
        historico,
    })
}

struct Consulta {
    id: String,
    unidade: Option<String>,
    pontos: PontosDeControle,
    tela: TelaDoGerenciador,
}

struct TelaDoGerenciador {
    url: String,
    html: HtmlServido,
    mime: String,
}

fn consultar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
) -> Result<Consulta, Erro> {
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let cookie = sessao.cookie.valor()?;
    let geracao = crate::sessao_login::geracao_da_sessao(cookie);
    let unidade_id = unidade_dos_links(sessao.url_do_controle).ok();
    let escopo = unidade_id.as_deref().map(|unidade| ChaveDoLink {
        geracao_sessao: &geracao,
        unidade,
        acao: ACAO,
        alvo: "",
    });
    let sistema = id_decimal(sessao.url_do_controle, "infra_sistema").ok();
    let sigla = unidade.and_then(|pedida| {
        indice
            .unidade_observada(&instalacao, &geracao)
            .filter(|observada| observada == pedida)
    });
    if (unidade.is_none() || sigla.is_some())
        && let Some(sistema) = sistema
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
            .filter(|_| id_decimal(link.url(), "infra_sistema") == Ok(sistema))
            .and_then(|href| conferir_link_dos_pontos(&instalacao, href, &id).ok());
        if let Some(url) = conferido {
            let resposta = rede.get(&url, cookie)?;
            match decodificar_tela_get(&instalacao, &url, resposta) {
                Ok((html, mime)) => {
                    if let Ok(pontos) = ler_tela(&html, &instalacao, &id, &url) {
                        return Ok(Consulta {
                            id,
                            unidade: sigla,
                            pontos,
                            tela: TelaDoGerenciador { url, html, mime },
                        });
                    }
                }
                Err(FalhaTransporte::Status(recusa))
                    if matches!(recusa.status, 302 | 404 | 410) => {}
                Err(erro) => return Err(erro.into()),
            }
        }
        indice.esquecer_link_lido(&instalacao, chave, link.url());
    }
    let (aberto, acoes) = abrir_para_escrever(
        sessao,
        &leitura(numero, unidade, unidade.is_some()),
        indice,
        rede,
    )?;
    let id = aberto.arvore.processo.id;
    let link = link_dos_pontos_de_controle(&instalacao, acoes.html_da_arvore.as_str(), &id)?;
    let (html, mime) = obter_tela(rede, &acoes.cookie, &link)?;
    let pontos = ler_tela(&html, &instalacao, &id, &link)?;
    if let Some(escopo) = escopo {
        crate::processo_obter::consulta_parcial::guardar_oferta_do_gerenciador(
            &instalacao,
            indice,
            acoes.html_da_arvore.as_str(),
            ChaveDoLink {
                acao: AcaoDoSei::AcessoExternoGerenciar,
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
            &link,
        );
    }
    Ok(Consulta {
        id,
        unidade: aberto.unidade,
        pontos,
        tela: TelaDoGerenciador {
            url: link,
            html,
            mime,
        },
    })
}

pub(crate) fn tentar_ler(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::PontosDeControle { numero }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let Consulta {
                id,
                unidade,
                pontos,
                ..
            } = consultar(sessao, numero, cli.unidade.as_deref(), indice, &mut rede)?;
            if cli.json {
                let opcoes: Vec<_> = pontos
                    .opcoes
                    .iter()
                    .map(|p| json!({"id": p.id, "rotulo": p.rotulo}))
                    .collect();
                let historico = pontos.historico.as_ref().map(|linhas| {
                    linhas.iter().map(|r| json!({
                        "data_hora": r.data_hora, "usuario": r.usuario, "ponto_de_controle": r.ponto_de_controle,
                    })).collect::<Vec<_>>()
                });
                let mut saida = json!({
                    "nup": numero.as_str(), "id_procedimento": id, "unidade": unidade,
                    "ponto_atual": pontos.ponto_atual, "opcoes": opcoes, "historico": historico,
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut saida, indice);
                println!("{saida}");
            } else {
                let atual = pontos
                    .opcoes
                    .iter()
                    .find(|p| Some(p.id.as_str()) == pontos.ponto_atual.as_deref());
                println!(
                    "Ponto de controle do processo {}\n{}",
                    numero.as_str(),
                    atual.map_or("Sem ponto de controle", |p| &p.rotulo)
                );
                for ponto in &pontos.opcoes {
                    println!("{} | {}", ponto.id, ponto.rotulo);
                }
                if let Some(historico) = pontos.historico {
                    println!("Histórico de pontos de controle");
                    for registro in historico {
                        println!(
                            "{} | {} | {}",
                            registro.data_hora, registro.usuario, registro.ponto_de_controle
                        );
                    }
                }
            }
            Ok(())
        },
    ))
}

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod consulta_tests;
