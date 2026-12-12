//! Exclusão irreversível de documento pela oferta e releitura da árvore.
use crate::arvore_processo::barra_do_no;
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::ensure;

mod confirmacao;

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
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoExcluir,
                sessao.origem,
            )?;
        }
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
        if *confirmar {
            confirmacao::confirmar(sessao, indice, &mut rede, &aberto, pedido.unidade.is_some())?;
        }
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": aberto.numero,
                "id_documento": aberto.id_documento,
                "id_procedimento": aberto.processo.id,
                "confirmado": confirmar,
                "irreversivel": true,
                "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if *confirmar {
            println!(
                "Documento {} excluído e conferido na árvore do processo.",
                aberto.numero
            );
        } else {
            println!(
                "Prévia: excluir documento {}. Não tem volta. Para excluir, repita com --confirmar.",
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
            let html =
                HtmlServido::do_corpo(&gravacao::corpo(r.interacao), &gravacao::mime(r.interacao))
                    .unwrap();
            oferta(html.as_str(), documento).unwrap()
        }));
    }

    #[test]
    #[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
    fn replay_url_e_releitura_exclusao_documento_unb() {
        use super::confirmacao::{ausencia_comprovada, destino};
        use crate::arvore_processo::{
            ler_arvore, nup_declarado_na_arvore, tela_do_no_do_documento,
        };
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/unb/documento-criar-corpo-unb--8d351fe9cbfd.md");
        let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let exclusoes: Vec<_> = respostas
            .iter()
            .filter(|r| r.operacao == "documento_excluir")
            .collect();
        let [exclusao] = exclusoes.as_slice() else {
            panic!("Exclusão original ausente ou repetida");
        };
        assert_eq!((exclusao.metodo, exclusao.status), ("GET", 200));
        let processo = gravacao::id_procedimento(exclusao.interacao).unwrap();
        let ids = gravacao::parametro(exclusao.interacao, "id_documento");
        let [documento] = ids.as_slice() else {
            panic!("Identidade documental ausente ou repetida");
        };
        let html = |r: &gravacao::Resposta<'_>| {
            HtmlServido::do_corpo(&gravacao::corpo(r.interacao), &gravacao::mime(r.interacao))
                .unwrap()
        };
        let da_arvore = |r: &&gravacao::Resposta<'_>| {
            r.operacao == "procedimento_visualizar"
                && r.metodo == "GET"
                && r.status == 200
                && gravacao::id_procedimento(r.interacao).as_deref() == Some(processo.as_str())
        };
        let anterior = respostas
            .iter()
            .filter(da_arvore)
            .filter(|r| r.passo < exclusao.passo)
            .rev()
            .find(|r| oferta(html(r).as_str(), documento).unwrap())
            .expect("Árvore anterior com oferta");
        let processo_na_arvore = gravacao::parametro(anterior.interacao, "id_procedimento");
        let documento_na_arvore = gravacao::parametro(anterior.interacao, "id_documento");
        let sistema_na_arvore = gravacao::parametro(anterior.interacao, "infra_sistema");
        let unidade_na_arvore = gravacao::parametro(anterior.interacao, "infra_unidade_atual");
        assert_eq!(processo_na_arvore.as_slice(), [processo.as_str()]);
        assert_eq!(documento_na_arvore.len(), 1);
        assert!(documento_na_arvore[0].is_empty());
        assert_eq!(sistema_na_arvore.len(), 1);
        assert_eq!(unidade_na_arvore.len(), 1);
        let antes = html(anterior);
        let nup = nup_declarado_na_arvore(antes.as_str()).expect("NUP anterior");
        let arvore = ler_arvore(antes.as_str(), &nup, &processo).unwrap();
        assert!(arvore.documentos_completos());
        let numero = arvore
            .documentos
            .iter()
            .find(|d| d.id == *documento)
            .and_then(|d| d.numero_sei.as_deref())
            .expect("Número SEI do documento");
        let tela = tela_do_no_do_documento(&instalacao, antes.as_str(), &processo, documento)
            .expect("Tela do próprio nó");
        let no = respostas
            .iter()
            .find(|r| {
                r.passo > anterior.passo
                    && r.passo < exclusao.passo
                    && r.operacao == "arvore_visualizar"
                    && r.metodo == "GET"
                    && r.status == 200
                    && r.interacao["response"]["url"].as_str() == Some(tela.as_str())
            })
            .expect("GET da tela do nó não demonstrado");
        let corpo_no = html(no);
        let esperado = destino(&instalacao, &tela, &corpo_no, &processo, documento)
            .expect("Forma publicada da função");
        // Não imprimir URLs originais nem hashes de sessão em falhas.
        assert!(exclusao.interacao["response"]["url"].as_str() == Some(esperado.as_str()));
        let posterior = respostas
            .iter()
            .filter(da_arvore)
            .find(|r| r.passo > exclusao.passo)
            .expect("Releitura independente posterior ausente");
        assert!(
            anterior.interacao["response"]["url"]
                .as_str()
                .zip(posterior.interacao["response"]["url"].as_str())
                .is_some_and(|(antes, depois)| antes == depois),
            "a releitura posterior deve usar o mesmo endpoint da árvore"
        );
        let depois = ler_arvore(html(posterior).as_str(), &nup, &processo).unwrap();
        assert!(ausencia_comprovada(&depois, &processo, documento, numero));
    }
}

#[cfg(test)]
#[test]
fn funcao_exclusao_confere_as_duas_identidades_e_hash() {
    use crate::arvore_processo::tests_tela::instalacao;
    use crate::tela_html::HtmlServido;

    let instalacao = instalacao();
    let no = format!(
        "{}/controlador.php?acao=arvore_visualizar&infra_sistema=1&infra_unidade_atual=2",
        instalacao.url_base()
    );
    let url = format!(
        "controlador.php?acao=documento_excluir&acao_origem=arvore_visualizar&id_procedimento=10&id_documento=021&infra_sistema=1&infra_unidade_atual=2&infra_hash={}",
        "a".repeat(64)
    );
    let html = format!(
        "<script>\nfunction excluirDocumento(){{\nif (confirm('Excluir?')){{\nlocation.href = '{url}';\n}}\n}}\n</script>"
    );
    let deriva = |pagina: &str, processo, documento| {
        let pagina = HtmlServido::novo(pagina.to_owned()).unwrap();
        confirmacao::destino(&instalacao, &no, &pagina, processo, documento)
    };
    assert!(deriva(&html, "10", "021").is_ok());
    assert!(deriva(&html, "10", "21").is_err());
    assert!(deriva(&html, "11", "021").is_err());
    for mutante in [
        html.replace("if (confirm(", "//if (confirm("),
        html.replace("documento_excluir", "procedimento_excluir"),
        html.replace("id_documento=021", "id_documento=021&id_documento=021"),
        html.replace(
            "id_procedimento=10",
            "id_procedimento=10&id_procedimento=10",
        ),
        html.replace(&"a".repeat(64), "curto"),
        html.replace("controlador.php?", "https://outro.test/controlador.php?"),
        html.replace("infra_unidade_atual=2", "infra_unidade_atual=20"),
        format!("{html}\n{html}"),
    ] {
        assert!(deriva(&mutante, "10", "021").is_err());
    }
    let pela_variavel = format!(
        "<script type=\"text/javascript\">\nvar linkExcluirDocumento = '{url}';\n</script>"
    );
    assert!(deriva(&pela_variavel, "10", "021").is_ok());
    assert!(deriva(&pela_variavel, "10", "21").is_err());
}
