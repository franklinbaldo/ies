use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso,
    abrir_documento_na_arvore, reler_documento_com_unidade, reler_documento_publicado,
    reler_html_do_documento_publicado_com_unidade,
};
use crate::tela_html::{HtmlServido, arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde::Serialize;

mod agendamento;
pub(crate) use agendamento::data_da_publicacao;
mod cancelamento;
pub(crate) use cancelamento::id_da_publicacao;
mod reuso;

#[derive(Serialize)]
struct Publicacao {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    tipo: String,
    veiculo: String,
    data: String,
    motivo: String,
    imprensa_nacional: String,
    resumo: String,
}

fn reler_arvore<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    aberto: &DocumentoNaArvoreAberto,
) -> anyhow::Result<HtmlServido> {
    if let Some(html) =
        reler_html_do_documento_publicado_com_unidade(sessao, pedido, indice, rede, aberto)?
    {
        return Ok(html);
    }
    if let Some(depois) = reler_documento_publicado(sessao, pedido, indice, rede, aberto)? {
        return Ok(depois.html);
    }
    let depois = reler_documento_com_unidade(sessao, pedido, indice, rede, aberto)?;
    ensure!(
        depois.id_documento == aberto.id_documento
            && depois.processo.id == aberto.processo.id
            && depois.unidade == aberto.unidade,
        "Documento, processo ou unidade divergente na releitura"
    );
    Ok(depois.html)
}

fn conferir_url(
    instalacao: &Instalacao,
    url: &str,
    documento: &str,
    processo: &str,
) -> anyhow::Result<String> {
    let acao = AcaoDoSei::PublicacaoListar;
    conferir_endereco_relativo_por(instalacao, url, acao, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        url,
        acao,
        "id_documento",
        documento,
    )?)
}

pub(crate) fn link(
    instalacao: &Instalacao,
    html: &str,
    documento: &str,
    processo: &str,
) -> anyhow::Result<String> {
    let barra = barra_do_no(html, documento)?.context("BarraDoDocumentoAusente")?;
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| {
            href.strip_prefix("controlador.php?")
                .and_then(|q| ConsultaDoControlador::ler(q).ok())
                .is_some_and(|q| q.acao() == Ok(AcaoDoSei::PublicacaoListar.como_na_url()))
        });
    let href = links.next().context("ListaDePublicacoesNaoOferecida")?;
    ensure!(links.next().is_none(), "ListaDePublicacoesAmbigua");
    conferir_url(instalacao, href, documento, processo)
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    alvo: (&str, &str),
    numero: &str,
) -> anyhow::Result<Vec<Publicacao>> {
    ler_com_escopo(instalacao, html, alvo, numero, None)
}

