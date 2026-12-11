//! `ies unidade colunas`: as 12 opções do catálogo do Nível de detalhe, quais
//! a tela publica e quais estão marcadas, só leitura
//! (contracts/cli/unidade-colunas.md). Nada é salvo.
use crate::colheita_do_controle::{Colheita, EnvioColhendo};
use crate::indice_local::{self, IndiceLocal};
use crate::nivel_de_detalhe::NivelDeDetalhe;
use crate::sessao_login::{ControleDoRelogin, Relogado};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{self, ErroVisaoDoControle, TelaAtual};
use crate::{configuracao, relogin_cli};
use serde_json::json;

pub(crate) fn mostrar_colunas(unidade: Option<&str>, json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let ((rotulo, nivel), nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        ErroVisaoDoControle::sessao_encerrada,
        || ler_colunas(&arquivos, &indice, unidade, None),
        |relogado| match relogado {
            Relogado::LoginRealizado { controle, .. } => {
                Some(ler_colunas(&arquivos, &indice, unidade, Some(&controle)))
            }
            Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    if json_mode {
        let mut valor = json!({"unidade": rotulo, "origem": "web", "opcoes": nivel.json()});
        relogin_cli::anotar_com_total(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else {
        relogin_cli::avisar(json_mode, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!("IES: Nível de detalhe da unidade {rotulo}:");
        for opcao in &nivel.opcoes {
            let (marca, nota) = match (opcao.disponivel, opcao.marcada) {
                (false, _) => ("[-]", " indisponível nesta instalação"),
                (true, true) => ("[x]", ""),
                (true, false) => ("[ ]", ""),
            };
            println!(
                "{marca} {} ({}){nota}",
                opcao.coluna.rotulo(),
                opcao.coluna.chave()
            );
        }
    }
    Ok(())
}

fn ler_colunas(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    controle_login: Option<&ControleDoRelogin>,
) -> Result<(String, NivelDeDetalhe), ErroVisaoDoControle> {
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
    visao_do_controle::ler_colunas(
        &tela.instalacao,
        &atual,
        unidade,
        sessao.cookie(),
        &mut visao_do_controle::EnvioContado::novo(EnvioColhendo {
            colheita: &colheita,
        }),
    )
}
