//! Versão N e foto `DOC.vN.html` de `ies documento DOC` (Refs #88, #207;
//! contracts/cli/documento-obter-versoes.md), depois da árvore conferida:
//! a barra do `DOCUMENTO` publica a lista de versões (link assinado) e a
//! edição; a lista (`documento_versao_listar`) publica, por linha, o
//! `documento_visualizar` assinado da versão. Nenhum link montado, nenhum
//! editor. `versao_atual` só do rodapé servido ou da lista lida (decisão
//! de custo: nenhum GET só para ela).
use super::super::abertura::{Contexto, Lida, Rede};
use super::super::{EnvioDoProcesso, SessaoDoProcesso};
use super::{ErroDocumentoObter, FimDaLeitura, NoLido, PedidoDoDocumento, abrir, fora_do_html};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo;
use crate::arvore_processo::{BarraDoDocumento, EnderecoDoConteudo, ler_barra_do_documento};
use crate::documento_versoes::{
    ErroVersao, HistoricoDocumento, VersaoDocumento, interpretar_historico,
};
use crate::documento_web::{identidade_do_titulo, texto_do_corpo};
use crate::indice_local::{DocumentoGuardado, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::rodape_do_documento::versao_do_rodape;

/// O que a leitura pede além do conteúdo atual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PedidoDeVersoes {
    /// `--versao N`: lê a versão N em vez do conteúdo atual.
    pub(crate) versao: Option<VersaoDocumento>,
    /// `--saida DIR` (#207): a foto `DOC.vN.html` da versão lida, que
    /// exige saber N (rodapé ou lista).
    pub(crate) foto: bool,
    /// Preservar HTML no cache, sem GET adicional para versão desconhecida.
    pub(crate) cache: bool,
}

/// Por que `versao_atual` não foi publicada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SemVersaoAtual {
    /// O conteúdo lido não serve o rodapé `versão N` e a lista não foi pedida.
    NaoServidaNoConteudo,
}

impl SemVersaoAtual {
    pub(crate) fn motivo(self) -> &'static str {
        match self {
            Self::NaoServidaNoConteudo => "nao_servida_no_conteudo",
        }
    }
}

/// O HTML que o SEI serviu da versão N, que a CLI grava como
/// `DOC.vN.html` (#207).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct FotoDaVersao {
    pub(crate) versao: VersaoDocumento,
    pub(crate) html: crate::tela_html::HtmlServido,
}

impl std::fmt::Debug for FotoDaVersao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FotoDaVersao(v{}, <html>)", self.versao.numero())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VersoesDoDocumento {
    /// A versão do texto publicado: N de `--versao N` ou a do rodapé.
    pub(crate) lida: Option<VersaoDocumento>,
    pub(crate) atual: Result<VersaoDocumento, SemVersaoAtual>,
    /// Só com `--saida` e num documento interno.
    pub(crate) foto: Option<FotoDaVersao>,
    /// HTML lido para o cache, mesmo quando a versão é desconhecida.
    pub(crate) cache_html: Option<crate::tela_html::HtmlServido>,
    pub(crate) crc_rodape: Option<String>,
}

/// O documento já conferido na árvore lida pelo caminho que a abriu
/// (pesquisa rápida, índice ou `--processo`): a barra vem desse HTML.
pub(super) struct NoConferido<'a> {
    pub(super) instalacao: &'a Instalacao,
    /// O número SEI pedido.
    pub(super) numero: &'a str,
    /// O HTML da árvore com o nó.
    pub(super) html: &'a str,
    pub(super) id_documento: &'a str,
    /// O `id_procedimento` do nó `PROCESSO` da árvore conferida.
    pub(super) id_procedimento: &'a str,
}

impl NoConferido<'_> {
    fn barra(&self) -> Result<BarraDoDocumento, ErroDocumentoObter> {
        ler_barra_do_documento(
            self.instalacao,
            self.html,
            self.id_documento,
            self.id_procedimento,
        )
        .map_err(ErroDocumentoObter::BarraDoDocumento)
    }
}

