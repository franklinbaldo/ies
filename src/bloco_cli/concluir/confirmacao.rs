//! R496 #876: consumidor de confirmação/releitura de conclusão de assinatura.
//! Base #958@51a7a9ba, compor após squash. Bancada sintética, não replay.
//! Destino do POST derivado de oferta individual; R486 deriva, R485 confere.
//! Módulo sugerido: src/bloco_cli/concluir/confirmacao.rs, irmãos filtro e recibo.
use super::super::{EnvioDoControle, FalhaLeitura, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::controle_contexto;
use crate::formulario_web::{
    RespostaDoEnvio, SubmissaoDerivada, TelaServida, enviar_submissao_via,
};

const AVISO: &str =
    "Conclusão não confirmada; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

/// Consumir uma única submissão. A recusa do SEI ou a perda de resposta
/// não autoriza nova tentativa. A resposta da mutação nunca é o recibo.
pub(super) fn executar<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade: &str,
    antes: &BlocoLido,
    submissao: SubmissaoDerivada,
) -> anyhow::Result<()> {
    let sessao = abertura.sessao;
    let eh_sintetica = super::oferta_lista::eh_sintetica(sessao.origem());
    anyhow::ensure!(
        antes.tipo == TipoBloco::Assinatura
            && matches!(
                antes.estado,
                EstadoDoBloco::Gerado | EstadoDoBloco::Retornado
            ),
        FalhaLeitura::NaoConfirmado
    );
    let resposta =
        enviar_submissao_via(submissao, sessao.cookie(), |s, c| abertura.envio.post(s, c))
            .map_err(|e| anyhow::Error::new(e).context(AVISO))?;
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
    };
    if !super::oferta_lista::location_lista_aceita(
        r.localizacao(),
        AcaoDoSei::BlocoAssinaturaConcluirSintetico,
        AcaoDoSei::BlocoConcluir,
        Some(&antes.numero),
        eh_sintetica,
    ) {
        return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
    }
    reler(&mut abertura, unidade, antes).map_err(|e| e.context(AVISO))
}

/// Lê a lista publicada novamente. Se o alvo estiver oculto, consulta o
/// filtro no perfil padrão.
fn reler<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    unidade: &str,
    antes: &BlocoLido,
) -> anyhow::Result<()> {
    let (atual, aberta) = abertura.lista(TipoBloco::Assinatura, Some(unidade))?;
    let tela = aberta.tela;
    let lista = aberta.lista;
    conferir_unidade_publicada(&tela.html, unidade)?;
    if lista.lista.itens.iter().any(|b| b.numero == antes.numero) {
        // Alvo presente, mas estado/descrição/href divergentes: recusar,
        // não procurar outra tela para mascarar evidência contraditória.
        return super::recibo::conferir(
            antes,
            unidade,
            &atual,
            &lista,
            &tela.instalacao,
            &tela.url,
        );
    }
    let filtro = super::filtro::derivar_filtro(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
                .ok_or(FalhaLeitura::NaoConfirmado)?,
        },
        unidade,
    )?;
    let url_filtro = filtro.url().to_owned();
    let resposta = enviar_submissao_via(filtro, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    })?;
    // Rota de listagem lê SQLite novamente e retorna HTML 200. Não
    // substituir essa foto pelo corpo da mutação nem por GET padrão.
    let RespostaDoEnvio::Html(filtrada) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    conferir_unidade_publicada(&filtrada, unidade)?;
    let lista = bloco::ler_lista(&filtrada, TipoBloco::Assinatura).map_err(FalhaLeitura::from)?;
    let conferido = super::recibo::conferir(
        antes,
        unidade,
        &atual,
        &lista,
        &tela.instalacao,
        &url_filtro,
    );
    let _ = super::filtro::restaurar_se_real(
        abertura,
        &tela.instalacao,
        &url_filtro,
        &filtrada,
        unidade,
    );
    conferido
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
