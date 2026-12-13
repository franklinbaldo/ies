//! Exclusão singular de bloco de assinatura vazio, exclusivamente na bancada.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, BlocoLido, TipoBloco};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::indice_local::IndiceLocal;
use crate::tela_html::arvore;
use crate::{Cli, configuracao, controle_contexto};

mod derivacao;

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaExcluirSintetico;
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

fn ausencia_integral(
    html: &crate::tela_html::HtmlServido,
    tipo: TipoBloco,
    numero: &str,
    exigir_nao_paginada: bool,
) -> anyhow::Result<()> {
    let lista = bloco::ler_lista(html, tipo)?;
    let pagina_unica =
        !exigir_nao_paginada || lista.lista.total_declarado == lista.lista.itens.len();
    anyhow::ensure!(
        bloco::escopo_lista_assinatura(html, true)
            && pagina_unica
            && !lista.lista.itens.iter().any(|b| b.numero == numero),
        FalhaLeitura::NaoConfirmado
    );
    Ok(())
}

fn reler<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    tipo: TipoBloco,
    unidade: &str,
    numero: &str,
) -> anyhow::Result<()> {
    let (_, aberta) = abertura.lista(tipo, Some(unidade))?;
    let tela = aberta.tela;
    let sintetico = super::acao_inline::sintetico(&tela.instalacao);
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    conferir_unidade(&tela.html, unidade)?;
    let lista = aberta.lista;
    anyhow::ensure!(
        !lista.lista.itens.iter().any(|b| b.numero == numero),
        FalhaLeitura::NaoConfirmado
    );
    if !sintetico && bloco::escopo_lista_assinatura(&tela.html, true) {
        return ausencia_integral(&tela.html, tipo, numero, false);
    }
    // O GET padrão omite Concluído: nunca certifica exclusão por si só.
    let filtro = super::concluir::filtro::derivar_filtro_tipado(
        &tela.instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        tipo,
        unidade,
    )?;
    let url_filtro = filtro.url().to_owned();
    let resposta = enviar_submissao_via(filtro, abertura.sessao.cookie(), |s, c| {
        abertura.envio.post(s, c)
    })?;
    let RespostaDoEnvio::Html(filtrada) = resposta else {
        return Err(FalhaLeitura::NaoConfirmado.into());
    };
    conferir_unidade(&filtrada, unidade)?;
    ausencia_integral(&filtrada, tipo, numero, sintetico)?;
    if !sintetico
        && let Ok(restaurar) = super::concluir::filtro::derivar_restauracao_padrao_tipada(
            &tela.instalacao,
            &TelaServida {
                url: &url_filtro,
                html: &filtrada,
                codificacao,
            },
            tipo,
            unidade,
        )
    {
        let _ = enviar_submissao_via(restaurar, abertura.sessao.cookie(), |s, c| {
            abertura.envio.post(s, c)
        });
    }
    Ok(())
}

fn executar_via<V: EnvioDoControle>(
    mut abertura: Abertura<'_, '_, V>,
    esperada: Option<&str>,
    tipo: TipoBloco,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<Recibo> {
    let sessao = abertura.sessao;
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::BlocoExcluir,
            sessao.origem(),
        )?;
    }
    let (unidade, aberta) = abertura.lista(tipo, esperada)?;
    let tela = aberta.tela;
    let sintetico = super::acao_inline::sintetico(&tela.instalacao);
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
    let submissao = if sintetico {
        anyhow::ensure!(tipo == TipoBloco::Assinatura, FalhaLeitura::NaoConfirmado);
        let href = lista.href_do_bloco(numero)?;
        let dom = arvore(&tela.html);
        let tabela = dom
            .com_id("tblBlocos")
            .next()
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        let mut linhas = tabela.elementos("tr").filter(|linha| {
            linha
                .elementos("a")
                .any(|a| a.atributo("href") == Some(href))
        });
        let linha = linhas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(linhas.next().is_none(), FalhaLeitura::NaoConfirmado);
        let mut ofertas = linha.elementos("a").filter(|a| {
            a.atributo("onclick")
                .is_some_and(|v| v.contains("acaoExcluir"))
        });
        let oferta = ofertas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        let esperado = format!("acaoExcluir('{numero}');");
        anyhow::ensure!(
            oferta.atributo("onclick") == Some(esperado.as_str()) && ofertas.next().is_none(),
            FalhaLeitura::NaoConfirmado
        );
        let action = oferta.atributo("href").ok_or(FalhaLeitura::NaoConfirmado)?;
        bloco::resolver_link(&tela.instalacao, &tela.url, action, ACAO, None)?;
        derivacao::derivar(
            &tela.instalacao,
            &TelaServida {
                url: &tela.url,
                html: &tela.html,
                codificacao,
            },
            &unidade,
            numero,
            action,
        )?
    } else {
        super::acao_inline::derivar(
            &tela.instalacao,
            &tela.html,
            &tela.mime,
            &tela.url,
            &unidade,
            numero,
            AcaoDoSei::BlocoExcluir,
        )?
    };
    let detalhe = super::destinos::confirmacao::ler_detalhe_tipado(
        &tela.instalacao,
        &tela.url,
        &lista,
        numero,
        tipo,
        cookie,
        abertura.envio,
    )?;
    anyhow::ensure!(
        detalhe.total_declarado == 0 && detalhe.itens.is_empty(),
        FalhaLeitura::NaoConfirmado
    );
    if confirmar {
        let url_envio = submissao.url().to_owned();
        let resposta =
            enviar_submissao_via(submissao, sessao.cookie(), |s, c| abertura.envio.post(s, c));
        let aceite = matches!(
            resposta,
            Ok(RespostaDoEnvio::Redirecionamento(r))
                if if sintetico {
                    tipo == TipoBloco::Assinatura
                        && r.localizacao() == Some("controlador.php?acao=bloco_assinatura_listar&acao_origem=bloco_assinatura_excluir_sintetico")
                } else {
                    super::acao_inline::aceite_lista_tipado(
                        r.localizacao(),
                        &url_envio,
                        &tela.instalacao,
                        AcaoDoSei::BlocoExcluir,
                        tipo,
                    )
                }
        );
        reler(&mut abertura, tipo, &unidade, numero).map_err(|e| e.context(AVISO))?;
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

pub(super) fn executar(
    cli: &Cli,
    tipo: TipoBloco,
    numero: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let indice = IndiceLocal::da_configuracao(&a);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        Abertura::nova(&sessao, &colheita, &mut EnvioHttps),
        cli.unidade.as_deref(),
        tipo,
        numero,
        confirmar,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if recibo.excluido {
        println!(
            "IES: bloco {} excluído e conferido na unidade {}.",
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
