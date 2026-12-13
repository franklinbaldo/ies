//! Oferta da lista que a barra do documento publicou, com releitura fresca.
use super::{
    ACAO, FalhaDaLeituraDosComentarios, LeituraDosComentarios, RELACAO, conferir_url, consultar,
};
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, PedidoDoDocumento, SessaoDoProcesso,
};
use crate::transporte::FalhaTransporte;

pub(super) fn tentar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<Option<LeituraDosComentarios>, FalhaDaLeituraDosComentarios> {
    let numero = pedido.numero.as_str();
    let Some(vinculo) = indice.documento_por_numero(instalacao, numero) else {
        return Ok(None);
    };
    let Some(nup) = indice.nup_por_id(instalacao, &vinculo.id_procedimento) else {
        return Ok(None);
    };
    if pedido.processo.is_some_and(|pedido| pedido.as_str() != nup) {
        return Ok(None);
    }
    let Ok(unidade) = unidade_dos_links(sessao.url_do_controle) else {
        return Ok(None);
    };
    let cookie = sessao.cookie.lido()?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    if pedido.unidade.is_some_and(|pedida| {
        indice
            .unidade_observada(instalacao, &geracao)
            .is_none_or(|observada| !pedida.split_whitespace().eq(observada.split_whitespace()))
    }) {
        return Ok(None);
    }
    let alvo = alvo_documental(&vinculo.id_procedimento, &vinculo.id_documento);
    let chave = ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: &unidade,
        acao: ACAO,
        alvo: &alvo,
    };
    let Some(oferta) = indice.link(instalacao, chave) else {
        return Ok(None);
    };
    let url = oferta.url();
    let base = format!("{}/", instalacao.url_base());
    let relacao = url
        .strip_prefix(&base)
        .filter(|_| unidade_dos_links(url).as_ref() == Ok(&unidade))
        .filter(|_| {
            pedido.unidade.is_none()
                || id_decimal(sessao.url_do_controle, "infra_sistema").is_ok_and(|sistema| {
                    crate::colheita_do_controle::compativel_com_unidade(url, sistema, &unidade)
                })
        })
        .and_then(|href| {
            let relacao = id_decimal(href, RELACAO).ok()?;
            conferir_url(instalacao, href, ACAO, &vinculo.id_procedimento, relacao).ok()?;
            Some(relacao)
        });
    if let Some(relacao) = relacao {
        match consultar(
            rede,
            instalacao,
            (&vinculo.id_procedimento, relacao),
            url,
            &cookie,
        ) {
            Ok(consulta) if consulta.unidade.as_deref() == Some(unidade.as_str()) => {
                return Ok(Some(LeituraDosComentarios {
                    numero: numero.to_owned(),
                    id_documento: vinculo.id_documento,
                    processo_nup: nup,
                    id_procedimento: vinculo.id_procedimento,
                    lista: consulta.lista,
                    legenda: consulta.legenda,
                    html: consulta.html,
                    mime: consulta.mime,
                    faixa_observada: None,
                    pagina_atual: None,
                    lista_completa: true,
                    url_lista: url.to_owned(),
                    relacao: relacao.to_owned(),
                    cadastro: consulta.cadastro,
                    requisicoes: rede.feitas(),
                }));
            }
            Err(erro) if erro.is::<crate::erro_publico::SessaoEncerrada>() => {
                return Err(crate::erro_publico::SessaoEncerrada.into());
            }
            Err(erro) => {
                if let Some(falha) = erro.downcast_ref::<FalhaTransporte>()
                    && !matches!(falha, FalhaTransporte::Status(status) if matches!(status.status, 404 | 410))
                {
                    return Err(falha.clone().into());
                }
            }
            Ok(_) => {}
        }
    }
    indice.esquecer_link_lido(instalacao, chave, url);
    Ok(None)
}

pub(super) fn guardar(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    aberto: &DocumentoNaArvoreAberto,
    url: &str,
    unidade: &str,
) {
    if id_decimal(sessao.url_do_controle, "infra_unidade_atual") != Ok(unidade)
        || id_decimal(url, "infra_unidade_atual") != Ok(unidade)
    {
        return;
    }
    let geracao = crate::sessao_login::geracao_da_sessao(&aberto.cookie);
    let alvo = alvo_documental(&aberto.processo.id, &aberto.id_documento);
    indice.guardar_link(
        instalacao,
        ChaveDoLink {
            geracao_sessao: &geracao,
            unidade,
            acao: ACAO,
            alvo: &alvo,
        },
        url,
    );
}

pub(super) fn alvo_documental(processo: &str, documento: &str) -> String {
    format!("documento:{processo}:{documento}")
}
