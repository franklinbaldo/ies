//! Resolução de um número pelas listas de blocos publicadas.
use super::{
    Colheita, EnvioDoControle, ErroBloco, FalhaLeitura, Leitura, Lido, ReferenciasDaSessao,
    TipoBloco,
    abertura::{Abertura, ListaAberta},
    bloco, bloco_detalhe,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco_estado::EstadoDoBloco;
use crate::instalacao::Instalacao;

/// Resolve somente entre categorias que aceitam o alvo do chamador. A lista
/// tipada ainda é lida fresca para comprovar ausência e colisões.
pub(crate) fn ler_bloco_por_numero_via_tipos<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    numero: &str,
    tipos: &[TipoBloco],
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<Lido, FalhaLeitura> {
    ler_bloco_por_numero_tipos(
        Abertura::nova(sessao, colheita, envio),
        unidade_esperada,
        numero,
        tipos,
    )
}

/// Relê uma lista publicada já validada nesta mesma operação e resolve nela o
/// detalhe atual. A lista e o detalhe são GETs novos; só a descoberta no menu
/// do Controle é dispensada.
pub(crate) fn ler_detalhe_da_lista_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    tipo: TipoBloco,
    numero: &str,
    url_lista: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<Lido, FalhaLeitura> {
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let instalacao = Instalacao::interpretar(sessao.origem()).ok_or(FalhaLeitura::Transporte(
        crate::transporte::FalhaTransporte::OrigemNaoAutorizada,
    ))?;
    let (html, mime) = abertura.get(&instalacao, url_lista)?;
    let tela = crate::transporte::envio_post::TelaDoControle {
        url: url_lista.to_owned(),
        html,
        mime,
        instalacao,
    };
    super::conferir_escopo_da_lista(&tela, &tela.html, "frmBlocoLista", tipo.acao(), unidade)
        .ok_or(FalhaLeitura::UnidadeInesperada)?;
    let lista = bloco::ler_lista(&tela.html, tipo)?;
    let href = lista.href_do_bloco(numero)?;
    let item = lista
        .lista
        .itens
        .iter()
        .find(|item| item.numero == numero)
        .ok_or(FalhaLeitura::Bloco(ErroBloco::BlocoNaoEncontradoNaPagina))?;
    let estado = item.estado;
    let url = bloco::resolver_link(
        &tela.instalacao,
        &tela.url,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )?;
    let (html, _) = abertura.get(&tela.instalacao, &url)?;
    let detalhe =
        bloco_detalhe::ler_detalhe(&html, numero, tipo, estado).map_err(FalhaLeitura::Detalhe)?;
    Ok(Lido {
        unidade: unidade.to_owned(),
        requisicoes: abertura.requisicoes,
        leitura: Leitura::Detalhe(detalhe),
        url_lista: Some(url_lista.to_owned()),
        controle: None,
        escopo_criacao: false,
    })
}

pub(super) fn ler_bloco_por_numero_alcance<V: EnvioDoControle>(
    abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    pagina: Option<u32>,
    todas: bool,
) -> Result<Lido, FalhaLeitura> {
    ler_bloco_por_numero_tipos_alcance(
        abertura,
        unidade_esperada,
        numero,
        &TipoBloco::TODOS,
        pagina,
        todas,
    )
}

pub(super) fn ler_bloco_por_numero_tipos<V: EnvioDoControle>(
    abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    tipos: &[TipoBloco],
) -> Result<Lido, FalhaLeitura> {
    ler_bloco_por_numero_tipos_alcance(abertura, unidade_esperada, numero, tipos, None, false)
}

pub(super) fn ler_bloco_por_numero_tipos_alcance<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    tipos: &[TipoBloco],
    pagina: Option<u32>,
    todas: bool,
) -> Result<Lido, FalhaLeitura> {
    let esperada = unidade_esperada.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
    let esperada = esperada.as_deref();
    let mut listas_lidas = Vec::new();
    if let Some((unidade, identidade)) =
        resolver_no_indice(&mut abertura, esperada, numero, tipos, &mut listas_lidas)?
    {
        return concluir(abertura, unidade, identidade, numero, pagina, todas);
    }
    let (controle, unidade) = abertura.controle(esperada)?;
    let mut identidade = None;
    for tipo in tipos.iter().copied() {
        let url_lista =
            match bloco::link_do_menu(&controle.instalacao, &controle.url, &controle.html, tipo) {
                Ok(link) => link,
                Err(ErroBloco::LinkDeBlocosAusente) => continue,
                Err(erro) => return Err(erro.into()),
            };
        let anterior = listas_lidas.iter().find(|lida| {
            lida.tipo == tipo && lida.unidade == unidade && lida.aberta.tela.url == url_lista
        });
        if let Some(anterior) = anterior {
            observar(
                &mut abertura,
                &mut identidade,
                &anterior.aberta,
                tipo,
                numero,
                &unidade,
                !anterior.procurado_outras_paginas,
            )?;
        } else {
            let aberta = abertura.publicada(&controle.instalacao, &url_lista, tipo, &unidade)?;
            observar(
                &mut abertura,
                &mut identidade,
                &aberta,
                tipo,
                numero,
                &unidade,
                true,
            )?;
        }
    }
    let identidade = identidade.ok_or(ErroBloco::BlocoNaoEncontradoNaPagina)?;
    let mut lido = concluir(abertura, unidade, identidade, numero, pagina, todas)?;
    lido.controle = Some(controle);
    Ok(lido)
}

