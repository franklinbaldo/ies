//! Prévia de exclusão irreversível de documento pela oferta da árvore.
use crate::arvore_processo::barra_do_no;
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::ensure;

fn oferta(html: &str, id: &str) -> anyhow::Result<bool> {
    let Some(barra) = barra_do_no(html, id)? else {
        return Ok(false);
    };
    let dom = crate::tela_html::arvore(&barra);
    let total = dom
        .elementos("a")
        .filter(|no| {
            no.atributo("onclick")
                .is_some_and(|js| matches!(js.trim(), "excluirDocumento()" | "excluirDocumento();"))
        })
        .count();
    ensure!(total <= 1, "ExclusaoDeDocumentoAmbigua");
    Ok(total == 1)
}

pub(crate) fn tentar_excluir(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao: Some(DocumentoAcao::Excluir { numero, confirmar }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    if *confirmar {
        return Some(Err(anyhow::anyhow!(
            "ConfirmacaoDeExclusaoDocumentalAindaNaoImplementada"
        )));
    }
    Some(com_sessao(cli, |sessao, indice| {
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let aberto = abrir_documento_na_arvore(sessao, &pedido, indice, &mut rede)?;
        ensure!(
            oferta(&aberto.html, &aberto.id_documento)?,
            "ExclusaoDeDocumentoNaoOferecida"
        );
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": aberto.numero,
                "id_documento": aberto.id_documento,
                "id_procedimento": aberto.processo.id,
                "confirmado": false,
                "irreversivel": true,
                "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "Prévia: excluir documento {}. Não tem volta. Confirmação ainda indisponível.",
                aberto.numero
            );
        }
        Ok(())
    }))
}

#[cfg(test)]
mod tests {
    use super::oferta;
    use crate::arvore_processo::tests::{NUP, arvore, no_documento, no_processo};
    use crate::arvore_processo::tests_barra_documento::com_barra;

    #[test]
    fn oferta_exclusao_pertence_ao_documento_exato() {
        let base = arvore(&[
            no_processo(0, "10", NUP),
            no_documento(1, "21", "10", "0000101"),
            no_documento(2, "22", "10", "0000102"),
        ]);
        let botao = r#"<a onclick="excluirDocumento();">Excluir</a>"#;
        assert!(!oferta(&base, "21").unwrap());
        let com = com_barra(&base, 1, botao);
        assert!(oferta(&com, "21").unwrap());
        assert!(!oferta(&com, "22").unwrap());
        assert!(!oferta(&com_barra(&base, 0, botao), "21").unwrap());
        let duplicada = com_barra(&base, 1, &format!("{botao}{botao}"));
        assert!(oferta(&duplicada, "21").is_err());
        let titulo = r#"<a title="excluirDocumento()">Excluir</a>"#;
        assert!(!oferta(&com_barra(&base, 1, titulo), "21").unwrap());
    }
}

#[cfg(test)]
mod acervo {
    use super::oferta;
    use crate::cassette::acervo::gravacao;
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
    use crate::tela_html::HtmlServido;
    use std::path::{Path, PathBuf};

    #[test]
    #[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
    fn replay_oferta_exclusao_documento_unb() {
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/unb/documento-criar-corpo-unb--8d351fe9cbfd.md");
        let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let exclusoes: Vec<_> = respostas
            .iter()
            .filter(|r| r.operacao == "documento_excluir")
            .collect();
        let [exclusao] = exclusoes.as_slice() else {
            panic!("exclusão original não é única");
        };
        assert_eq!((exclusao.metodo, exclusao.status), ("GET", 200));
        let processo = gravacao::id_procedimento(exclusao.interacao).unwrap();
        let documentos = gravacao::parametro(exclusao.interacao, "id_documento");
        let [documento] = documentos.as_slice() else {
            panic!("identidade documental não é única");
        };
        assert!(respostas.iter().any(|r| {
            if r.passo >= exclusao.passo
                || r.operacao != "procedimento_visualizar"
                || r.status != 200
                || gravacao::id_procedimento(r.interacao).as_deref() != Some(processo.as_str())
            {
                return false;
            }
            let html = HtmlServido::do_corpo(
                &gravacao::corpo(r.interacao),
                &gravacao::mime(r.interacao),
            )
            .unwrap();
            oferta(html.as_str(), documento).unwrap()
        }));
    }
}
