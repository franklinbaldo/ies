//! Lista os metadados do histórico publicado na barra do documento.
use crate::documento_versoes::{HistoricoDocumento, VersaoDocumento};
use crate::indice_local::{self, IndiceLocal};
use crate::processo_obter::{
    ErroDocumentoObter, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso, listar_versoes,
};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain, configuracao, relogin_cli, transporte};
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
    Some(listar(cli, numero, processo.as_ref()))
}

fn listar(
    cli: &Cli,
    numero: &crate::documento::NumeroDocumento,
    processo: Option<&crate::processo::NumeroProcesso>,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let listar_com_controle = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let referencias = transporte::sessao::ReferenciasDaSessao::ler(
            &arquivos.url_controle,
            &arquivos.origem,
            &arquivos.cookie,
        )
        .map_err(|erro| ErroDocumentoObter::Processo(erro.into()))?;
        let sessao = SessaoDoProcesso {
            url_do_controle: referencias.url_do_controle(),
            origem: referencias.origem(),
            cookie: referencias.cookie(),
        };
        let pedido = PedidoDoDocumento {
            numero,
            processo,
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        listar_versoes(
            &sessao,
            &pedido,
            &indice,
            &mut EnvioHttps,
            relogin_cli::tela_do_proprio_relogin(&referencias, controle_login),
        )
    };
    let leitura = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        cli.unidade.as_deref(),
        ErroDocumentoObter::sessao_encerrada,
        || listar_com_controle(None),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                Some(listar_com_controle(Some(&controle)))
            }
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    );
    let (mut resultado, nota) = leitura.map_err(crate::documento_obter_cli::falha_da_leitura)?;
    resultado.requisicoes = relogin_cli::somar(resultado.requisicoes, nota.as_ref());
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
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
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
        relogin_cli::avisar(cli.json, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
    }
    Ok(())
}
