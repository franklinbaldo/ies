//! Leitura independente de um bloco de assinatura gerado na unidade ativa.
use super::{EnvioDoControle, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::bloco_estado::EstadoDoBloco;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::CodificacaoDaTela;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::{controle_contexto, controle_reconhecido, transporte};
use anyhow::{Context, ensure};

pub(super) struct Foto {
    pub(super) instalacao: Instalacao,
    pub(super) unidade: String,
    pub(super) detalhe: BlocoDetalhado,
    pub(super) controle: String,
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) codificacao: Option<CodificacaoDaTela>,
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
    sessao: &ReferenciasDaSessao,
    esperada: Option<&str>,
    bloco: &str,
    envio: &mut V,
) -> anyhow::Result<Foto> {
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if esperada.is_some_and(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") != unidade) {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let instalacao = controle.instalacao;
    let tipo = TipoBloco::Assinatura;
    let url_lista = bloco::link_do_menu(&instalacao, &controle.url, &controle.html, tipo)?;
    let cookie = sessao.cookie().valor()?;
    let html = transporte::decodificar_resposta(envio.get(&url_lista, cookie)?)?;
    let lista = bloco::ler_lista(&html, tipo)?;
    let publicado = lista
        .lista
        .itens
        .iter()
        .find(|item| item.numero == bloco)
        .context("BlocoAusenteNaPagina")?;
    ensure!(publicado.estado == EstadoDoBloco::Gerado, "BlocoNaoGerado");
    let url = bloco::resolver_link(
        &instalacao,
        &url_lista,
        lista.href_do_bloco(bloco)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(bloco),
    )?;
    let resposta = envio.get(&url, cookie)?;
    let codificacao = super::codificacao_da_tela(&resposta.mime);
    let html = transporte::decodificar_resposta(resposta)?;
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
        instalacao,
        unidade,
        detalhe,
        controle: controle.url,
        url,
        html,
        codificacao,
    })
}
