//! Lista os metadados do histórico publicado na barra do documento.
use crate::documento_versoes::{HistoricoDocumento, VersaoDocumento};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, listar_versoes};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct LinhaPublica<'a> {
    pub(crate) versao: u32,
    usuario: &'a str,
    unidade: &'a str,
    modificacao: &'a str,
}

pub(crate) fn linhas_publicas(
    historico: &HistoricoDocumento,
) -> impl Iterator<Item = LinhaPublica<'_>> {
    historico.entradas().iter().map(|e| LinhaPublica {
        versao: e.versao.numero(),
        usuario: &e.usuario,
        unidade: &e.unidade,
        modificacao: &e.modificacao,
    })
}

pub(crate) fn tentar_listar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::ListarVersoes { numero }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let resultado = listar_versoes(sessao, &pedido, indice, &mut EnvioHttps)?;
        if cli.json {
            let linhas: Vec<_> = linhas_publicas(&resultado.historico).collect();
            let mut valor = serde_json::json!({
                "numero": resultado.numero,
                "processo": resultado.processo,
                "versoes": linhas,
                "versao_atual": resultado.historico.atual().map(VersaoDocumento::numero),
                "total": linhas.len(),
                "requisicoes": resultado.requisicoes,
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!("Versões do documento {}", resultado.numero);
            println!("Versão | Usuário | Unidade | Modificação");
            for linha in linhas_publicas(&resultado.historico) {
                println!(
                    "{} | {} | {} | {}",
                    linha.versao, linha.usuario, linha.unidade, linha.modificacao
                );
            }
        }
        Ok(())
    }))
}
