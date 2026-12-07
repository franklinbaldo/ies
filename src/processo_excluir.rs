//! Exclusão do processo pela oferta da barra e pesquisa rápida (PEN1).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{conferir_endereco_relativo, ler_exclusao_da_barra};
use crate::formulario_web::{
    RespostaDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::processo_concluir::FalhaDoEnvio;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, pela_funcao};
use crate::processo_obter::{
    CAMPO_DA_PESQUISA_RAPIDA, EnvioDoProcesso, PESQUISA_RAPIDA, SessaoDoProcesso,
    abrir_para_escrever,
};
use crate::visao_do_controle::{EnvioDoControle as _, EnvioHttps};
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
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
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
            if *confirmar {
                let unidade = aberto.unidade.as_deref().context("UnidadeNaoPublicada")?;
                let (html, _) = obter_tela(&mut rede, &acoes.cookie, tela.as_str())?;
                let url = ler_funcao(&instalacao, html.as_str(), &id)?;
                let falha = pela_funcao(
                    &mut rede,
                    &acoes.cookie,
                    &url,
                    FalhaDoEnvio::RedirecionamentoNaFuncao,
                );
                indice.esquecer_processo_excluido(&instalacao, numero.as_str(), &id);
                let releitura =
                    pesquisar_ausencia(sessao, &instalacao, unidade, numero.as_str(), &mut rede);
                if let Some(falha) = falha {
                    let contexto = match releitura {
                        Ok(()) => "ExclusaoIncerta: pesquisa sem resultado, envio nao confirmado",
                        Err(_) => "ExclusaoIncerta: envio e releitura nao confirmados",
                    };
                    return Err(anyhow::Error::new(falha).context(contexto));
                }
                releitura.context("ExclusaoNaoVerificada: nao repita automaticamente")?;
            }
            if cli.json {
                let mut valor = serde_json::json!({
                    "nup": numero.as_str(),
                    "id_procedimento": id,
                    "confirmado": confirmar,
                    "verificado": confirmar,
                    "irreversivel": true,
                    "origem": "web",
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else if *confirmar {
                println!(
                    "Exclusão aceita; pesquisa posterior sem resultado para {}.",
                    numero.as_str()
                );
            } else {
                println!(
                    "Prévia: excluir processo {}. Não tem volta. Para executar, use --confirmar.",
                    numero.as_str()
                );
            }
            Ok(())
        },
    ))
}

/// Candidato da forma 4.0: confirmação ativa e URL literal no corpo
/// da função, sem interpretar JavaScript. Replay precisa confirmar a forma.
fn ler_funcao(instalacao: &Instalacao, html: &str, id: &str) -> anyhow::Result<String> {
    use crate::tela_html::{HtmlServido, arvore, javascript::visitar_codigo};

    let tela = HtmlServido::novo(html.to_owned())?;
    let dom = arvore(&tela);
    let mut href = None;
    for script in dom.elementos("script") {
        if script.presente("src")
            || script
                .atributo("type")
                .is_some_and(|tipo| !tipo.trim().eq_ignore_ascii_case("text/javascript"))
        {
            continue;
        }
        let codigo = script.texto();
        if !codigo.contains("function excluirProcesso(") {
            continue;
        }
        visitar_codigo(&codigo, |indice, atual, profundidade, ultimo| {
            if atual != 'f'
                || profundidade != 0
                || !matches!(ultimo, ' ' | ';' | '}')
                || !codigo.get(..indice)?.rsplit('\n').next()?.trim().is_empty()
                || !codigo
                    .get(indice..)?
                    .starts_with("function excluirProcesso(")
            {
                return Some(());
            }
            let mut linhas = codigo.get(indice..)?.lines().map(str::trim);
            let cabecalho = linhas.next()?;
            let confirmacao = linhas.next()?;
            let destino = linhas.next()?;
            if cabecalho != "function excluirProcesso(){"
                || !confirmacao_literal(confirmacao)
                || linhas.next()? != "}"
                || linhas.next()? != "}"
            {
                return None;
            }
            let url = destino
                .strip_prefix("location.href = '")?
                .strip_suffix("';")?;
            if href.replace(url.to_owned()).is_some() {
                return None;
            }
            Some(())
        })
        .context("FuncaoDeExclusaoForaDaForma")?;
    }
    let href = href.context("FuncaoDeExclusaoAusenteOuRepetida")?;
    Ok(conferir_endereco_relativo(
        instalacao,
        &href,
        AcaoDoSei::ProcedimentoExcluir,
        id,
    )?)
}

// Apenas uma chamada confirm com mensagem literal na forma candidata.
// Não aceitar condições compostas, invertidas ou argumentos executáveis.
fn confirmacao_literal(linha: &str) -> bool {
    let Some(argumento) = linha
        .strip_prefix("if (confirm(")
        .and_then(|s| s.strip_suffix("){"))
    else {
        return false;
    };
    let Some(argumento) = argumento.strip_suffix(')') else {
        return false;
    };
    let Some(aspas) = argumento
        .chars()
        .next()
        .filter(|c| matches!(*c, '\'' | '"'))
    else {
        return false;
    };
    argumento
        .strip_prefix(aspas)
        .and_then(|s| s.strip_suffix(aspas))
        .is_some_and(|s| !s.contains([aspas, '\\']))
}

