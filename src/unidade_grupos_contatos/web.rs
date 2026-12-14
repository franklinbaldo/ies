//! Seleção da rota de leitura e apresentação do resultado pela CLI.
use super::{ACAO, ErroLista, FORM, Lista, ler_pagina_com_legenda};
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::paginacao_infra_lista::{PedidoPaginacao, ler_alcance};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
#[cfg(test)]
use crate::transporte::RespostaWeb;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::url_observada::UrlHttps;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps, TelaAtual};
use crate::{configuracao, controle_reconhecido, relogin_cli};
use serde_json::{json, to_value};
#[cfg(test)]
use std::cell::Cell;
#[cfg(test)]
use std::io::Read;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroLeitura {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] crate::erro_web::ErroCaixa),
    Lista(#[from] ErroLista),
    Paginacao(anyhow::Error),
    UnidadeDiferenteDaSolicitada,
    ContextoDoControleNaoReconhecido,
    MenuNaoOferecido,
    MenuAmbiguo,
    MenuNaoReconhecido,
}

impl ErroLeitura {
    fn sessao_encerrada(&self) -> bool {
        matches!(self, Self::Transporte(erro) if erro.sessao_encerrada())
            || matches!(self, Self::Paginacao(erro) if erro.chain().any(|causa| {
                causa
                    .downcast_ref::<FalhaTransporte>()
                    .is_some_and(FalhaTransporte::sessao_encerrada)
            }))
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Contexto<'a> {
    sistema: &'a str,
    unidade: &'a str,
}

impl<'a> Contexto<'a> {
    pub(super) fn do_controle(instalacao: &Instalacao, url: &'a str) -> Option<Self> {
        let url = UrlHttps::interpretar(url)?;
        if !instalacao.autoriza_controlador(url.host, url.caminho) {
            return None;
        }
        let consulta = ConsultaDoControlador::da_url(url.consulta).ok()?;
        let decimal = |chave| {
            consulta
                .unico(chave)
                .ok()
                .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        };
        Some(Self {
            sistema: decimal("infra_sistema")?,
            unidade: decimal("infra_unidade_atual")?,
        })
    }

    pub(super) fn conferir_link(&self, instalacao: &Instalacao, href: &str) -> Option<String> {
        self.conferir_acao(instalacao, href, ACAO)
    }

    pub(super) fn conferir_acao(
        &self,
        instalacao: &Instalacao,
        href: &str,
        acao: crate::acao_do_sei::AcaoDoSei,
    ) -> Option<String> {
        let consulta = ConsultaDoControlador::ler(href.strip_prefix("controlador.php?")?).ok()?;
        if !self.confere_parametros(&consulta) {
            return None;
        }
        conferir_endereco_relativo_por(instalacao, href, acao, "infra_unidade_atual", self.unidade)
            .ok()
    }

    pub(super) fn confere_parametros(&self, consulta: &ConsultaDoControlador<'_>) -> bool {
        consulta.sem_chaves_repetidas()
            && consulta.unico("infra_sistema") == Ok(self.sistema)
            && consulta.unico("infra_unidade_atual") == Ok(self.unidade)
    }
}

#[cfg(test)]
pub(super) fn ler_com(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    esperada: Option<&str>,
    consultar: impl FnOnce(&str) -> Result<HtmlServido, FalhaTransporte>,
) -> Result<(String, Lista), ErroLeitura> {
    let (unidade, contexto, url) = menu(instalacao, url_controle, controle, esperada)?;
    let html = consultar(&url)?;
    let resultado = super::ler(instalacao, &html, &unidade, &contexto)?;
    Ok((unidade, resultado))
}

pub(super) fn menu<'a>(
    instalacao: &Instalacao,
    url_controle: &'a str,
    controle: &HtmlServido,
    esperada: Option<&str>,
) -> Result<(String, Contexto<'a>, String), ErroLeitura> {
    let unidade = controle_reconhecido::unidade_do_controle(controle)?;
    if esperada.is_some_and(|esperada| esperada != unidade) {
        return Err(ErroLeitura::UnidadeDiferenteDaSolicitada);
    }
    let dom = arvore(controle);
    let mut opcoes = dom
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = opcoes.next().ok_or(ErroLeitura::MenuNaoOferecido)?;
    if opcoes.next().is_some() {
        return Err(ErroLeitura::MenuAmbiguo);
    }
    let contexto = Contexto::do_controle(instalacao, url_controle)
        .ok_or(ErroLeitura::ContextoDoControleNaoReconhecido)?;
    let url = contexto
        .conferir_link(instalacao, href)
        .ok_or(ErroLeitura::MenuNaoReconhecido)?;
    Ok((unidade, contexto, url))
}

