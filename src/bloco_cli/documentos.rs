//! Leitura independente de um bloco de assinatura gerado na unidade ativa.
use super::{
    EnvioDoControle, FalhaLeitura,
    abertura::{Abertura, ListaAberta, conferir_escopo},
};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::bloco_estado::EstadoDoBloco;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::controle_contexto;
use crate::formulario_web::CodificacaoDaTela;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use anyhow::{Context, ensure};

pub(super) struct Foto {
    pub(super) instalacao: Instalacao,
    pub(super) unidade: String,
    pub(super) detalhe: BlocoDetalhado,
    pub(super) controle: String,
    lista_publicada: Option<String>,
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) codificacao: Option<CodificacaoDaTela>,
    pub(super) requisicoes: usize,
}

impl Foto {
    pub(super) fn alvo(&self, documento: &str) -> anyhow::Result<usize> {
        let mut candidatos = self
            .detalhe
            .itens
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (item.documento.as_deref() == Some(documento)).then_some(i));
        let alvo = candidatos.next().context("DocumentoAusenteNoBloco")?;
        ensure!(candidatos.next().is_none(), "DocumentoAmbiguoNoBloco");
        Ok(alvo)
    }

    pub(super) fn conferir_contexto(&self, sistema: &str, unidade: &str) -> anyhow::Result<()> {
        for link in [&self.controle, &self.url] {
            let (_, consulta) = link.split_once('?').context("ConsultaDeBlocoAusente")?;
            let q = ConsultaDoControlador::ler(consulta)?;
            for (chave, valor) in [("infra_sistema", sistema), ("infra_unidade_atual", unidade)] {
                ensure!(
                    q.valores(chave).next().is_none() || q.unico(chave) == Ok(valor),
                    "UnidadeOuSistemaDoFormularioDivergente"
                );
            }
        }
        Ok(())
    }
}

pub(super) fn observar<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    esperada: Option<&str>,
    bloco: &str,
) -> anyhow::Result<Foto> {
    let tipo = TipoBloco::Assinatura;
    let esperada = esperada.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
    let (unidade, aberta, controle) = if let Some((unidade, lista)) =
        abertura.guardada(tipo, esperada.as_deref())?
    {
        (unidade, lista, abertura.sessao.url_do_controle().to_owned())
    } else {
        let (controle, unidade) = abertura.controle(esperada.as_deref())?;
        let url = bloco::link_do_menu(&controle.instalacao, &controle.url, &controle.html, tipo)?;
        let lista = abertura.publicada(&controle.instalacao, &url, tipo, &unidade)?;
        (unidade, lista, controle.url)
    };
    ler_detalhe(abertura, unidade, aberta, controle, bloco)
}

pub(super) fn reler<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    antes: &Foto,
    bloco: &str,
) -> anyhow::Result<Foto> {
    let tipo = TipoBloco::Assinatura;
    if let Some(url) = &antes.lista_publicada {
        match abertura.publicada(&antes.instalacao, url, tipo, &antes.unidade) {
            Ok(lista)
                if conferir_escopo(&lista.tela, &lista.tela.html, tipo, &antes.unidade)
                    .is_some() =>
            {
                return ler_detalhe(
                    abertura,
                    antes.unidade.clone(),
                    lista,
                    antes.controle.clone(),
                    bloco,
                );
            }
            Err(FalhaLeitura::Transporte(erro))
                if !erro
                    .status_http()
                    .is_some_and(|r| matches!(r.status, 404 | 410)) =>
            {
                return Err(erro.into());
            }
            Ok(_) | Err(_) => {
                abertura
                    .colheita
                    .esquecer_link_lido(tipo.acao(), &antes.unidade, url)
            }
        }
    }
    observar(abertura, Some(&antes.unidade), bloco)
}

fn ler_detalhe<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: String,
    aberta: ListaAberta,
    controle: String,
    bloco: &str,
) -> anyhow::Result<Foto> {
    let tipo = TipoBloco::Assinatura;
    let ListaAberta {
        tela,
        lista,
        guardada,
    } = aberta;
    let lista_publicada = (!guardada
        && conferir_escopo(&tela, &tela.html, tipo, &unidade).is_some())
    .then(|| tela.url.clone());
    let publicado = lista
        .lista
        .itens
        .iter()
        .find(|item| item.numero == bloco)
        .context("BlocoAusenteNaPagina")?;
    ensure!(publicado.estado == EstadoDoBloco::Gerado, "BlocoNaoGerado");
    let url = bloco::resolver_link(
        &tela.instalacao,
        &tela.url,
        lista.href_do_bloco(bloco)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(bloco),
    )?;
    let (html, mime) = abertura.get(&tela.instalacao, &url)?;
    let codificacao = super::codificacao_da_tela(&mime);
    let dom = arvore(&html);
    ensure!(
        controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade.as_str()),
        FalhaLeitura::UnidadeInesperada
    );
    let detalhe = ler_detalhe_anotacoes_literais(&html, bloco, tipo, publicado.estado)
        .map_err(FalhaLeitura::Detalhe)?;
    ensure!(
        detalhe.total_declarado == detalhe.itens.len(),
        "DetalheDoBlocoParcial"
    );
    Ok(Foto {
        instalacao: tela.instalacao,
        unidade,
        detalhe,
        controle,
        lista_publicada,
        url,
        html,
        codificacao,
        requisicoes: abertura.requisicoes,
    })
}