struct Identidade {
    tipo: TipoBloco,
    url: String,
    url_lista: Option<String>,
    estado: EstadoDoBloco,
    instalacao: Instalacao,
}

struct ListaLida {
    tipo: TipoBloco,
    unidade: String,
    aberta: ListaAberta,
    procurado_outras_paginas: bool,
}

/// Um índice parcial não prova quais menus estão disponíveis. Mesmo com as
/// três ofertas, lê as listas atuais para detectar números ambíguos.
fn resolver_no_indice<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    esperada: Option<&str>,
    numero: &str,
    tipos: &[TipoBloco],
    listas_lidas: &mut Vec<ListaLida>,
) -> Result<Option<(String, Identidade)>, FalhaLeitura> {
    let Some((_, unidade)) = tipos
        .first()
        .and_then(|tipo| abertura.colheita.link_da_unidade(tipo.acao(), esperada))
    else {
        return Ok(None);
    };
    if !tipos.iter().copied().all(|tipo| {
        abertura
            .colheita
            .link_da_unidade(tipo.acao(), Some(&unidade))
            .is_some()
    }) {
        return Ok(None);
    }
    let mut identidade = None;
    for tipo in tipos.iter().copied() {
        let Some((_, aberta)) = abertura.guardada(tipo, Some(&unidade))? else {
            return Ok(None);
        };
        observar(
            abertura,
            &mut identidade,
            &aberta,
            tipo,
            numero,
            &unidade,
            true,
        )?;
        listas_lidas.push(ListaLida {
            tipo,
            unidade: unidade.clone(),
            aberta,
            procurado_outras_paginas: true,
        });
    }
    let identidade = identidade.ok_or(ErroBloco::BlocoNaoEncontradoNaPagina)?;
    Ok(Some((unidade, identidade)))
}

