//! Leitura independente de um bloco de assinatura gerado na unidade ativa.
use super::{EnvioDoControle, FalhaLeitura, abertura::Abertura};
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
    let super::abertura::ListaAberta { tela, lista, .. } = aberta;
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
        url,
        html,
        codificacao,
        requisicoes: abertura.requisicoes,
    })
}