fn ler_com_escopo(
    instalacao: &Instalacao,
    html: &HtmlServido,
    (documento, processo): (&str, &str),
    numero: &str,
    oferta: Option<&str>,
) -> anyhow::Result<Vec<Publicacao>> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmPublicacaoLista");
    let form = forms.next().context("FormularioDePublicacoesAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDePublicacoesInvalido"
    );
    let action = form
        .atributo("action")
        .context("AcaoDePublicacoesAusente")?;
    conferir_url(instalacao, action, documento, processo)?;
    if let Some(oferta) = oferta {
        for campo in ["infra_sistema", "infra_unidade_atual"] {
            let valor = id_decimal(oferta, campo)?;
            ensure!(
                id_decimal(action, campo) == Ok(valor),
                "Escopo de publicações divergente no formulário"
            );
        }
    }
    let mut totais = form.com_id("hdnInfraNroItens");
    let total: usize = totais
        .next()
        .and_then(|n| n.atributo("value"))
        .context("TotalDePublicacoesAusente")?
        .parse()?;
    ensure!(totais.next().is_none(), "TotalDePublicacoesAmbiguo");
    let mut tabelas = form
        .elementos("table")
        .filter(|t| t.atributo("summary") == Some("Tabela de Publicações."));
    let tabela = tabelas.next().context("TabelaDePublicacoesAusente")?;
    ensure!(tabelas.next().is_none(), "TabelaDePublicacoesAmbigua");
    let caption = tabela
        .elementos("caption")
        .next()
        .context("LegendaDePublicacoesAusente")?;
    let registros = if total == 1 { "registro" } else { "registros" };
    ensure!(
        caption.texto().trim() == format!("Lista de Publicações ({total} {registros}):"),
        "TotalDePublicacoesDivergente"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("CabecalhoDePublicacoesAusente")?;
    let colunas: Vec<_> = cabecalho
        .elementos("th")
        .map(|no| no.texto().trim().to_owned())
        .collect();
    ensure!(
        colunas
            == [
                "",
                "Documento",
                "Tipo",
                "Veículo",
                "Data",
                "Motivo",
                "Imprensa Nacional",
                "Resumo",
                "Ações"
            ],
        "ColunasDePublicacoesInvalidas"
    );
    let mut publicacoes = Vec::new();
    for linha in linhas {
        let celulas_no: Vec<_> = linha.elementos("td").collect();
        let celulas: Vec<_> = celulas_no
            .iter()
            .map(|no| no.texto().trim().to_owned())
            .collect();
        let [
            _,
            doc,
            tipo,
            veiculo,
            data,
            motivo,
            imprensa_nacional,
            resumo,
            _,
        ] = celulas.as_slice()
        else {
            anyhow::bail!("LinhaDePublicacaoInvalida");
        };
        ensure!(doc == numero, "DocumentoDaPublicacaoDivergente");
        let id = celulas_no[0]
            .elementos("input")
            .find(|no| no.atributo("type") == Some("checkbox"))
            .and_then(|no| no.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .map(str::to_owned);
        publicacoes.push(Publicacao {
            id,
            tipo: tipo.clone(),
            veiculo: veiculo.clone(),
            data: data.clone(),
            motivo: motivo.clone(),
            imprensa_nacional: imprensa_nacional.clone(),
            resumo: resumo.clone(),
        });
    }
    ensure!(publicacoes.len() == total, "TotalDePublicacoesDivergente");
    Ok(publicacoes)
}

pub(crate) fn tentar_agendar(cli: &Cli) -> Option<anyhow::Result<()>> {
    agendamento::tentar_agendar(cli)
}

pub(crate) fn tentar_cancelar(cli: &Cli) -> Option<anyhow::Result<()>> {
    cancelamento::tentar_cancelar(cli)
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::ListarPublicacoes { numero }),
        processo,
        ..
    }) = &cli.command
    else {
        return cancelamento::tentar_cancelar(cli).or_else(|| agendamento::tentar_agendar(cli));
    };
    Some(com_sessao(cli, |sessao, indice| {
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        if let Some(oferta) = reuso::buscar(&instalacao, sessao, &pedido, indice) {
            match obter_tela(&mut rede, &oferta.cookie, &oferta.url) {
                Ok((html, _)) => match ler_com_escopo(
                    &instalacao,
                    &html,
                    (&oferta.documento, &oferta.processo),
                    &oferta.numero,
                    Some(&oferta.url),
                ) {
                    Ok(publicacoes) => {
                        imprimir(
                            cli,
                            indice,
                            &oferta.numero,
                            &oferta.nup,
                            &publicacoes,
                            rede.feitas(),
                        );
                        return Ok(());
                    }
                    Err(_) => reuso::esquecer(indice, &instalacao, &oferta),
                },
                Err(FalhaDaTela::Transporte(erro))
                    if erro
                        .status_http()
                        .is_some_and(|status| matches!(status.status, 400 | 404 | 410)) =>
                {
                    reuso::esquecer(indice, &instalacao, &oferta);
                }
                Err(FalhaDaTela::Transporte(erro)) => return Err(anyhow::Error::new(erro)),
                Err(FalhaDaTela::SessaoEncerrada(erro)) => {
                    return Err(anyhow::Error::new(erro));
                }
                Err(FalhaDaTela::Redirecionada) => {
                    return Err(anyhow::anyhow!("ListaDePublicacoesRedirecionada"));
                }
            }
        }
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        let url = link(
            &instalacao,
            &aberto.html,
            &aberto.id_documento,
            &aberto.processo.id,
        )?;
        let (html, _) =
            obter_tela(&mut rede, &aberto.cookie, &url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
                FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
                FalhaDaTela::Redirecionada => anyhow::anyhow!("ListaDePublicacoesRedirecionada"),
            })?;
        let publicacoes = ler(
            &instalacao,
            &html,
            (&aberto.id_documento, &aberto.processo.id),
            &aberto.numero,
        )?;
        reuso::guardar(
            &instalacao,
            sessao,
            &aberto.cookie,
            indice,
            &aberto.id_documento,
            &url,
        );
        imprimir(
            cli,
            indice,
            &aberto.numero,
            &aberto.processo.nup,
            &publicacoes,
            rede.feitas(),
        );
        Ok(())
    }))
}

fn imprimir(
    cli: &Cli,
    indice: &IndiceLocal,
    numero: &str,
    processo: &str,
    publicacoes: &[Publicacao],
    requisicoes: u8,
) {
    if cli.json {
        let mut valor = serde_json::json!({
            "numero": numero, "processo": processo,
            "publicacoes": publicacoes, "total": publicacoes.len(), "requisicoes": requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else {
        println!("{} publicações do documento {}:", publicacoes.len(), numero);
        for p in publicacoes {
            println!(
                "{}  {}  {}  {}  {}",
                p.data, p.tipo, p.veiculo, p.motivo, p.resumo
            );
        }
    }
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ler_extrai_id_da_checkbox_quando_publicado() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let html = HtmlServido::de_teste(&format!(
            r#"<html><form id="frmPublicacaoLista" action="controlador.php?acao=publicacao_listar&id_procedimento=10&id_documento=20&infra_hash={hash}"><input type="hidden" id="hdnInfraNroItens" name="hdnInfraNroItens" value="1"><table summary="Tabela de Publicações."><caption>Lista de Publicações (1 registro):</caption><tr><th></th><th>Documento</th><th>Tipo</th><th>Veículo</th><th>Data</th><th>Motivo</th><th>Imprensa Nacional</th><th>Resumo</th><th>Ações</th></tr><tr><td><input type="checkbox" value="42"></td><td>0001234</td><td>Portaria 1</td><td>Boletim</td><td>14/12/2026</td><td>Publicação</td><td></td><td>Resumo teste</td><td></td></tr></table></form></html>"#
        ));
        let itens = ler(&instalacao, &html, ("20", "10"), "0001234").unwrap();
        assert_eq!(itens.len(), 1);
        assert_eq!(itens[0].id.as_deref(), Some("42"));
    }
}