pub(crate) struct ListaDeVersoes {
    pub(crate) numero: String,
    pub(crate) processo: String,
    pub(crate) historico: HistoricoDocumento,
    pub(crate) requisicoes: u8,
}

#[derive(Clone, Copy)]
struct SoHistorico;

impl FimDaLeitura for SoHistorico {
    type Lido = ListaDeVersoes;

    fn pela_lista_guardada<V: EnvioDoProcesso>(
        self,
        contexto: &Contexto<'_>,
        rede: &mut Rede<'_, V>,
        guardado: Option<&DocumentoGuardado>,
        numero: &str,
    ) -> Result<Option<ListaDeVersoes>, ErroDocumentoObter> {
        if contexto.unidade_pedida.is_some_and(|pedida| {
            contexto
                .indice
                .unidade_observada(&contexto.instalacao, &contexto.geracao)
                .is_none_or(|observada| !pedida.split_whitespace().eq(observada.split_whitespace()))
        }) {
            return Ok(None);
        }
        let (Some(sistema), Some(unidade)) = (
            contexto.sistema_id.as_deref(),
            contexto.unidade_id.as_deref(),
        ) else {
            return Ok(None);
        };
        let encontrado;
        let guardado = match guardado {
            Some(guardado) => guardado,
            None => {
                let Some(documento) = contexto
                    .indice
                    .documento_por_numero(&contexto.instalacao, numero)
                else {
                    return Ok(None);
                };
                if contexto
                    .indice
                    .id_por_nup(&contexto.instalacao, contexto.nup)
                    .as_deref()
                    != Some(documento.id_procedimento.as_str())
                {
                    return Ok(None);
                }
                encontrado = documento;
                &encontrado
            }
        };
        let id_procedimento = &guardado.id_procedimento;
        let id_documento = &guardado.id_documento;
        let alvo = format!("versoes:{id_procedimento}:{id_documento}");
        let Some(chave) = contexto.chave(AcaoDoSei::DocumentoVersaoListar, &alvo) else {
            return Ok(None);
        };
        let Some(url) = contexto.indice.link(&contexto.instalacao, chave) else {
            return Ok(None);
        };
        let url = url.url();
        if !oferta_de_lista_valida(url, id_procedimento, id_documento, sistema, unidade) {
            contexto.esquecer_link_lido(AcaoDoSei::DocumentoVersaoListar, &alvo, url);
            return Ok(None);
        }
        let html = match rede.get(url).map_err(ErroDocumentoObter::Processo)? {
            Lida::Html { html, .. } => html,
            Lida::Redirecionamento(local)
                if super::super::login::destino(local.as_deref())
                    == super::super::login::DestinoDoRedirecionamento::Login =>
            {
                return Err(ErroDocumentoObter::Processo(
                    super::super::ErroProcessoObter::SessaoEncerrada(
                        crate::erro_publico::SessaoEncerrada,
                    ),
                ));
            }
            Lida::Login => {
                return Err(ErroDocumentoObter::Processo(
                    super::super::ErroProcessoObter::SessaoEncerrada(
                        crate::erro_publico::SessaoEncerrada,
                    ),
                ));
            }
            Lida::Falha(falha) if falha.status_http().is_some_and(|http| http.status == 404) => {
                contexto.esquecer_link_lido(AcaoDoSei::DocumentoVersaoListar, &alvo, url);
                return Ok(None);
            }
            Lida::Redirecionamento(_) => {
                contexto.esquecer_link_lido(AcaoDoSei::DocumentoVersaoListar, &alvo, url);
                return Ok(None);
            }
            Lida::Falha(falha) => {
                return Err(ErroDocumentoObter::Processo(
                    super::super::ErroProcessoObter::Transporte(falha),
                ));
            }
        };
        let Ok(historico) = interpretar_historico(&html, id_documento, None) else {
            contexto.esquecer_link_lido(AcaoDoSei::DocumentoVersaoListar, &alvo, url);
            return Ok(None);
        };
        Ok(Some(ListaDeVersoes {
            numero: numero.to_owned(),
            processo: contexto.nup.to_owned(),
            historico,
            requisicoes: rede.requisicoes.total_u8(),
        }))
    }

