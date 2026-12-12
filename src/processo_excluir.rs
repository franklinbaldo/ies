//! Exclusão do processo pela oferta da barra e prova pelo NUP (PEN1).
use crate::arvore_processo::ler_exclusao_da_barra;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, leitura};
use crate::processo_obter::abrir_para_escrever;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::Context as _;

mod confirmacao;

pub(crate) fn tentar_excluir(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::Excluir { numero, confirmar }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir(
                    crate::origem_de_treinamento::Escrita::ProcessoExcluir,
                    sessao.origem,
                )?;
            }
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
            let tela = ler_exclusao_da_barra(&instalacao, &acoes.html_da_arvore, &id)?
                .context("ExclusaoDeProcessoNaoOferecida")?;
            let resposta_reconhecida = if *confirmar {
                let unidade = aberto
                    .unidade
                    .as_deref()
                    .context("UnidadeDaExclusaoNaoPublicada")?;
                Some(confirmacao::confirmar(
                    sessao,
                    indice,
                    &instalacao,
                    confirmacao::Alvo {
                        tela: &tela,
                        id: &id,
                        nup: numero.as_str(),
                        unidade,
                    },
                    &mut rede,
                )?)
            } else {
                None
            };
            if cli.json {
                let mut valor = serde_json::json!({
                    "nup": numero.as_str(),
                    "id_procedimento": id,
                    "confirmado": confirmar,
                    "irreversivel": true,
                    "resposta_reconhecida": resposta_reconhecida,
                    "origem": "web",
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else if *confirmar {
                println!(
                    "Processo {} excluído e conferido pela pesquisa.",
                    numero.as_str()
                );
            } else {
                println!(
                    "Prévia: excluir processo {}. Não tem volta. Para excluir, repita com --confirmar.",
                    numero.as_str()
                );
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
    fn funcao_de_exclusao_recusa_identidade_contexto_e_declaracoes_inertes() {
        use crate::arvore_processo::ler_funcao_de_excluir;
        use crate::arvore_processo::tests_concluir::tela_do_no;

        let i = instalacao();
        let botao = r##"<a href="#" onclick="excluirProcesso();">Excluir</a>"##.to_owned();
        let arvore = arvore_para_concluir("007", NUP, "", &[botao]);
        let tela = ler_exclusao_da_barra(&i, &arvore, "007").unwrap().unwrap();
        let html = tela_do_no("007").replace(
            "acao=procedimento_excluir&id_procedimento=",
            "acao=procedimento_excluir&acao_origem=arvore_visualizar&id_procedimento=",
        );
        let ler = |html: &str, id: &str| ler_funcao_de_excluir(&i, &tela, html, id);
        assert!(ler(&html, "007").is_ok());
        assert!(ler(&html, "7").is_err());
        let inicio = html.find("function excluirProcesso(){").unwrap();
        let funcao = html[inicio..]
            .lines()
            .take(5)
            .collect::<Vec<_>>()
            .join("\n");
        let var_url = html
            .lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix("location.href = '")
                    .and_then(|s| s.strip_suffix("';"))
            })
            .unwrap();
        let var_html = format!(
            "<script type=\"text/javascript\">\n<!--//--><![CDATA[//><!--\nvar linkExcluirProcesso = '{var_url}';\n//--><!]]>\n</script>"
        );
        assert!(ler(&var_html, "007").is_ok());
        assert!(ler(&var_html, "7").is_err());
        for outra in [
            format!("<script>\nconst texto = `\n{funcao}\n`;\n</script>"),
            format!("<script>\nfunction outra(){{\n{funcao}\n}}\n</script>"),
            format!("<script>\n{funcao}\n{funcao}\n</script>"),
            format!("<script>\n{funcao}\nvar linkExcluirProcesso = '{var_url}';\n</script>"),
            var_html.replace(
                "infra_unidade_atual=110000001",
                "infra_unidade_atual=110000002",
            ),
            html.replace(
                "infra_unidade_atual=110000001",
                "infra_unidade_atual=110000002",
            ),
            html.replace(
                "acao_origem=arvore_visualizar",
                "acao_origem=procedimento_visualizar",
            ),
        ] {
            assert!(ler(&outra, "007").is_err());
        }
    }

    #[test]
    fn pesquisa_negativa_nao_confunde_html_vazio_ou_contraditorio() {
        use crate::tela_html::HtmlServido;

        let aviso = r#"<div class="pesquisaSemResultado">Nenhum resultado</div>"#;
        let conferir =
            |html: &str| super::confirmacao::conferir_ausencia(&HtmlServido::de_teste(html));
        assert!(conferir(aviso).is_ok());
        for html in [
            String::new(),
            format!("{aviso}{aviso}"),
            format!("{aviso}<table class='pesquisaResultado'></table>"),
            format!("{aviso}<div class='pesquisaBarraD'>1 resultados</div>"),
        ] {
            assert!(conferir(&html).is_err());
        }
    }

    #[test]
    fn pesquisa_com_resultados_ou_linhas_ausentes_nao_prova_exclusao() {
        use crate::pesquisa_web::resposta::{RespostaDaPesquisa, ler_resposta_html};
        use crate::pesquisa_web::tests_fixtures::resultado;
        use crate::tela_html::HtmlServido;

        let completa = HtmlServido::de_teste(&resultado("1", 1, 2, "2"));
        let vazia = HtmlServido::de_teste(
            r#"<div class="pesquisaBarraD">Exibindo 1 - 10 de 3.300</div>
               <table class="pesquisaResultado"></table>"#,
        );
        for (html, linhas) in [(completa, 2), (vazia, 0)] {
            let RespostaDaPesquisa::Lista(lista) = ler_resposta_html(&html).unwrap() else {
                panic!("esperada lista reconhecida, não aviso de ausência");
            };
            assert_eq!(lista.processos.len(), linhas);
            assert!(lista.total_declarado > 0);
            assert!(matches!(
                super::confirmacao::conferir_ausencia(&html),
                Err(super::confirmacao::ErroProva::PesquisaAindaTemResultado)
            ));
        }
    }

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

    #[test]
    fn oferta_de_exclusao_preserva_escopo_e_identidade_lexical() {
        use crate::arvore_processo::tests_concluir::{HASH_RAIZ, absoluta, link_da_tela_do_no};
        use crate::propriedades_processo::tests_apoio::com_barra;

        let i = instalacao();
        let botao = r##"<a href="#" onclick="excluirProcesso();">Excluir</a>"##.to_owned();
        let sem = arvore_para_concluir("007", NUP, "", &[]);
        let so_documento = com_barra(&sem, 1, &botao);
        assert!(
            ler_exclusao_da_barra(&i, &so_documento, "007")
                .unwrap()
                .is_none()
        );

        let texto = r##"<a href="#" title="excluirProcesso()">Excluir</a>"##.to_owned();
        let sem_acao = arvore_para_concluir("007", NUP, "", &[texto]);
        assert!(
            ler_exclusao_da_barra(&i, &sem_acao, "007")
                .unwrap()
                .is_none()
        );

        let com = arvore_para_concluir("007", NUP, "", std::slice::from_ref(&botao));
        let tela = ler_exclusao_da_barra(&i, &com, "007").unwrap().unwrap();
        assert_eq!(tela.as_str(), absoluta(&link_da_tela_do_no("007")));
        assert!(ler_exclusao_da_barra(&i, &com, "7").is_err());

        // A declaração continua sendo do 007, mas o endereço aponta para 7.
        let outro = com.replace(&link_da_tela_do_no("007"), &link_da_tela_do_no("7"));
        assert_ne!(com, outro);
        assert!(ler_exclusao_da_barra(&i, &outro, "007").is_err());

        let sem_hash = com.replace(HASH_RAIZ, "abc");
        assert_ne!(com, sem_hash);
        assert!(ler_exclusao_da_barra(&i, &sem_hash, "007").is_err());
    }
}

#[cfg(test)]
mod acervo {
    use crate::arvore_processo::{ler_exclusao_da_barra, ler_funcao_de_excluir};
    use crate::cassette::acervo::gravacao::{self, Resposta};
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
    use crate::tela_html::HtmlServido;
    use std::path::{Path, PathBuf};

    fn html(r: &Resposta<'_>) -> HtmlServido {
        HtmlServido::do_corpo(&gravacao::corpo(r.interacao), &gravacao::mime(r.interacao))
            .expect("HTML original")
    }

    #[test]
    #[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
    fn replay_oferta_exclusao_processo_pen1() {
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/pen1/processo-excluir-pen1--fc4c8d59a2b2.md");
        let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let exclusoes: Vec<_> = respostas
            .iter()
            .filter(|r| r.operacao == "procedimento_excluir")
            .collect();
        let [exclusao] = exclusoes.as_slice() else {
            panic!("exclusão original não é única");
        };
        assert_eq!((exclusao.metodo, exclusao.status), ("GET", 200));
        let id = gravacao::id_procedimento(exclusao.interacao).unwrap();
        let anterior = respostas
            .iter()
            .take(exclusao.passo)
            .rev()
            .find(|r| {
                r.operacao == "procedimento_visualizar"
                    && r.metodo == "GET"
                    && r.status == 200
                    && gravacao::id_procedimento(r.interacao).as_deref() == Some(id.as_str())
            })
            .expect("árvore original do alvo antes da exclusão");
        let tela = ler_exclusao_da_barra(&instalacao, html(anterior).as_str(), &id)
            .unwrap()
            .expect("oferta original");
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
            .expect("tela original do nó");
        let alvo = ler_funcao_de_excluir(&instalacao, &tela, html(no).as_str(), &id)
            .expect("função original de exclusão");
        assert!(exclusao.interacao["response"]["url"].as_str() == Some(alvo.as_str()));
        let pesquisas: Vec<_> = respostas
            .iter()
            .filter(|r| {
                r.passo > exclusao.passo
                    && r.operacao == "protocolo_pesquisa_rapida"
                    && r.metodo == "POST"
            })
            .collect();
        assert_eq!(pesquisas.len(), 2);
        // A captura não inclui os corpos desses POSTs. A associação ao
        // NUP continua sendo responsabilidade da releitura executada pela CLI.
        for pesquisa in pesquisas {
            assert_eq!(pesquisa.status, 200);
            assert!(super::confirmacao::conferir_ausencia(&html(pesquisa)).is_ok());
        }
    }
}
