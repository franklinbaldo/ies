//! Exclusão singular de bloco de assinatura vazio, exclusivamente na bancada.
use super::oferta_lista;
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::indice_local::IndiceLocal;
use crate::origem_de_treinamento::Escrita;
use crate::tela_html::arvore;
use crate::{Cli, configuracao, controle_contexto};

mod derivacao;

const AVISO: &str =
    "Exclusão não confirmada; a escrita pode ter ocorrido. Consulte antes de repetir";

#[derive(serde::Serialize)]
struct Recibo {
    unidade: String,
    bloco: BlocoLido,
    excluido: bool,
}

fn conferir_unidade(html: &crate::tela_html::HtmlServido, unidade: &str) -> anyhow::Result<()> {
    let publicada = controle_contexto::unidade_html(&arvore(html))?;
    anyhow::ensure!(
        publicada.as_deref().is_none_or(|u| u == unidade),
        FalhaLeitura::UnidadeInesperada
    );
    Ok(())
}

fn ausencia_integral(html: &crate::tela_html::HtmlServido, numero: &str) -> anyhow::Result<()> {
    let lista = bloco::ler_lista(html, TipoBloco::Assinatura)?;
    anyhow::ensure!(
        bloco::escopo_lista_assinatura(html, true)
            && lista.lista.total_declarado == lista.lista.itens.len()
            && !lista.lista.itens.iter().any(|b| b.numero == numero),
        FalhaLeitura::NaoConfirmado
    );
    Ok(())
}

fn reler<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    unidade: &str,
    numero: &str,
) -> anyhow::Result<()> {
    let (_, aberta) = abertura.lista(TipoBloco::Assinatura, Some(unidade))?;
    let tela = aberta.tela;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    conferir_unidade(&tela.html, unidade)?;
    let lista = aberta.lista;
    anyhow::ensure!(
        !lista.lista.itens.iter().any(|b| b.numero == numero),
        FalhaLeitura::NaoConfirmado
    );
    // O GET padrão omite Concluído: nunca certifica exclusão por si só.
    let filtro = super::concluir::filtro::derivar_filtro(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        unidade,
    )?;
    let url_filtro = filtro.url().to_owned();
    let resposta = enviar_submissao_via(filtro, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    })?;
    let RespostaDoEnvio::Html(filtrada) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    let conferido =
        conferir_unidade(&filtrada, unidade).and_then(|()| ausencia_integral(&filtrada, numero));
    let _ = super::concluir::filtro::restaurar_se_real(
        abertura,
        &tela.instalacao,
        &url_filtro,
        &filtrada,
        unidade,
    );
    conferido
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<Recibo> {
    let sessao = abertura.sessao;
    oferta_lista::exigir_escrita_ou_sintetica(Escrita::BlocoExcluir, sessao.origem())?;
    let eh_sintetica = oferta_lista::eh_sintetica(sessao.origem());
    let (unidade, aberta) = abertura.lista(TipoBloco::Assinatura, esperada)?;
    let tela = aberta.tela;
    let cookie = sessao.cookie().valor()?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    conferir_unidade(&tela.html, &unidade)?;
    let lista = aberta.lista;
    let item = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == numero)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        item.estado == EstadoDoBloco::Gerado,
        FalhaLeitura::NaoConfirmado
    );
    let oferta = oferta_lista::extrair_oferta_na_linha(
        &tela.html,
        &lista,
        &tela.instalacao,
        &tela.url,
        numero,
        "acaoExcluir",
        AcaoDoSei::BlocoAssinaturaExcluirSintetico,
        AcaoDoSei::BlocoExcluir,
    )?;
    let submissao = derivacao::derivar(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        &unidade,
        numero,
        &oferta,
    )?;
    let detalhe = super::destinos::confirmacao::ler_detalhe(
        &tela.instalacao,
        &tela.url,
        &lista,
        numero,
        cookie,
        abertura.envio,
    )?;
    anyhow::ensure!(
        detalhe.total_declarado == 0 && detalhe.itens.is_empty(),
        FalhaLeitura::NaoConfirmado
    );
    if confirmar {
        let resposta =
            enviar_submissao_via(submissao, sessao.cookie(), |s, c| abertura.envio.post(s, c));
        let aceite = matches!(
            resposta,
            Ok(RespostaDoEnvio::Redirecionamento(r))
                if oferta_lista::location_lista_aceita(
                    r.localizacao(),
                    AcaoDoSei::BlocoAssinaturaExcluirSintetico,
                    AcaoDoSei::BlocoExcluir,
                    Some(numero),
                    eh_sintetica,
                )
        );
        reler(&mut abertura, &unidade, numero).map_err(|e| e.context(AVISO))?;
        anyhow::ensure!(
            aceite,
            anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO)
        );
    }
    Ok(Recibo {
        unidade,
        bloco: item.clone(),
        excluido: confirmar,
    })
}

pub(super) fn executar(cli: &Cli, numero: &str, confirmar: bool) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let indice = IndiceLocal::da_configuracao(&a);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        numero,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if recibo.excluido {
        println!(
            "IES: bloco {} excluído e conferido na unidade {} (bancada sintética).",
            recibo.bloco.numero, recibo.unidade
        );
    } else {
        println!(
            "IES: prévia de exclusão do bloco vazio {} na unidade {}. Nada alterado.",
            recibo.bloco.numero, recibo.unidade
        );
    }
    Ok(())
}