    fn aceita_arvore_documental(self) -> bool {
        true
    }

    fn concluir<V: EnvioDoProcesso>(
        self,
        contexto: &Contexto<'_>,
        rede: &mut Rede<'_, V>,
        lido: NoLido<'_>,
        numero: &str,
    ) -> Result<ListaDeVersoes, ErroDocumentoObter> {
        let no = NoConferido {
            instalacao: &contexto.instalacao,
            numero,
            html: lido.html,
            id_documento: &lido.no.id,
            id_procedimento: &lido.processo.id,
        };
        let (historico, url) = ler_historico_publicado(rede, &no)?;
        let unidade_conferida = contexto.unidade_pedida.is_none_or(|pedida| {
            lido.unidade
                .as_deref()
                .is_some_and(|observada| pedida.split_whitespace().eq(observada.split_whitespace()))
        });
        if unidade_conferida
            && let (Some(sistema), Some(unidade)) = (
                contexto.sistema_id.as_deref(),
                contexto.unidade_id.as_deref(),
            )
            && oferta_de_lista_valida(&url, &lido.processo.id, &lido.no.id, sistema, unidade)
        {
            let alvo = format!("versoes:{}:{}", lido.processo.id, lido.no.id);
            contexto.aprender_link(AcaoDoSei::DocumentoVersaoListar, &alvo, &url);
        }
        Ok(ListaDeVersoes {
            numero: numero.to_owned(),
            processo: lido.processo.nup.clone(),
            historico,
            requisicoes: rede.requisicoes.total_u8(),
        })
    }
}

fn oferta_de_lista_valida(
    url: &str,
    processo: &str,
    documento: &str,
    sistema: &str,
    unidade: &str,
) -> bool {
    let Ok(consulta) = crate::consulta_do_controlador::ConsultaDoControlador::da_url(
        url.split_once('?').map(|(_, consulta)| consulta),
    ) else {
        return false;
    };
    consulta.acao() == Ok(AcaoDoSei::DocumentoVersaoListar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(processo)
        && consulta.unico("id_documento") == Ok(documento)
        && consulta.unico("infra_sistema") == Ok(sistema)
        && consulta.unico("infra_unidade_atual") == Ok(unidade)
        && consulta
            .unico("infra_hash")
            .is_ok_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Lê o histórico ofertado pelo nó sem requisitar o conteúdo de uma versão.
pub(crate) fn listar_versoes<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    controle_do_relogin: Option<crate::transporte::envio_post::TelaDoControle>,
) -> Result<ListaDeVersoes, ErroDocumentoObter> {
    abrir(
        sessao,
        pedido,
        SoHistorico,
        indice,
        envio,
        controle_do_relogin,
    )
}

/// Documento externo (`documento_download_anexo`), antes do GET do anexo:
/// o arquivo não serve rodapé e não há HTML para fotografar. Com `--versao N`,
/// a barra (já no HTML, 0 GET) não publica a lista, observado no acervo:
/// recusa tipada; uma barra de externo com a lista não foi observada.
pub(super) fn do_externo(
    no: &NoConferido<'_>,
    pedido: PedidoDeVersoes,
) -> Result<VersoesDoDocumento, ErroDocumentoObter> {
    if pedido.versao.is_some() {
        return Err(match no.barra()?.versoes {
            None => ErroDocumentoObter::ListaDeVersoesNaoPublicadaNaArvore,
            Some(_) => ErroDocumentoObter::BarraDoDocumentoForaDaFormaObservada,
        });
    }
    Ok(VersoesDoDocumento {
        lida: None,
        atual: Err(SemVersaoAtual::NaoServidaNoConteudo),
        foto: None,
        cache_html: None,
        crc_rodape: None,
    })
}

/// Tipo, texto e versões do documento, com o mínimo de GETs do pedido.
pub(super) fn ler_versoes<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
    conteudo: &EnderecoDoConteudo,
    pedido: PedidoDeVersoes,
) -> Result<(String, String, VersoesDoDocumento), ErroDocumentoObter> {
    match pedido.versao {
        None => ler_atual(rede, no, conteudo, pedido.foto, pedido.cache),
        Some(n) => ler_versao(rede, no, n, pedido.foto, pedido.cache),
    }
}

