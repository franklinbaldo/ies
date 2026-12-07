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
            let html =
                HtmlServido::do_corpo(&gravacao::corpo(r.interacao), &gravacao::mime(r.interacao))
                    .unwrap();
            oferta(html.as_str(), documento).unwrap()
        }));
    }

    #[test]
    #[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
    fn replay_url_e_releitura_exclusao_documento_unb() {
        use crate::arvore_processo::{
            ler_arvore, nup_declarado_na_arvore, tela_do_no_do_documento,
        };
        use crate::documento_excluir::destino_da_funcao;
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
        let antes = html(anterior);
        let nup = nup_declarado_na_arvore(antes.as_str()).expect("NUP anterior");
        let arvore = ler_arvore(antes.as_str(), &nup, &processo).unwrap();
        assert!(arvore.documentos_incluidos && !arvore.pastas_nao_carregadas);
        assert!(arvore.documentos.iter().any(|d| d.id == *documento));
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
        let href = destino_da_funcao(corpo_no.as_str(), &processo, documento)
            .expect("Forma candidata da função não demonstrada");
        let esperado = format!("{}/{href}", instalacao.url_base());
        // Não imprimir URLs originais nem hashes de sessão em falhas.
        assert!(exclusao.interacao["response"]["url"].as_str() == Some(esperado.as_str()));
        let posterior = respostas
            .iter()
            .filter(da_arvore)
            .find(|r| r.passo > exclusao.passo)
            .expect("Releitura independente posterior ausente");
        let depois = ler_arvore(html(posterior).as_str(), &nup, &processo).unwrap();
        assert!(depois.documentos_incluidos && !depois.pastas_nao_carregadas);
        assert!(!depois.documentos.iter().any(|d| d.id == *documento));
    }
}

// Candidato para a segunda fatia. Só o replay original pode confirmar a
// forma publicada na tela do nó; esta rodada não habilita o GET mutador.
#[cfg(test)]
fn destino_da_funcao<'h>(
    html: &'h str,
    processo: &str,
    documento: &str,
) -> anyhow::Result<&'h str> {
    use crate::consulta_do_controlador::ConsultaDoControlador;
    let linhas: Vec<_> = html.lines().map(str::trim).collect();
    let definicoes: Vec<_> = linhas
        .iter()
        .enumerate()
        .filter(|(_, linha)| linha.contains("function excluirDocumento("))
        .map(|(i, _)| i)
        .collect();
    let [i] = definicoes.as_slice() else {
        anyhow::bail!("FuncaoDeExclusaoDocumentalAusenteOuAmbigua");
    };
    let Some([cabecalho, confirmacao, destino, fecha_if, fecha_funcao]) = linhas.get(*i..*i + 5)
    else {
        anyhow::bail!("FuncaoDeExclusaoDocumentalForaDaForma");
    };
    ensure!(
        *cabecalho == "function excluirDocumento(){"
            && confirmacao.starts_with("if (confirm(")
            && confirmacao.ends_with("){")
            && *fecha_if == "}"
            && *fecha_funcao == "}",
        "FuncaoDeExclusaoDocumentalForaDaForma"
    );
    let href = destino
        .strip_prefix("location.href = '")
        .and_then(|s| s.strip_suffix("';"))
        .ok_or_else(|| anyhow::anyhow!("EnderecoDeExclusaoAusente"))?;
    ensure!(
        href.len() <= 8192
            && href.bytes().all(|b| (33..=126).contains(&b))
            && !href.contains(['#', '\\', '\'', '"']),
        "EnderecoDeExclusaoInvalido"
    );
    let consulta = ConsultaDoControlador::ler(
        href.strip_prefix("controlador.php?")
            .ok_or_else(|| anyhow::anyhow!("EnderecoDeExclusaoNaoRelativo"))?,
    )?;
    ensure!(
        consulta.acao() == Ok("documento_excluir")
            && consulta.valores("acao_ajax").next().is_none()
            && consulta.unico("id_documento") == Ok(documento)
            && consulta.unico("id_procedimento") == Ok(processo)
            && consulta.unico("infra_hash").is_ok_and(|hash| {
                hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
            }),
        "IdentidadeOuHashDaExclusaoInvalido"
    );
    Ok(href)
}

#[cfg(test)]
#[test]
fn candidato_funcao_exclusao_confere_as_duas_identidades_e_hash() {
    let url = format!(
        "controlador.php?acao=documento_excluir&id_procedimento=10&id_documento=021&infra_hash={}",
        "a".repeat(64)
    );
    let html = format!(
        "function excluirDocumento(){{\nif (confirm('Excluir?')){{\nlocation.href = '{url}';\n}}\n}}"
    );
    assert!(destino_da_funcao(&html, "10", "021").is_ok());
    assert!(destino_da_funcao(&html, "10", "21").is_err());
    assert!(destino_da_funcao(&html, "11", "021").is_err());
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
        format!("{html}\n{html}"),
    ] {
        assert!(destino_da_funcao(&mutante, "10", "021").is_err());
    }
}
