//! R496 #876: consumidor de confirmação/releitura de conclusão de assinatura.
//! Base #958@51a7a9ba, compor após squash. Bancada sintética, não replay.
//! Destino do POST derivado de oferta individual; R486 deriva, R485 confere.
//! Módulo sugerido: src/bloco_cli/concluir/confirmacao.rs, irmãos filtro e recibo.
use super::super::{EnvioDoControle, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::formulario_web::{
    RespostaDoEnvio, SubmissaoDerivada, TelaServida, enviar_submissao_via,
};
use crate::{controle_contexto, controle_reconhecido, transporte};

const AVISO: &str =
    "Conclusão não confirmada; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

/// Consumir uma única submissão. A recusa do SEI ou a perda de resposta
/// não autoriza nova tentativa. A resposta da mutação nunca é o recibo.
pub(super) fn executar<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    antes: &BlocoLido,
    submissao: SubmissaoDerivada,
    envio: &mut V,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        sessao.origem() == "https://sei.test/sei"
            && antes.tipo == TipoBloco::Assinatura
            && matches!(
                antes.estado,
                EstadoDoBloco::Gerado | EstadoDoBloco::Retornado
            ),
        FalhaLeitura::NaoConfirmado
    );
    let resposta = enviar_submissao_via(submissao, sessao.cookie(), |s, c| envio.post(s, c))
        .map_err(|e| anyhow::Error::new(e).context(AVISO))?;
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
    };
    let esperado = format!(
        "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
        AcaoDoSei::BlocoAssinaturaConcluirSintetico.como_na_url()
    );
    if r.localizacao() != Some(esperado.as_str()) {
        return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
    }
    reler(sessao, unidade, antes, envio).map_err(|e| e.context(AVISO))
}

/// GET fresco do Controle e lista, não segue Location. Se alvo não está
/// visível, abre o filtro apenas no perfil padrão. Não restaura nem
/// exige que outros blocos fiquem imutáveis no recibo de produção.
fn reler<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    antes: &BlocoLido,
    envio: &mut V,
) -> anyhow::Result<()> {
    let controle = super::super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let atual =
        controle_reconhecido::unidade_do_controle(&controle.html).map_err(FalhaLeitura::from)?;
    anyhow::ensure!(atual == unidade, FalhaLeitura::UnidadeInesperada);
    let url = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )
    .map_err(FalhaLeitura::from)?;
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime);
    let html = transporte::decodificar_resposta(resposta)?;
    conferir_unidade_publicada(&html, unidade)?;
    let lista = bloco::ler_lista(&html, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    if lista.lista.itens.iter().any(|b| b.numero == antes.numero) {
        // Alvo presente, mas estado/descrição/href divergentes: recusar,
        // não procurar outra tela para mascarar evidência contraditória.
        return super::recibo::conferir(antes, unidade, &atual, &lista, &controle.instalacao, &url);
    }
    let filtro = super::filtro::derivar_filtro(
        &controle.instalacao,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao: codificacao.ok_or(FalhaLeitura::NaoConfirmado)?,
        },
        unidade,
    )?;
    let url_filtro = filtro.url().to_owned();
    let resposta = enviar_submissao_via(filtro, sessao.cookie(), |s, c| envio.post(s, c))?;
    // Rota de listagem lê SQLite novamente e retorna HTML 200. Não
    // substituir essa foto pelo corpo da mutação nem por GET padrão.
    let RespostaDoEnvio::Html(filtrada) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    conferir_unidade_publicada(&filtrada, unidade)?;
    let lista = bloco::ler_lista(&filtrada, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    super::recibo::conferir(
        antes,
        unidade,
        &atual,
        &lista,
        &controle.instalacao,
        &url_filtro,
    )
}

fn conferir_unidade_publicada(
    html: &crate::tela_html::HtmlServido,
    esperada: &str,
) -> anyhow::Result<()> {
    // A janela de lista pode não publicar barra; o Controle fresco
    // já vinculou a sessão. Se publicar unidade, ela precisa concordar.
    let dom = crate::tela_html::arvore(html);
    let publicada = controle_contexto::unidade_html(&dom).map_err(FalhaLeitura::from)?;
    anyhow::ensure!(
        publicada.as_deref().is_none_or(|u| u == esperada),
        FalhaLeitura::UnidadeInesperada
    );
    Ok(())
}