/// Uma pesquisa rápida nova, sem índice nem reaproveitamento da árvore.
/// SemResultado significa ausência observada para a conta e unidade,
/// não inexistência global. Não interpretar 302, 404 ou 500 como ausência.
fn pesquisar_ausencia<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    unidade: &str,
    nup: &str,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<()> {
    use crate::pesquisa_web::fluxo::{SessaoDaBusca, ler_controle};
    let controle = ler_controle(
        &SessaoDaBusca {
            url_do_controle: sessao.url_do_controle,
            origem: sessao.origem,
            cookie: sessao.cookie,
        },
        Some(unidade),
        rede,
    )?;
    let tela = &controle.tela;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
        .context("CharsetDoControleNaoSuportado")?;
    let submissao = derivar_submissao(
        &PESQUISA_RAPIDA,
        instalacao,
        &TelaServida {
            url: &tela.url,
            html: &tela.html,
            codificacao,
        },
        Some(unidade),
        &[(CAMPO_DA_PESQUISA_RAPIDA, nup)],
    )?;
    let resposta = enviar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c))?;
    let RespostaDoEnvio::Html(html) = resposta else {
        anyhow::bail!("PesquisaPosteriorNaoDemonstrouAusencia");
    };
    conferir_ausencia(&html)
}

fn conferir_ausencia(html: &crate::tela_html::HtmlServido) -> anyhow::Result<()> {
    use crate::pesquisa_web::resposta::{RespostaDaPesquisa, ler_resposta_html};
    anyhow::ensure!(
        matches!(ler_resposta_html(html)?, RespostaDaPesquisa::SemResultado),
        "PesquisaPosteriorNaoDemonstrouAusencia"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{conferir_ausencia, ler_exclusao_da_barra, ler_funcao};
    use crate::arvore_processo::tests::NUP;
    use crate::arvore_processo::tests_concluir::arvore_para_concluir;
    use crate::arvore_processo::tests_tela::instalacao;

    #[test]
    fn funcao_de_exclusao_exige_confirmacao_ativa_e_identidade_exata() {
        use crate::arvore_processo::tests_concluir::tela_do_no;
        let i = instalacao();
        let html = tela_do_no("007");
        assert!(ler_funcao(&i, &html, "007").is_ok());
        assert!(ler_funcao(&i, &html, "7").is_err());
        assert!(ler_funcao(&i, &html.replace("if (confirm(", "//if (confirm("), "007").is_err());
        assert!(ler_funcao(&i, &format!("{html}{html}"), "007").is_err());
    }

    #[test]
    fn funcao_de_exclusao_recusa_contexto_inerte_e_confirmacao_contornada() {
        use crate::arvore_processo::tests_concluir::tela_do_no;
        let i = instalacao();
        let html = tela_do_no("007");
        let inicio = html.find("function excluirProcesso(){").unwrap();
        let funcao = html[inicio..]
            .lines()
            .take(5)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(ler_funcao(&i, &format!("<script>\n{funcao}\n</script>"), "007").is_ok());
        for tela in [
            format!("<script>\n/*\n{funcao}\n*/\n</script>"),
            format!("<script>\nconst texto = \x60\n{funcao}\n\x60;\n</script>"),
            format!("<script>\nfunction outra(){{\n{funcao}\n}}\n</script>"),
            format!("<pre>\n{funcao}\n</pre>"),
            format!("<script type='text/plain'>\n{funcao}\n</script>"),
            format!("<script src='externo.js'>\n{funcao}\n</script>"),
            html.replace("')){", "') || true){"),
            html.replace("')){", "') === false){"),
        ] {
            assert!(ler_funcao(&i, &tela, "007").is_err());
        }
    }

    #[test]
    fn pesquisa_negativa_nao_confunde_html_vazio_ou_contraditorio() {
        use crate::tela_html::HtmlServido;
        let aviso = r#"<div class="pesquisaSemResultado">Nenhum resultado</div>"#;
        assert!(conferir_ausencia(&HtmlServido::de_teste(aviso)).is_ok());
        for html in [
            String::new(),
            format!("{aviso}{aviso}"),
            format!("{aviso}<table class='pesquisaResultado'></table>"),
            format!("{aviso}<div class='pesquisaBarraD'>1 resultados</div>"),
        ] {
            assert!(conferir_ausencia(&HtmlServido::de_teste(&html)).is_err());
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
    use super::{conferir_ausencia, ler_exclusao_da_barra, ler_funcao};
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
        let endereco =
            ler_funcao(&instalacao, html(no).as_str(), &id).expect("função original de exclusão");
        assert!(exclusao.interacao["response"]["url"].as_str() == Some(endereco.as_str()));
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
            conferir_ausencia(&html(pesquisa)).expect("negativa original inequívoca");
        }
    }
}
