//! Conclusão individual de bloco de assinatura, exclusivamente na bancada.
use super::oferta_lista::{self, OfertaLista};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, ListaComLinks, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::TelaServida;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::origem_de_treinamento::Escrita;
use crate::tela_html::HtmlServido;
use crate::{Cli, configuracao};

mod confirmacao;
mod derivacao;
pub(super) mod filtro;
mod recibo;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroConclusao {
    Leitura(#[from] FalhaLeitura),
    EstadoNaoGerado,
    OfertaDeConclusaoAusenteOuAmbigua,
}

#[derive(serde::Serialize)]
struct Previa {
    unidade: String,
    bloco: BlocoLido,
    alterado: bool,
}

fn projetar(
    html: &HtmlServido,
    lido: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> Result<(BlocoLido, OfertaLista), ErroConclusao> {
    let item = lido
        .lista
        .itens
        .iter()
        .find(|item| item.numero == numero)
        .ok_or(FalhaLeitura::from(
            bloco::ErroBloco::BlocoNaoEncontradoNaPagina,
        ))?;
    if !matches!(
        item.estado,
        EstadoDoBloco::Gerado | EstadoDoBloco::Retornado
    ) {
        return Err(ErroConclusao::EstadoNaoGerado);
    }
    let oferta = oferta_lista::extrair_oferta_na_linha(
        html,
        lido,
        instalacao,
        url,
        numero,
        "acaoConcluir",
        AcaoDoSei::BlocoAssinaturaConcluirSintetico,
        AcaoDoSei::BlocoConcluir,
    )
    .map_err(|_| ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    Ok((item.clone(), oferta))
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<Previa> {
    oferta_lista::exigir_escrita_ou_sintetica(Escrita::BlocoConcluir, abertura.sessao.origem())?;
    let (unidade, aberta) = abertura.lista(TipoBloco::Assinatura, unidade_esperada)?;
    let tela = aberta.tela;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let (mut bloco, oferta) = projetar(
        &tela.html,
        &aberta.lista,
        &tela.instalacao,
        &tela.url,
        numero,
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
    if confirmar {
        confirmacao::executar(abertura, &unidade, &bloco, submissao)?;
        bloco.estado = EstadoDoBloco::Concluido;
    }
    Ok(Previa {
        unidade,
        bloco,
        alterado: confirmar,
    })
}

pub(super) fn executar(cli: &Cli, numero: &str, confirmar: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        numero,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&previa)?);
    } else if previa.alterado {
        println!(
            "IES: bloco {} concluído na unidade {}.",
            previa.bloco.numero, previa.unidade
        );
    } else {
        println!(
            "IES: prévia de conclusão do bloco {} na unidade {}. Nada alterado.",
            previa.bloco.numero, previa.unidade
        );
    }
    Ok(())
}
