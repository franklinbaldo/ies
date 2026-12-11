//! Caso de uso da caixa: verifica cobertura antes de publicar ou exportar dados.
//! `ies unidade listar-processos` lê a visão detalhada do Controle.
use crate::caixa_detalhada::LeituraDetalhada;
use crate::colheita_do_controle::{Colheita, EnvioColhendo};
use crate::indice_local::{self, IndiceLocal};
use crate::relogin_cli::{self, NotaDoRelogin};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{self, AlcanceDaDetalhada, ErroVisaoDoControle, TelaAtual};
use crate::{arquivo_caixa, configuracao, dominio, saida};
use serde_json::json;
use std::path::Path;

pub(super) fn listar_processos_da_unidade(
    unidade: Option<&str>,
    json_mode: bool,
    destino: Option<&Path>,
    alcance: AlcanceDaDetalhada,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    // Cada tentativa relê a sessão num retrato coerente (#222) e colhe na
    // geração dele.
    let (leitura, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        ErroVisaoDoControle::sessao_encerrada,
        || ler_caixa_detalhada(&arquivos, &indice, unidade, alcance, None),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => Some(
                ler_caixa_detalhada(&arquivos, &indice, unidade, alcance, Some(&controle)),
            ),
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let rodape = (nota.as_ref(), &indice);
    mostrar_caixa_detalhada(&leitura, "web", json_mode, destino, rodape)?;
    Ok(())
}

fn ler_caixa_detalhada(
    arquivos: &crate::configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    alcance: AlcanceDaDetalhada,
    controle_login: Option<&crate::sessao_login::ControleDoRelogin>,
) -> Result<LeituraDetalhada, ErroVisaoDoControle> {
    let _trava = crate::sessao_login::proteger_mudanca_do_controle(&arquivos.url_controle)
        .map_err(ErroVisaoDoControle::Transporte)?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
            .map_err(ErroVisaoDoControle::Transporte)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let tela = relogin_cli::tela_do_controle(&sessao, controle_login)
        .map_err(ErroVisaoDoControle::Transporte)?;
    colheita.colher(&tela.html, Some(&tela.mime));
    let atual = TelaAtual {
        url: tela.url,
        html: tela.html,
        mime: tela.mime,
    };
    let mut leitura = visao_do_controle::listar_na_visao_detalhada(
        &tela.instalacao,
        &atual,
        unidade,
        alcance,
        sessao.cookie(),
        &mut visao_do_controle::EnvioContado::novo(EnvioColhendo {
            colheita: &colheita,
        }),
    )?;
    let links = indice_local::LinksPublicos::novos(indice, &tela.instalacao);
    for processo in &mut leitura.processos {
        processo.url = links.url(processo.id.as_str(), None);
    }
    Ok(leitura)
}

/// A lista D: um array com **uma** lista sem `categoria` e com `colunas_ausentes`.
pub(crate) fn json_da_detalhada(leitura: &LeituraDetalhada, origem: &str) -> serde_json::Value {
    let mut lista = saida::lista_json(&saida::ListaObservada {
        unidade: Some(&leitura.unidade),
        origem,
        total_declarado: leitura.total_declarado,
        faixa_observada: leitura.faixa_observada,
        processos: &leitura.processos,
    });
    if let Some(objeto) = lista.as_object_mut() {
        objeto.insert(
            "colunas_ausentes".to_owned(),
            json!(leitura.colunas_ausentes()),
        );
    }
    serde_json::Value::Array(vec![lista])
}

/// A caixa detalhada não chegou à saída.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroSaidaDaCaixaDetalhada {
    Arquivo(#[from] arquivo_caixa::ErroArquivoCaixa),
    Serializacao(#[from] serde_json::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EstadoGravacaoArquivo {
    Gravado,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EscopoExportacaoCaixa {
    CaixaDetalhadaVerificada,
}

/// D é modo de exibição da sessão, não categoria: uma lista, sem `categoria`.
pub(crate) fn mostrar_caixa_detalhada(
    leitura: &LeituraDetalhada,
    origem: &str,
    json_mode: bool,
    destino: Option<&Path>,
    (nota, indice): (Option<&NotaDoRelogin>, &IndiceLocal),
) -> Result<(), ErroSaidaDaCaixaDetalhada> {
    let mut saida = json_da_detalhada(leitura, origem);
    if let Some(caminho) = destino {
        // O arquivo guarda só a lista; `relogin` vai na linha de stdout.
        let bytes = arquivo_caixa::gravar(caminho, &saida)?;
        if json_mode {
            let mut valor = json!({
                "arquivo": EstadoGravacaoArquivo::Gravado,
                "bytes": bytes,
                "escopo": EscopoExportacaoCaixa::CaixaDetalhadaVerificada
            });
            relogin_cli::anotar_com_total(&mut valor, nota);
            indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            relogin_cli::avisar(json_mode, nota);
            indice_local::avisar_no_texto(indice);
            println!("IES: caixa detalhada verificada gravada em arquivo privado.");
        }
        return Ok(());
    }
    if json_mode {
        relogin_cli::anotar_com_total(&mut saida, nota);
        indice_local::anexar_avisos(&mut saida, indice);
        println!("{}", serde_json::to_string_pretty(&saida)?);
    } else {
        relogin_cli::avisar(json_mode, nota);
        indice_local::avisar_no_texto(indice);
        println!("{}", humano_da_detalhada(leitura));
    }
    Ok(())
}

fn humano_da_detalhada(leitura: &LeituraDetalhada) -> String {
    use std::fmt::Write as _;
    let faixa = match leitura.faixa_observada {
        crate::paginas::FaixaObservada::SemLinhas => "nenhuma".to_owned(),
        crate::paginas::FaixaObservada::Lidas { inicio, fim } => format!("{inicio} a {fim}"),
    };
    let mut texto = format!(
        "IES: visão detalhada da unidade {}: {} processo(s) observado(s); total declarado: {}; faixa observada: {faixa}.",
        leitura.unidade,
        leitura.processos.len(),
        leitura.total_declarado
    );
    for processo in &leitura.processos {
        let categoria = processo
            .categoria
            .map_or("categoria não observada", dominio::Categoria::rotulo);
        let _ = write!(
            texto,
            "\n{} ({}; {categoria})",
            processo.numero,
            processo.id.as_str()
        );
    }
    let ausentes = leitura.colunas_ausentes();
    if !ausentes.is_empty() {
        let _ = write!(
            texto,
            "\nIES: colunas não exibidas na visão detalhada: {}. Para vê-las, \
             `ies unidade colunas --definir todas` mostra a prévia de marcar todas as opções \
             desta instalação no Nível de detalhe (aplica com --confirmar); `ies unidade colunas` \
             mostra a configuração atual.",
            ausentes.join(", ")
        );
    }
    texto
}

#[cfg(test)]
#[path = "unidade_lista_cli/tests_faixa.rs"]
mod tests_faixa;

#[cfg(test)]
mod testes_recibo {
    use super::*;

    #[test]
    fn exportacao_caixa_preserva_strings_legadas() {
        assert_eq!(json!(EstadoGravacaoArquivo::Gravado), json!("gravado"));
        assert_eq!(
            json!(EscopoExportacaoCaixa::CaixaDetalhadaVerificada),
            json!("caixa_detalhada_verificada")
        );
    }
}