pub(crate) fn link_para_indice(
    instalacao: &Instalacao,
    url_controle: &str,
    html: &HtmlServido,
) -> Option<String> {
    menu(instalacao, url_controle, html, None)
        .ok()
        .map(|(_, _, url)| url)
}

#[cfg(test)]
pub(super) fn ler_listagem_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<(String, Lista, u8), ErroLeitura> {
    ler_listagem_via_controle(url_controle, origem, cookie, unidade, colheita, None, get)
}

#[cfg(test)]
fn ler_listagem_via_controle<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    controle_login: Option<crate::transporte::envio_post::TelaDoControle>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<(String, Lista, u8), ErroLeitura> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let tentou_oferta = Cell::new(false);
    let mut requisitar = |url: &str, cookie: &str| {
        tentou_oferta.set(true);
        requisicoes.registrar();
        get(url, cookie)
    };
    if let Some(contexto) = Contexto::do_controle(&instalacao, url_controle)
        && let Some((unidade, lista)) = colheita.tentar_lista(
            ACAO,
            unidade,
            |url| {
                decodificar_tela_get(&instalacao, url, requisitar(url, cookie.valor()?)?)
                    .map(|(html, _)| html)
            },
            |html, unidade| super::ler(&instalacao, &html, unidade, &contexto).ok(),
        )?
    {
        return Ok((unidade, lista, requisicoes.total_u8()));
    }
    let controle_login = (!tentou_oferta.get())
        .then_some(controle_login)
        .flatten()
        .filter(|controle| {
            menu(&controle.instalacao, &controle.url, &controle.html, unidade).is_ok()
        });
    let controle = match controle_login {
        Some(controle) => controle,
        None => ler_tela_via(url_controle, cookie, origem, &mut requisitar)?,
    };
    colheita.colher(&controle.html, Some(&controle.mime));
    let (unidade, lista) = ler_com(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        unidade,
        |url| {
            decodificar_tela_get(&instalacao, url, requisitar(url, cookie.valor()?)?)
                .map(|(html, _)| html)
        },
    )?;
    Ok((unidade, lista, requisicoes.total_u8()))
}

pub(super) fn ler_listagem_completa<V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<(String, Lista, u8), ErroLeitura> {
    ler_listagem_alcance_via_controle(
        url_controle,
        origem,
        cookie,
        unidade,
        colheita,
        None,
        None,
        false,
        envio,
    )
}

