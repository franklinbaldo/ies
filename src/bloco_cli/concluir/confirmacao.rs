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
    let instalacao = crate::instalacao::Instalacao::interpretar(sessao.origem())
        .ok_or_else(|| anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO))?;
    let sintetico = super::super::acao_inline::sintetico(&instalacao);
    anyhow::ensure!(
        matches!(
            antes.estado,
            EstadoDoBloco::Gerado | EstadoDoBloco::Retornado
        ),
        FalhaLeitura::NaoConfirmado
    );
    let url_envio = submissao.url().to_owned();
    let resposta =
        enviar_submissao_via(submissao, sessao.cookie(), |s, c| abertura.envio.post(s, c))
            .map_err(|e| anyhow::Error::new(e).context(AVISO))?;
    let RespostaDoEnvio::Redirecionamento(r) = resposta else {
        return Err(anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO));
    };
    let aceito = if sintetico {
        antes.tipo == TipoBloco::Assinatura && {
            let esperado = format!(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
                AcaoDoSei::BlocoAssinaturaConcluirSintetico.como_na_url()
            );
            r.localizacao() == Some(esperado.as_str())
        }
    } else {
        super::super::acao_inline::aceite_lista_tipado(
            r.localizacao(),
            &url_envio,
            &instalacao,
            AcaoDoSei::BlocoConcluir,
            antes.tipo,
        )
    };
    if !aceito {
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
    let (atual, aberta) = abertura.lista(antes.tipo, Some(unidade))?;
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
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let filtro = super::filtro::derivar_filtro_tipado(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        antes.tipo,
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
    let lista = bloco::ler_lista(&filtrada, antes.tipo).map_err(FalhaLeitura::from)?;
    super::recibo::conferir(
        antes,
        unidade,
        &atual,
        &lista,
        &tela.instalacao,
        &url_filtro,
    )?;
    if !super::super::acao_inline::sintetico(&tela.instalacao)
        && let Ok(restaurar) = super::filtro::derivar_restauracao_padrao_tipada(
            &tela.instalacao,
            &TelaServida {
                url: &url_filtro,
                html: &filtrada,
                codificacao,
            },
            antes.tipo,
            unidade,
        )
    {
        let _ = enviar_submissao_via(restaurar, abertura.sessao.cookie(), |s, c| {
            abertura.envio.post(s, c)
        });
    }
    Ok(())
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
