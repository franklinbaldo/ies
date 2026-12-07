//! Prévia de exclusão do processo, pela oferta da barra (PEN1).
use crate::arvore_processo::ler_exclusao_da_barra;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, leitura};
use crate::processo_obter::abrir_para_escrever;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::Context as _;

pub(crate) fn tentar_excluir(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::Excluir { numero, confirmar }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    if *confirmar {
        return Some(Err(anyhow::anyhow!("ConfirmacaoDeExclusaoAindaNaoImplementada")));
    }
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let (aberto, acoes) = abrir_para_escrever(
                sessao,
                &leitura(numero, cli.unidade.as_deref(), true),
                indice,
                &mut rede,
            )?;
            let id = aberto.arvore.processo.id;
            ler_exclusao_da_barra(&instalacao, &acoes.html_da_arvore, &id)?
                .context("ExclusaoDeProcessoNaoOferecida")?;
            if cli.json {
                let mut valor = serde_json::json!({
                    "nup": numero.as_str(),
                    "id_procedimento": id,
                    "confirmado": false,
                    "irreversivel": true,
                    "origem": "web",
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!("Prévia: excluir processo {}. Não tem volta. Confirmação ainda indisponível.", numero.as_str());
            }
            Ok(())
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::ler_exclusao_da_barra;
    use crate::arvore_processo::tests::NUP;
    use crate::arvore_processo::tests_concluir::arvore_para_concluir;
    use crate::arvore_processo::tests_tela::instalacao;

    #[test]
    fn somente_oferta_explicita_e_unica_habilita_previa() {
        let botao = r##"<a href="#" onclick="excluirProcesso();">Excluir</a>"##.to_owned();
        let i = instalacao();
        let com = arvore_para_concluir("10", NUP, "", std::slice::from_ref(&botao));
        assert!(ler_exclusao_da_barra(&i, &com, "10").unwrap().is_some());
        assert!(ler_exclusao_da_barra(&i, &com, "11").is_err());
        let sem = arvore_para_concluir("10", NUP, "", &[]);
        assert!(ler_exclusao_da_barra(&i, &sem, "10").unwrap().is_none());
        let duplicada = arvore_para_concluir("10", NUP, "", &[botao.clone(), botao]);
        assert!(ler_exclusao_da_barra(&i, &duplicada, "10").is_err());
    }
}