/// O conteúdo atual (`Nos[i].src`); a versão vem do rodapé servido. A
/// lista só é pedida para a foto, quando o rodapé não declara a versão;
/// sem rodapé e sem lista publicada, a foto é recusa tipada.
fn ler_atual<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
    conteudo: &EnderecoDoConteudo,
    foto: bool,
    cache: bool,
) -> Result<(String, String, VersoesDoDocumento), ErroDocumentoObter> {
    let (tipo, texto, html) = ler_pagina(rede, conteudo.as_str(), no.numero)?;
    let servida = versao_do_rodape(&html);
    // Um link assinado no corpo impede persistencia em cache, nao a
    // leitura da versao. A foto explicita tem sua própria verificação.
    let cache_html = (cache && !html.contains("infra_hash")).then(|| html.clone());
    let crc_rodape = crate::rodape_do_documento::crc_do_rodape(&html);
    let mut versoes = VersoesDoDocumento {
        lida: servida,
        atual: servida.ok_or(SemVersaoAtual::NaoServidaNoConteudo),
        foto: None,
        cache_html,
        crc_rodape,
    };
    if !foto {
        return Ok((tipo, texto, versoes));
    }
    let foto = fotografar_atual(rede, no, html, servida)?;
    versoes.atual = Ok(foto.versao);
    versoes.foto = Some(foto);
    Ok((tipo, texto, versoes))
}

/// Lê apenas a cópia HTML, inclusive uma minuta sem texto.
pub(super) fn ler_foto_atual<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
    conteudo: &EnderecoDoConteudo,
) -> Result<FotoDaVersao, ErroDocumentoObter> {
    let (_, html) = ler_html(rede, conteudo.as_str(), no.numero)?;
    let servida = versao_do_rodape(&html);
    fotografar_atual(rede, no, html, servida)
}

fn fotografar_atual<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
    html: crate::tela_html::HtmlServido,
    servida: Option<VersaoDocumento>,
) -> Result<FotoDaVersao, ErroDocumentoObter> {
    let versao = if let Some(versao) = servida {
        versao
    } else {
        historico_publicado(rede, no)?
            .atual()
            .ok_or(ErroDocumentoObter::Versoes(ErroVersao::ListaIncompleta))?
    };
    fotografar(no, versao, html)
}

