//! Abre o catálogo fresco com a oferta da unidade atual.
use super::*;
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::ler_tela_contada;

pub(super) struct Catalogo {
    pub(super) unidade: String,
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) mime: String,
    pub(super) instalacao: Instalacao,
    pub(super) requisicoes: u8,
}

pub(super) fn obter(
    sessao: &ReferenciasDaSessao,
    indice: &IndiceLocal,
    unidade_pedida: Option<&str>,
) -> Result<Catalogo, FalhaLeitura> {
    let colheita = Colheita::das_referencias(indice, sessao);
    let mut contagem = ContagemDeRequisicoes::default();
    let mut url_guardada = None;
    let guardada = colheita.tentar_lista(
        AcaoDoSei::MarcadorListar,
        unidade_pedida,
        |url| {
            url_guardada = Some(url.to_owned());
            let tela = ler_tela_contada(sessao, url, &mut contagem)?;
            Ok((tela.html, tela.mime))
        },
        |(html, mime), esperada| {
            let unidade = crate::controle_contexto::unidade_html(&arvore(&html))
                .ok()
                .flatten()?;
            (unidade == esperada && lista_acao::ler_catalogo_atual(&html).is_ok())
                .then_some((html, mime))
        },
    )?;
    if let Some((unidade, (html, mime))) = guardada {
        let url = url_guardada.ok_or(FalhaLeitura::LinkAusente)?;
        let instalacao =
            Instalacao::interpretar(sessao.origem()).ok_or(FalhaLeitura::LinkInvalido)?;
        return Ok(Catalogo {
            unidade,
            url,
            html,
            mime,
            instalacao,
            requisicoes: contagem.total_u8(),
        });
    }

    contagem.registrar();
    let controle = transporte::envio_post::ler_tela_do_controle(sessao)?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade_pedida.is_some_and(|esperada| esperada != unidade) {
        return Err(FalhaLeitura::UnidadeInesperada);
    }
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = link_do_menu(&controle.html, &controle.url, &controle.instalacao)?;
    let tela = ler_tela_contada(sessao, &url, &mut contagem)?;
    conferir_unidade_da_lista(&tela.html, &unidade)?;
    lista_acao::ler_catalogo_atual(&tela.html)?;
    Ok(Catalogo {
        unidade,
        url,
        html: tela.html,
        mime: tela.mime,
        instalacao: controle.instalacao,
        requisicoes: contagem.total_u8(),
    })
}
