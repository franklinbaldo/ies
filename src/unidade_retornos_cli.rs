//! Borda da CLI "ies unidade retornos" (leitura, nunca POST).
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::indice_local::{self, IndiceLocal};
use crate::sessao_login::{ControleDoRelogin, Relogado};
use crate::transporte::{
    contagem::ContagemDeRequisicoes, envio_post::ler_tela_contada, sessao::ReferenciasDaSessao,
};
use crate::unidade_retornos_web::{self, ErroLeituraRetornos};
use crate::{configuracao, controle_reconhecido, relogin_cli};
use serde_json::json;

fn ler_web(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    alvo: Option<crate::unidade_retornos::MesAno>,
    controle_login: Option<&ControleDoRelogin>,
) -> Result<(String, unidade_retornos_web::Leitura), ErroLeituraRetornos> {
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
            .map_err(ErroLeituraRetornos::Transporte)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let mut contagem = ContagemDeRequisicoes::default();
    let acao = AcaoDoSei::RetornoProgramadoListar;
    let guardada = colheita.tentar_lista(
        acao,
        unidade,
        |url| ler_tela_contada(&sessao, url, &mut contagem),
        |tela, nome| unidade_retornos_web::confirma_calendario(&tela, nome).then_some(tela),
    )?;
    let (unidade_atual, calendario) = match guardada {
        Some(par) => par,
        None => {
            // Uma oferta recusada exige Controle fresco; o Controle do login
            // só substitui a descoberta quando nenhum GET indexado foi feito.
            let controle_login = controle_login.filter(|_| contagem.total_u8() == 0);
            let controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
                ler_tela_contada(&sessao, sessao.url_do_controle(), &mut contagem)
            })?;
            let nome = controle_reconhecido::unidade_do_controle(&controle.html)?;
            if unidade.is_some_and(|esperada| esperada != nome) {
                return Err(ErroLeituraRetornos::UnidadeDiferenteDaSolicitada);
            }
            colheita.colher(&controle.html, Some(&controle.mime));
            let url =
                unidade_retornos_web::menu(&controle.html, &controle.url, &controle.instalacao)?;
            let tela = ler_tela_contada(&sessao, &url, &mut contagem)?;
            let dom = crate::tela_html::arvore(&tela.html);
            if !crate::controle_contexto::unidade_publicada_compativel(&dom, &nome)? {
                return Err(ErroLeituraRetornos::UnidadeDiferenteDaSolicitada);
            }
            // Persistência do menu segue condicionada à prova existente do
            // calendário e da unidade, sem antecipar a oferta no relogin.
            if unidade_retornos_web::confirma_calendario(&tela, &nome) {
                colheita.guardar_menu_contextual(acao, &url, &nome);
            }
            (nome, tela)
        }
    };
    let mut resultado = unidade_retornos_web::ler_calendario(
        calendario.url,
        calendario.html,
        &calendario.instalacao,
        alvo,
        |url| Ok(ler_tela_contada(&sessao, url, &mut contagem)?.html),
    )?;
    resultado.requisicoes = contagem.total_u8();
    Ok((unidade_atual, resultado))
}

/// `alvo`: o mês já conferido pelo clap (`--mes`).
pub(super) fn listar(
    unidade: Option<&str>,
    json_mode: bool,
    alvo: Option<crate::unidade_retornos::MesAno>,
) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let ((atual, resultado), nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        ErroLeituraRetornos::sessao_encerrada,
        || ler_web(&arquivos, &indice, unidade, alvo, None),
        |relogado| match relogado {
            Relogado::LoginRealizado { controle, .. } => {
                Some(ler_web(&arquivos, &indice, unidade, alvo, Some(&controle)))
            }
            Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let quantidade = resultado.itens.len();
    // Zero retornos: a faixa lida não existe e a chave é omitida.
    let faixa = (quantidade > 0).then(|| json!({"inicio": 1, "fim": quantidade}));
    let requisicoes = relogin_cli::somar(resultado.requisicoes, nota.as_ref());
    if json_mode {
        let mut valor = json!({
            "unidade": atual,
            "origem":"web",
            "mes":resultado.mes.to_string(),
            "total_declarado":quantidade,
            "retornos": resultado.itens,
            "requisicoes":requisicoes,
        });
        if let (Some(campos), Some(faixa)) = (valor.as_object_mut(), faixa) {
            campos.insert("faixa_observada".to_owned(), faixa);
        }
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "Retornos da unidade {atual} em {}: {} observado(s); {requisicoes} requisicao(oes).",
            resultado.mes, quantidade
        );
        for item in resultado.itens {
            println!(
                "{} | {} | {} | {}",
                item.situacao.como_texto(),
                item.numero,
                item.unidade,
                item.data_programada
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    #[test]
    fn mes_invalido_e_erro_de_uso_do_clap() {
        assert!(
            crate::Cli::try_parse_from(["ies", "unidade", "retornos", "--mes", "2026-13"]).is_err()
        );
    }
    #[test]
    fn forma_publica_da_cli() {
        for args in [
            vec!["ies", "unidade", "retornos"],
            vec!["ies", "unidade", "retornos", "--mes", "2026-10"],
            vec!["ies", "--json", "unidade", "retornos", "--mes", "2026-10"],
        ] {
            assert!(crate::Cli::try_parse_from(args).is_ok());
        }
        assert!(crate::Cli::try_parse_from(["ies", "unidade", "retornos", "--mes"]).is_err());
    }
}