/// `--versao N`: a lista publicada na barra e o `documento_visualizar` da
/// linha N; o conteúdo atual não é pedido. Com `--saida`, a foto é a da
/// versão N, histórica ou atual.
fn ler_versao<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
    n: VersaoDocumento,
    foto: bool,
    cache: bool,
) -> Result<(String, String, VersoesDoDocumento), ErroDocumentoObter> {
    let historico = historico_publicado(rede, no)?;
    let atual = historico
        .atual()
        .ok_or(ErroDocumentoObter::Versoes(ErroVersao::ListaIncompleta))?;
    let entrada = historico
        .selecionar(n)
        .map_err(ErroDocumentoObter::Versoes)?;
    let url = conferir_endereco_relativo(
        no.instalacao,
        entrada.link_privado(),
        AcaoDoSei::DocumentoVisualizar,
        no.id_procedimento,
    )
    .map_err(ErroDocumentoObter::LinkDaVersaoRecusado)?;
    let (tipo, texto, html) = ler_pagina(rede, &url, no.numero)?;
    // Um link assinado no corpo impede persistencia em cache, nao a
    // leitura da versao. A foto explicita tem sua própria verificação.
    let cache_html = (cache && !html.contains("infra_hash")).then(|| html.clone());
    let crc_rodape = crate::rodape_do_documento::crc_do_rodape(&html);
    if versao_do_rodape(&html).is_some_and(|servida| servida != n) {
        return Err(ErroDocumentoObter::VersaoServidaDiferenteDaPedida);
    }
    let foto = if foto {
        Some(fotografar(no, n, html)?)
    } else {
        None
    };
    let versoes = VersoesDoDocumento {
        crc_rodape,
        lida: Some(n),
        atual: Ok(atual),
        foto,
        cache_html,
    };
    Ok((tipo, texto, versoes))
}

/// A foto da versão N, com referências nativas na forma do editor.
fn fotografar(
    no: &NoConferido<'_>,
    versao: VersaoDocumento,
    html: crate::tela_html::HtmlServido,
) -> Result<FotoDaVersao, ErroDocumentoObter> {
    let html = crate::foto_documento::preparar_html(html, no.instalacao, no.id_procedimento)
        .ok_or(ErroDocumentoObter::ConteudoComLinkAssinado)?;
    Ok(FotoDaVersao { versao, html })
}

/// GET da lista publicada na barra, interpretada pelo leitor do histórico.
fn historico_publicado<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
) -> Result<HistoricoDocumento, ErroDocumentoObter> {
    ler_historico_publicado(rede, no).map(|(historico, _)| historico)
}

fn ler_historico_publicado<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    no: &NoConferido<'_>,
) -> Result<(HistoricoDocumento, String), ErroDocumentoObter> {
    let lista = no
        .barra()?
        .versoes
        .ok_or(ErroDocumentoObter::ListaDeVersoesNaoPublicadaNaArvore)?;
    let url = lista.as_str().to_owned();
    let html = match rede.get(&url).map_err(ErroDocumentoObter::Processo)? {
        Lida::Html { html, .. } => html,
        outra @ (Lida::Redirecionamento(_) | Lida::Login | Lida::Falha(_)) => {
            return Err(ErroDocumentoObter::Processo(fora_do_html(outra)));
        }
    };
    let historico =
        interpretar_historico(&html, no.id_documento, None).map_err(ErroDocumentoObter::Versoes)?;
    Ok((historico, url))
}

/// GET de um `documento_visualizar` assinado: tipo, texto e o HTML servido;
/// o título tem de ser do mesmo número SEI.
fn ler_pagina<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    url: &str,
    numero: &str,
) -> Result<(String, String, crate::tela_html::HtmlServido), ErroDocumentoObter> {
    let (tipo, html) = ler_html(rede, url, numero)?;
    let texto = texto_do_corpo(&html).map_err(ErroDocumentoObter::Corpo)?;
    Ok((tipo, texto, html))
}

fn ler_html<V: EnvioDoProcesso>(
    rede: &mut Rede<'_, V>,
    url: &str,
    numero: &str,
) -> Result<(String, crate::tela_html::HtmlServido), ErroDocumentoObter> {
    let html = match rede.get(url).map_err(ErroDocumentoObter::Processo)? {
        Lida::Html { html, .. } => html,
        outra @ (Lida::Redirecionamento(_) | Lida::Login | Lida::Falha(_)) => {
            return Err(ErroDocumentoObter::Processo(fora_do_html(outra)));
        }
    };
    let identidade = identidade_do_titulo(&html).map_err(ErroDocumentoObter::Titulo)?;
    if identidade.numero != numero {
        return Err(ErroDocumentoObter::TituloDeOutroDocumento);
    }
    Ok((identidade.tipo, html))
}
