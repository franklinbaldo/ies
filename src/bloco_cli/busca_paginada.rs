//! Busca de um bloco nas páginas seguintes de `frmBlocoLista`, com restauração da página inicial.
use super::paginacao::{pagina_atual_no_formulario, post_pagina};
use super::{FalhaLeitura, abertura::ListaAberta};
use crate::bloco::{self, ErroBloco, ListaComLinks, TipoBloco};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle;

pub(super) struct BlocoLocalizado {
    pub(super) url: String,
    pub(super) estado: crate::bloco_estado::EstadoDoBloco,
}

pub(super) fn procurar_bloco_outras_paginas<V: EnvioDoControle>(
    aberta: &ListaAberta,
    tipo: TipoBloco,
    numero: &str,
    unidade: &str,
    sessao: &ReferenciasDaSessao,
    envio: &mut V,
    requisicoes: &mut usize,
) -> Result<Option<BlocoLocalizado>, FalhaLeitura> {
    let total = aberta.lista.lista.total_declarado;
    let Some(faixa_inicial) = &aberta.lista.lista.faixa_observada else {
        return Ok(None);
    };
    if faixa_inicial.inicio == 1 && faixa_inicial.fim == total {
        return Ok(None);
    }
    let tela = &aberta.tela;
    let pagina_inicial = pagina_atual_no_formulario(&tela.html)
        .and_then(|v| v.parse::<usize>().ok())
        .map_or(1, |idx| idx + 1);
    let mut cur_url = tela.url.clone();
    let mut cur_html = tela.html.clone();
    let mut cur_mime = tela.mime.clone();
    let mut pagina_corrente = pagina_inicial;
    let mut tamanho_pagina = if pagina_inicial == 1 {
        aberta.lista.lista.itens.len()
    } else {
        0
    };
    let mut encontrado = None;
    let resolver =
        |lista: &ListaComLinks, tela_url: &str| -> Result<Option<BlocoLocalizado>, FalhaLeitura> {
            let Some(item) = lista.lista.itens.iter().find(|item| item.numero == numero) else {
                return Ok(None);
            };
            let url = bloco::resolver_link(
                &tela.instalacao,
                tela_url,
                lista.href_do_bloco(numero)?,
                crate::acao_do_sei::AcaoDoSei::RelBlocoProtocoloListar,
                Some(numero),
            )?;
            Ok(Some(BlocoLocalizado {
                url,
                estado: item.estado,
            }))
        };
    if pagina_inicial != 1 {
        let (p1, u, h, m) = match post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            tela,
            aberta.guardada,
            tipo,
            1,
            total,
            None,
            unidade,
            sessao,
            envio,
            requisicoes,
        ) {
            Ok(res) => res,
            Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida)) => return Ok(None),
            Err(erro) => return Err(erro),
        };
        tamanho_pagina = p1.lista.itens.len();
        cur_url = u;
        cur_html = h;
        cur_mime = m;
        pagina_corrente = 1;
        encontrado = resolver(&p1, &cur_url)?;
    }
    if tamanho_pagina == 0 || total == 0 {
        return Err(FalhaLeitura::Bloco(ErroBloco::FaixaDeBlocosIncoerente));
    }
    let total_paginas = total.div_ceil(tamanho_pagina);
    if encontrado.is_none() {
        for pagina in 2..=total_paginas {
            if pagina == pagina_inicial {
                continue;
            }
            let (pn, u, h, m) = match post_pagina(
                &cur_url,
                &cur_html,
                &cur_mime,
                tela,
                aberta.guardada,
                tipo,
                pagina,
                total,
                Some(tamanho_pagina),
                unidade,
                sessao,
                envio,
                requisicoes,
            ) {
                Ok(res) => res,
                Err(FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida)) => break,
                Err(erro) => return Err(erro),
            };
            cur_url = u;
            cur_html = h;
            cur_mime = m;
            pagina_corrente = pagina;
            if let Some(hit) = resolver(&pn, &cur_url)? {
                encontrado = Some(hit);
                break;
            }
        }
    }
    if pagina_corrente != pagina_inicial {
        let _ = post_pagina(
            &cur_url,
            &cur_html,
            &cur_mime,
            tela,
            aberta.guardada,
            tipo,
            pagina_inicial,
            total,
            Some(tamanho_pagina),
            unidade,
            sessao,
            envio,
            requisicoes,
        )?;
    }
    Ok(encontrado)
}
