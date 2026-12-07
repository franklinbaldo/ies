use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::menciona_acao;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore};
use crate::tela_html::{Documento as Dom, Elemento, HtmlServido, arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;

mod cancelamento;
pub(crate) use cancelamento::tentar_cancelar;

pub(crate) mod liberacao;
mod liberacao_oferta;

const ACAO: AcaoDoSei = AcaoDoSei::AssinaturaExternaGerenciar;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Liberacao {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    usuario: String,
    unidade: String,
    liberacao: String,
    validade: String,
    visualizacao: String,
    utilizacao: String,
    cancelamento: String,
}

fn conferir_url(
    instalacao: &Instalacao,
    url: &str,
    identidade: (&str, &str),
) -> anyhow::Result<String> {
    let (documento, processo) = identidade;
    conferir_endereco_relativo_por(instalacao, url, ACAO, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        url,
        ACAO,
        "id_documento",
        documento,
    )?)
}

fn link(instalacao: &Instalacao, html: &str, identidade: (&str, &str)) -> anyhow::Result<String> {
    let barra = barra_do_no(html, identidade.0)?.context("BarraDoDocumentoAusente")?;
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = links.next().context("AssinaturasExternasNaoOferecidas")?;
    ensure!(links.next().is_none(), "LinkDeAssinaturasExternasAmbiguo");
    conferir_url(instalacao, href, identidade)
}

fn linhas_publicadas<'d>(
    instalacao: &Instalacao,
    dom: &'d Dom,
    identidade: (&str, &str),
) -> anyhow::Result<Vec<Elemento<'d>>> {
    let mut forms = dom.com_id("frmGerenciarAssinaturaExterna");
    let form = forms
        .next()
        .context("FormularioDeAssinaturasExternasAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDeAssinaturasExternasInvalido"
    );
    conferir_url(
        instalacao,
        form.atributo("action")
            .context("AcaoDeAssinaturasExternasAusente")?,
        identidade,
    )?;
    let mut totais = form.com_id("hdnInfraNroItens");
    let total: usize = totais
        .next()
        .and_then(|no| no.atributo("value"))
        .context("TotalDeAssinaturasExternasNaoPublicado")?
        .parse()?;
    ensure!(totais.next().is_none(), "TotalDeAssinaturasExternasAmbiguo");
    let palavra = if total == 1 { "registro" } else { "registros" };
    let legenda = format!("Lista de Liberações de Assinatura Externa ({total} {palavra}):");
    let mut tabelas = form.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|no| no.texto().trim() == legenda)
    });
    let tabela = tabelas
        .next()
        .context("TabelaDeAssinaturasExternasAusenteOuParcial")?;
    ensure!(
        tabelas.next().is_none(),
        "TabelaDeAssinaturasExternasAmbigua"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas
        .next()
        .context("CabecalhoDeAssinaturasExternasAusente")?;
    let colunas: Vec<_> = cabecalho
        .elementos("th")
        .map(|no| no.texto().trim().to_owned())
        .collect();
    ensure!(
        colunas
            == [
                "",
                "Usuário",
                "Unidade",
                "Liberação",
                "Validade",
                "Visualização",
                "Utilização",
                "Cancelamento",
                "Ações"
            ],
        "ColunasDeAssinaturasExternasInvalidas"
    );
    let linhas: Vec<_> = linhas.collect();
    ensure!(
        linhas.len() == total,
        "TotalDeAssinaturasExternasDivergente"
    );
    Ok(linhas)
}

fn id_da_linha(celula: Elemento<'_>) -> anyhow::Result<Option<&str>> {
    let mut ancoras = celula.elementos("a").filter_map(|no| {
        let id = no.atributo("name")?.strip_prefix("ID-")?;
        (no.atributo("id")?.strip_prefix("lnkInfraID-")? == id).then_some(id)
    });
    let id = ancoras.next();
    ensure!(
        ancoras.next().is_none(),
        "AncorasDeAssinaturaExternaAmbiguas"
    );
    if let Some(id) = id {
        ensure!(id_decimal(id), "IdDeAssinaturaExternaInvalido");
    }
    Ok(id)
}

fn id_decimal(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
) -> anyhow::Result<Vec<Liberacao>> {
    let dom = arvore(html);
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in linhas_publicadas(instalacao, &dom, identidade)? {
        let celulas: Vec<_> = linha.elementos("td").collect();
        let textos: Vec<_> = celulas
            .iter()
            .map(|no| no.texto().trim().to_owned())
            .collect();
        let [
            _,
            usuario,
            unidade,
            liberacao,
            validade,
            visualizacao,
            utilizacao,
            cancelamento,
            _,
        ] = textos.as_slice()
        else {
            anyhow::bail!("LinhaDeAssinaturaExternaInvalida");
        };
        let id = id_da_linha(celulas[0])?;
        ensure!(
            id.is_none_or(|id| ids.insert(id)),
            "IdDeAssinaturaExternaRepetido"
        );
        itens.push(Liberacao {
            id: id.map(str::to_owned),
            usuario: usuario.clone(),
            unidade: unidade.clone(),
            liberacao: liberacao.clone(),
            validade: validade.clone(),
            visualizacao: visualizacao.clone(),
            utilizacao: utilizacao.clone(),
            cancelamento: cancelamento.clone(),
        });
    }
    Ok(itens)
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::AssinaturasExternas { numero }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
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
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        let identidade = (aberto.id_documento.as_str(), aberto.processo.id.as_str());
        let url = link(&instalacao, &aberto.html, identidade)?;
        let (html, _) =
            obter_tela(&mut rede, &aberto.cookie, &url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
                FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
                FalhaDaTela::Redirecionada => {
                    anyhow::anyhow!("ListaDeAssinaturasExternasRedirecionada")
                }
            })?;
        let itens = ler(&instalacao, &html, identidade)?;
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": aberto.numero, "processo": aberto.processo.nup, "liberacoes": itens,
                "total": itens.len(), "requisicoes": rede.feitas(), "origem": "web",
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{} liberações de assinatura externa do documento {}",
                itens.len(),
                aberto.numero
            );
            for item in &itens {
                if let Some(id) = &item.id {
                    print!("{id} | ");
                }
                println!(
                    "{} | {} | {} | {} | {} | {} | {}",
                    item.usuario,
                    item.unidade,
                    item.liberacao,
                    item.validade,
                    item.visualizacao,
                    item.utilizacao,
                    item.cancelamento
                );
            }
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod replay_liberacao;
