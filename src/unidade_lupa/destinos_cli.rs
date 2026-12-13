//! Projeta uma página da lupa de destinos para a CLI.
use super::{
    BuscaDeDestinos, DestinosDaLupa, HttpsLupa, TodosDestinosDaLupa, ler_destinos,
    ler_todos_destinos,
};
use crate::cli_unidade_tipos::OpcoesDeDestino;
use crate::transporte::sessao::ReferenciasDaSessao;
use serde_json::json;

pub(crate) fn executar_destinos(cli: &crate::Cli, opcoes: &OpcoesDeDestino) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = crate::colheita_do_controle::Colheita::das_referencias(&indice, &sessao);
    let busca = BuscaDeDestinos {
        para: opcoes.para,
        orgao: &opcoes.orgao,
        sigla: &opcoes.sigla,
        descricao: &opcoes.descricao,
        pagina: usize::try_from(opcoes.pagina)?,
        unidade_esperada: cli.unidade.as_deref(),
    };
    if opcoes.todas {
        let lista = ler_todos_destinos(
            &mut HttpsLupa,
            sessao.url_do_controle(),
            sessao.origem(),
            sessao.cookie().valor()?,
            &busca,
            &colheita,
        )?;
        mostrar_todos(lista, cli.json);
    } else {
        let lista = ler_destinos(
            &mut HttpsLupa,
            sessao.url_do_controle(),
            sessao.origem(),
            sessao.cookie().valor()?,
            &busca,
            &colheita,
        )?;
        mostrar(lista, cli.json);
    }
    Ok(())
}

fn itens_json(unidades: &[crate::indice_local::UnidadeGuardada]) -> Vec<serde_json::Value> {
    unidades
        .iter()
        .map(|unidade| {
            json!({
                "id": unidade.id,
                "sigla": unidade.sigla,
                "descricao": unidade.descricao,
                "orgao": unidade.orgao,
            })
        })
        .collect()
}

fn mostrar(lista: DestinosDaLupa, modo_json: bool) {
    if modo_json {
        let itens = itens_json(&lista.unidades);
        println!(
            "{}",
            json!({
                "origem": "sei",
                "total": lista.total,
                "pagina": lista.pagina,
                "paginas": lista.paginas,
                "itens": itens,
                "orgaos": lista.orgaos,
                "requisicoes": lista.requisicoes,
            })
        );
    } else {
        println!(
            "Destinos: {} (página {}/{})",
            lista.total, lista.pagina, lista.paginas
        );
        for unidade in lista.unidades {
            println!(
                "{}\t{}\t{}\t{}",
                unidade.id, unidade.sigla, unidade.descricao, unidade.orgao
            );
        }
    }
}

fn mostrar_todos(lista: TodosDestinosDaLupa, modo_json: bool) {
    if modo_json {
        let itens = itens_json(&lista.unidades);
        println!(
            "{}",
            json!({
                "origem": "sei",
                "total": lista.total,
                "paginas": lista.paginas,
                "itens": itens,
                "orgaos": lista.orgaos,
                "requisicoes": lista.requisicoes,
            })
        );
    } else {
        println!("Destinos: {} ({} páginas)", lista.total, lista.paginas);
        for unidade in lista.unidades {
            println!(
                "{}\t{}\t{}\t{}",
                unidade.id, unidade.sigla, unidade.descricao, unidade.orgao
            );
        }
    }
}