fn observar<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    identidade: &mut Option<Identidade>,
    aberta: &ListaAberta,
    tipo: TipoBloco,
    numero: &str,
    unidade: &str,
    procurar_outras: bool,
) -> Result<(), FalhaLeitura> {
    let lista = &aberta.lista;
    let tela = &aberta.tela;
    if let Some(item) = lista.lista.itens.iter().find(|item| item.numero == numero) {
        if identidade.is_some() {
            return Err(FalhaLeitura::IdentidadeDoBlocoAmbigua);
        }
        let url = bloco::resolver_link(
            &tela.instalacao,
            &tela.url,
            lista.href_do_bloco(numero)?,
            AcaoDoSei::RelBlocoProtocoloListar,
            Some(numero),
        )?;
        *identidade = Some(Identidade {
            tipo,
            url,
            url_lista: super::conferir_escopo_da_lista(
                tela,
                &tela.html,
                "frmBlocoLista",
                tipo.acao(),
                unidade,
            )
            .map(|()| tela.url.clone()),
            estado: item.estado,
            instalacao: tela.instalacao.clone(),
        });
        return Ok(());
    }
    if !procurar_outras {
        return Ok(());
    }
    let localizado = super::busca_paginada::procurar_bloco_outras_paginas(
        aberta,
        tipo,
        numero,
        unidade,
        abertura.sessao,
        abertura.envio,
        &mut abertura.requisicoes,
    )?;
    if let Some(localizado) = localizado {
        if identidade.is_some() {
            return Err(FalhaLeitura::IdentidadeDoBlocoAmbigua);
        }
        *identidade = Some(Identidade {
            tipo,
            url: localizado.url,
            url_lista: None,
            estado: localizado.estado,
            instalacao: tela.instalacao.clone(),
        });
    }
    Ok(())
}

fn mapear_erro_paginacao_detalhe(err: anyhow::Error) -> FalhaLeitura {
    let texto = format!("{err:#}");
    match err.downcast::<crate::transporte::FalhaTransporte>() {
        Ok(transporte) => FalhaLeitura::Transporte(transporte),
        Err(err) => match err.downcast::<bloco_detalhe::ErroBlocoDetalhe>() {
            Ok(det) => FalhaLeitura::Detalhe(det),
            Err(_) if texto.contains("não existe") => {
                FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida)
            }
            Err(_) => FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente),
        },
    }
}

fn concluir<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: String,
    identidade: Identidade,
    numero: &str,
    pagina: Option<u32>,
    todas: bool,
) -> Result<Lido, FalhaLeitura> {
    let Identidade {
        tipo,
        url,
        url_lista,
        estado,
        instalacao,
    } = identidade;
    let (html, mime) = abertura.get(&instalacao, &url)?;
    let mut detalhe =
        bloco_detalhe::ler_detalhe(&html, numero, tipo, estado).map_err(FalhaLeitura::Detalhe)?;
    if pagina.is_some() || todas {
        let legenda = crate::legenda::Legenda {
            total: detalhe.total_declarado,
            faixa: detalhe.faixa_observada,
        };
        let primeira = crate::visao_do_controle::TelaAtual { url, mime, html };
        let primeiros = std::mem::take(&mut detalhe.itens);
        let alcance = crate::paginacao_infra_lista::ler_alcance(
            crate::paginacao_infra_lista::PedidoPaginacao {
                acao: AcaoDoSei::RelBlocoProtocoloListar,
                formulario: "frmRelBlocoProtocoloLista",
            },
            &instalacao,
            abertura.sessao.cookie(),
            &unidade,
            primeira,
            legenda,
            primeiros,
            pagina,
            todas,
            |html_pag| {
                let d = bloco_detalhe::ler_detalhe(html_pag, numero, tipo, estado)?;
                Ok((
                    crate::legenda::Legenda {
                        total: d.total_declarado,
                        faixa: d.faixa_observada,
                    },
                    d.itens,
                ))
            },
            |item| item.documento.as_deref().unwrap_or(item.processo.as_str()),
            abertura.envio,
        )
        .map_err(mapear_erro_paginacao_detalhe)?;
        abertura.requisicoes += usize::from(alcance.requisicoes);
        detalhe.faixa_observada = alcance.faixa_observada;
        detalhe.pagina_atual = alcance.pagina_atual;
        detalhe.itens = alcance.itens;
    }
    Ok(Lido {
        unidade,
        requisicoes: abertura.requisicoes,
        leitura: Leitura::Detalhe(detalhe),
        url_lista,
        controle: None,
        escopo_criacao: false,
    })
}
