//! Conclusão individual de bloco de assinatura, exclusivamente na bancada.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, ListaComLinks, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::TelaServida;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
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

fn validar_item_concluir(
    lido: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> Result<(BlocoLido, String), ErroConclusao> {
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
    let href = lido.href_do_bloco(numero).map_err(FalhaLeitura::from)?;
    bloco::resolver_link(
        instalacao,
        url,
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(numero),
    )
    .map_err(FalhaLeitura::from)?;
    Ok((item.clone(), href.to_owned()))
}

fn projetar(
    html: &HtmlServido,
    lido: &ListaComLinks,
    instalacao: &Instalacao,
    url: &str,
    numero: &str,
) -> Result<(BlocoLido, String), ErroConclusao> {
    let (item, href) = validar_item_concluir(lido, instalacao, url, numero)?;
    let dom = arvore(html);
    let tabela = dom
        .com_id("tblBlocos")
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    let mut linhas = tabela.elementos("tr").filter(|linha| {
        linha
            .elementos("a")
            .any(|a| a.atributo("href") == Some(href.as_str()))
    });
    let linha = linhas
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    if linhas.next().is_some() {
        return Err(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua);
    }
    let esperado = format!("acaoConcluir('{numero}');");
    let mut ofertas = linha.elementos("a").filter(|a| {
        a.atributo("onclick")
            .is_some_and(|v| v.contains("acaoConcluir"))
    });
    let oferta = ofertas
        .next()
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    if oferta.atributo("onclick") != Some(esperado.as_str()) || ofertas.next().is_some() {
        return Err(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua);
    }
    let action = oferta
        .atributo("href")
        .ok_or(ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
    bloco::resolver_link(
        instalacao,
        url,
        action,
        AcaoDoSei::BlocoAssinaturaConcluirSintetico,
        None,
    )
    .map_err(FalhaLeitura::from)?;
    Ok((item, action.to_owned()))
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    unidade_esperada: Option<&str>,
    tipo: TipoBloco,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<Previa> {
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoConcluir,
            abertura.sessao.origem(),
        )?;
    }
    let (unidade, aberta) = abertura.lista(tipo, unidade_esperada)?;
    let tela = aberta.tela;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let (mut bloco, submissao) = if super::acao_inline::sintetico(&tela.instalacao) {
        anyhow::ensure!(
            tipo == TipoBloco::Assinatura,
            ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua
        );
        let (bloco, action) = projetar(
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
            &action,
        )?;
        (bloco, submissao)
    } else {
        let (bloco, _) = validar_item_concluir(&aberta.lista, &tela.instalacao, &tela.url, numero)?;
        let submissao = super::acao_inline::derivar(
            &tela.instalacao,
            &tela.html,
            &tela.mime,
            &tela.url,
            &unidade,
            numero,
            AcaoDoSei::BlocoConcluir,
        )
        .map_err(|_| ErroConclusao::OfertaDeConclusaoAusenteOuAmbigua)?;
        (bloco, submissao)
    };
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

pub(super) fn executar(
    cli: &Cli,
    tipo: TipoBloco,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        tipo,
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