#[allow(clippy::too_many_arguments)]
fn ler_listagem_alcance_via_controle<V: EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    controle_login: Option<crate::transporte::envio_post::TelaDoControle>,
    pagina: Option<u32>,
    todas: bool,
    envio: &mut V,
) -> Result<(String, Lista, u8), ErroLeitura> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut tentou_oferta = false;
    let abertura = if let Some(contexto) = Contexto::do_controle(&instalacao, url_controle) {
        colheita.tentar_lista(
            ACAO,
            unidade,
            |url| {
                tentou_oferta = true;
                requisicoes.registrar();
                decodificar_tela_get(&instalacao, url, envio.get(url, cookie.valor()?)?)
                    .map(|(html, mime)| (url.to_owned(), html, mime))
            },
            |(url, html, mime), unidade| {
                let (legenda, grupos) =
                    ler_pagina_com_legenda(&instalacao, &html, unidade, &contexto).ok()?;
                Some((
                    TelaAtual { url, mime, html },
                    legenda,
                    grupos,
                    Contexto {
                        sistema: contexto.sistema,
                        unidade: contexto.unidade,
                    },
                ))
            },
        )?
    } else {
        None
    };
    let (unidade, tela, legenda, grupos) = if let Some((unidade, (tela, legenda, grupos, _))) =
        abertura
    {
        (unidade, tela, legenda, grupos)
    } else {
        let controle_login =
            (!tentou_oferta)
                .then_some(controle_login)
                .flatten()
                .filter(|controle| {
                    menu(&controle.instalacao, &controle.url, &controle.html, unidade).is_ok()
                });
        let controle = match controle_login {
            Some(controle) => controle,
            None => ler_tela_via(url_controle, cookie, origem, |url, cookie| {
                requisicoes.registrar();
                envio.get(url, cookie)
            })?,
        };
        colheita.colher(&controle.html, Some(&controle.mime));
        let (unidade, contexto, url) =
            menu(&controle.instalacao, &controle.url, &controle.html, unidade)?;
        requisicoes.registrar();
        let (html, mime) =
            decodificar_tela_get(&instalacao, &url, envio.get(&url, cookie.valor()?)?)?;
        let (legenda, grupos) = ler_pagina_com_legenda(&instalacao, &html, &unidade, &contexto)?;
        (unidade, TelaAtual { url, mime, html }, legenda, grupos)
    };
    let url_inicial = tela.url.clone();
    let contexto = Contexto::do_controle(&instalacao, &url_inicial)
        .ok_or(ErroLeitura::ContextoDoControleNaoReconhecido)?;
    let alcance = ler_alcance(
        PedidoPaginacao {
            acao: ACAO,
            formulario: FORM,
        },
        &instalacao,
        cookie,
        &unidade,
        tela,
        legenda,
        grupos,
        pagina,
        todas,
        |html| ler_pagina_com_legenda(&instalacao, html, &unidade, &contexto).map_err(Into::into),
        |g| g.id.as_str(),
        envio,
    )
    .map_err(ErroLeitura::Paginacao)?;
    let total_observado = alcance.itens.len();
    let total_declarado = legenda.total;
    let lista = Lista {
        total_declarado,
        total_observado,
        faixa_observada: alcance.faixa_observada,
        pagina_atual: alcance.pagina_atual,
        grupos: alcance.itens,
    };
    Ok((
        unidade,
        lista,
        requisicoes.total_u8().saturating_add(alcance.requisicoes),
    ))
}

pub(crate) fn listar(
    unidade: Option<&str>,
    json_mode: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let (resultado, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        ErroLeitura::sessao_encerrada,
        || listar_na_sessao(&arquivos, &indice, unidade, None, pagina, todas),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => Some(
                listar_na_sessao(&arquivos, &indice, unidade, Some(&controle), pagina, todas),
            ),
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let (atual, lista, requisicoes) = resultado;
    let requisicoes = relogin_cli::somar(requisicoes, nota.as_ref());
    if json_mode {
        let mut valor = to_value(&lista)?;
        if let Some(obj) = valor.as_object_mut() {
            obj.insert("unidade".to_owned(), json!(atual));
            obj.insert("origem".to_owned(), json!("web"));
            obj.insert("requisicoes".to_owned(), json!(requisicoes));
        }
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!("Grupos de contatos em {atual} ({})", lista.total_observado);
        for grupo in lista.grupos {
            println!("{} | {}", grupo.id, grupo.nome);
        }
    }
    Ok(())
}

fn listar_na_sessao(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    controle_login: Option<&crate::sessao_login::ControleDoRelogin>,
    pagina: Option<u32>,
    todas: bool,
) -> Result<(String, Lista, u8), ErroLeitura> {
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let controle = controle_login
        .filter(|controle| {
            sessao.confere_geracao(&controle.url, &controle.cookie)
                && Instalacao::interpretar(sessao.origem()).is_some()
        })
        .map(|_| relogin_cli::tela_do_controle(&sessao, controle_login))
        .transpose()?;
    let (unidade, lista, requisicoes) = ler_listagem_alcance_via_controle(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        controle,
        pagina,
        todas,
        &mut EnvioHttps,
    )?;
    super::ofertas::guardar(indice, &sessao, &unidade, &lista.grupos);
    Ok((unidade, lista, requisicoes))
}
