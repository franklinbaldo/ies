//! Duplicação seletiva a partir do formulário e da árvore servidos.
//! Forma observada pelo Todos no PEN1 (test_processo_duplicar_010.py).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{conferir_endereco_relativo, ler_duplicacao_da_barra};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela};
use crate::processo_obter::abrir_para_escrever;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context as _, ensure};
use std::collections::HashSet;

mod cli;
mod confirmacao;
pub(crate) use cli::ArgsDuplicar;

#[derive(Debug, PartialEq, Eq)]
struct Documento {
    id: String,
    campo: String,
    numero: String,
    nome: String,
}

fn texto(celula: &Elemento<'_>) -> String {
    celula
        .texto()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn colunas(celulas: &[Elemento<'_>]) -> Option<(usize, usize)> {
    let nomes: Vec<_> = celulas.iter().map(texto).collect();
    let numero = nomes.iter().position(|n| n == "Nº SEI")?;
    let documento = nomes.iter().position(|n| n == "Documento")?;
    (nomes.iter().filter(|n| *n == "Nº SEI").count() == 1
        && nomes.iter().filter(|n| *n == "Documento").count() == 1)
        .then_some((numero, documento))
}

fn ler_oferta(html: &HtmlServido) -> anyhow::Result<Vec<Documento>> {
    let dom = arvore(html);
    let tabelas: Vec<_> = dom.com_id("tblDocumentos").collect();
    let [tabela] = tabelas.as_slice() else {
        anyhow::bail!("TabelaDeDuplicacaoAusenteOuRepetida");
    };
    ensure!(tabela.nome() == "table", "TabelaDeDuplicacaoInvalida");
    let linhas: Vec<_> = tabela.elementos("tr").collect();
    let cabecalhos: Vec<_> = linhas
        .iter()
        .filter_map(|linha| {
            let celulas: Vec<_> = linha.filhos().collect();
            colunas(&celulas).map(|indices| (*linha, indices))
        })
        .collect();
    let [(cabecalho, (numero, documento))] = cabecalhos.as_slice() else {
        anyhow::bail!("CabecalhoDeDuplicacaoAusenteOuRepetido");
    };
    let mut ids = HashSet::new();
    let mut numeros = HashSet::new();
    let mut campos = HashSet::new();
    let mut oferecidos = Vec::new();
    for linha in linhas {
        if linha == *cabecalho {
            continue;
        }
        let caixas: Vec<_> = linha
            .elementos("input")
            .filter(|e| e.atributo("type") == Some("checkbox"))
            .collect();
        if caixas.is_empty() {
            continue;
        }
        let [caixa] = caixas.as_slice() else {
            anyhow::bail!("SelecaoDeDuplicacaoAmbigua");
        };
        if caixa.presente("disabled") {
            continue;
        }
        let id = caixa
            .atributo("value")
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("IdDeDocumentoInvalido")?;
        let campo = caixa
            .atributo("name")
            .filter(|n| n.starts_with("chkInfraItem"))
            .context("CaixaDeDuplicacaoDesconhecida")?;
        ensure!(campos.insert(campo), "CaixaDeDuplicacaoRepetida");
        let celulas: Vec<_> = linha.filhos().collect();
        let numero = texto(celulas.get(*numero).context("NumeroDeDocumentoAusente")?);
        let nome = texto(celulas.get(*documento).context("NomeDeDocumentoAusente")?);
        ensure!(
            !numero.is_empty() && !nome.is_empty(),
            "DocumentoDeDuplicacaoIncompleto"
        );
        ensure!(
            ids.insert(id) && numeros.insert(numero.clone()),
            "DocumentoDeDuplicacaoAmbiguo"
        );
        oferecidos.push(Documento {
            id: id.to_owned(),
            campo: campo.to_owned(),
            numero,
            nome,
        });
    }
    Ok(oferecidos)
}

#[cfg(test)]
fn selecionar<'a>(oferta: &'a [Documento], numero: &str) -> anyhow::Result<&'a Documento> {
    oferta
        .iter()
        .find(|doc| doc.numero == numero)
        .context("DocumentoNaoOferecidoParaDuplicar")
}

fn selecionar_varios<'a>(
    oferta: &'a [Documento],
    numeros: &[String],
) -> anyhow::Result<Vec<&'a Documento>> {
    ensure!(!numeros.is_empty(), "SelecaoDeDuplicacaoVazia");
    let mut pedidos = HashSet::new();
    for numero in numeros {
        ensure!(
            pedidos.insert(numero.as_str()),
            "DocumentoDuplicadoParaDuplicar"
        );
        ensure!(
            oferta.iter().any(|doc| doc.numero == *numero),
            "DocumentoNaoOferecidoParaDuplicar"
        );
    }
    // Preserva a ordem publicada na tabela de seleção do formulário.
    Ok(oferta
        .iter()
        .filter(|doc| pedidos.contains(doc.numero.as_str()))
        .collect())
}

#[cfg(test)]
fn conferir_formulario(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
    escolhido: &Documento,
) -> anyhow::Result<()> {
    conferir_formulario_varios(instalacao, html, id, &[escolhido])
}

fn conferir_formulario_varios(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
    escolhidos: &[&Documento],
) -> anyhow::Result<()> {
    let dom = arvore(html);
    let forms: Vec<_> = dom
        .elementos("form")
        .filter(|form| form.com_id("tblDocumentos").count() == 1)
        .collect();
    let [form] = forms.as_slice() else {
        anyhow::bail!("FormularioDeDuplicacaoAusenteOuRepetido");
    };
    let action = form
        .atributo("action")
        .context("ActionDeDuplicacaoAusente")?;
    conferir_endereco_relativo(instalacao, action, AcaoDoSei::ProcedimentoDuplicar, id)?;
    for escolhido in escolhidos {
        let caixas: Vec<_> = form
            .descendentes()
            .filter(|e| e.atributo("name") == Some(escolhido.campo.as_str()))
            .collect();
        ensure!(
            matches!(caixas.as_slice(), [caixa] if caixa.nome() == "input"
                && caixa.atributo("type") == Some("checkbox")
                && caixa.atributo("value") == Some(escolhido.id.as_str())
                && !caixa.presente("disabled")),
            "CaixaEscolhidaNaoPertenceAoFormulario"
        );
    }
    Ok(())
}

pub(crate) fn tentar_duplicar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::Duplicar(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            if args.confirmar {
                crate::origem_de_treinamento::exigir(
                    crate::origem_de_treinamento::Escrita::ProcessoDuplicar,
                    sessao.origem,
                )?;
            }
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let (aberto, acoes) = abrir_para_escrever(
                sessao,
                &leitura(&args.numero, cli.unidade.as_deref(), true),
                indice,
                &mut rede,
            )?;
            let id = aberto.arvore.processo.id;
            let link = ler_duplicacao_da_barra(&instalacao, &acoes.html_da_arvore, &id)?
                .context("DuplicacaoNaoOferecida")?;
            let (html, mime) = obter_tela(&mut rede, &acoes.cookie, link.as_str())?;
            let oferta = ler_oferta(&html)?;
            let escolhidos = selecionar_varios(&oferta, &args.documentos)?;
            conferir_formulario_varios(&instalacao, &html, &id, &escolhidos)?;
            let tela = crate::formulario_web::TelaServida {
                url: link.as_str(),
                html: &html,
                codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                    .context("CharsetDeDuplicacaoNaoSuportado")?,
            };
            let interessado = args
                .interessado
                .as_deref()
                .map(|nome| {
                    crate::processo_criar_interessados::resolver_duplicar(
                        &mut rede,
                        &instalacao,
                        &tela,
                        &acoes.cookie,
                        nome,
                    )
                })
                .transpose()?;
            let post = confirmacao::derivar_varios_com_opcoes(
                &instalacao,
                &tela,
                &id,
                &escolhidos,
                aberto.unidade.as_deref(),
                confirmacao::OpcoesDaDerivacao {
                    interessado: interessado
                        .as_ref()
                        .map(|(id_int, nome_int)| (id_int.as_str(), nome_int.as_str())),
                    com_relacionados: args.com_relacionados,
                },
            )?;
            let novo = if args.confirmar {
                let resposta =
                    enviar_duplicacao(post, sessao.cookie, |post, cookie| rede.post(post, cookie))?;
                let crate::formulario_web::RespostaDoEnvio::Html(html) = resposta else {
                    anyhow::bail!("DuplicacaoIncerta");
                };
                let destino = confirmacao::aceitar_varios(&instalacao, &html, &id, &escolhidos)
                    .context("DuplicacaoIncerta")?;
                let (trabalho, _) = obter_tela(&mut rede, &acoes.cookie, &destino.url)
                    .context("DuplicacaoIncerta")?;
                let tela = crate::arvore_processo::ler_tela_do_processo(
                    &instalacao,
                    &trabalho,
                    &destino.id,
                    aberto.unidade.as_deref(),
                )
                .context("DuplicacaoIncerta")?;
                let (arvore, _) = obter_tela(&mut rede, &acoes.cookie, tela.arvore.as_str())
                    .context("DuplicacaoIncerta")?;
                let novo = confirmacao::conferir_copia_varios(
                    &arvore,
                    &destino.id,
                    args.numero.as_str(),
                    &oferta,
                    &escolhidos,
                )
                .context("DuplicacaoIncerta")?;
                let colheita = crate::colheita_do_controle::Colheita::do_cookie(
                    indice,
                    &instalacao,
                    &acoes.cookie,
                    sessao.url_do_controle,
                );
                colheita.colher_processo_conferido(
                    &novo.nup,
                    &novo.id,
                    &destino.url,
                    tela.arvore.as_str(),
                );
                let registros: Vec<_> = novo
                    .documentos
                    .iter()
                    .map(|doc| (doc.numero.as_str(), doc.id.as_str()))
                    .collect();
                indice.registrar_documentos(&instalacao, &novo.id, &registros);
                Some(novo)
            } else {
                None
            };
            cli::imprimir(
                cli.json,
                args.numero.as_str(),
                &id,
                &escolhidos,
                novo.as_ref(),
                &cli::OpcoesDaSaida {
                    interessado: interessado.as_ref(),
                    com_relacionados: args.com_relacionados,
                    requisicoes: rede.feitas(),
                },
                indice,
            );
            Ok(())
        },
    ))
}

fn enviar_duplicacao<R: std::io::Read>(
    post: crate::formulario_web::SubmissaoDerivada,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    enviar: impl FnOnce(
        crate::formulario_web::SubmissaoDerivada,
        &str,
    ) -> Result<
        crate::formulario_web::RespostaDoPost<R>,
        crate::transporte::FalhaTransporte,
    >,
) -> anyhow::Result<crate::formulario_web::RespostaDoEnvio> {
    match crate::formulario_web::tentar_submissao_via(post, cookie, enviar) {
        Ok(resposta) => Ok(resposta),
        Err(crate::formulario_web::FalhaNaTentativa::AntesDoTransporte(erro)) => Err(erro.into()),
        Err(crate::formulario_web::FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Err(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)
                .into(),
        ),
        Err(crate::formulario_web::FalhaNaTentativa::AposChamarTransporte(erro)) => {
            Err(anyhow::Error::from(erro).context("DuplicacaoIncerta"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{conferir_formulario, ler_oferta, selecionar};
    use crate::instalacao::Instalacao;
    use crate::tela_html::HtmlServido;

    const TELA: &str = r#"<table id="tblDocumentos">
<tr><th>Documento</th><th></th><th>Nº SEI</th></tr>
<tr><td>Despacho</td><td><input type="checkbox" name="chkInfraItem0" value="013" checked></td><td>0013</td></tr>
<tr><td>Despacho</td><td><input type="checkbox" name="chkInfraItem1" value="13" checked></td><td>13</td></tr>
</table>"#;

    #[test]
    fn seleciona_por_numero_lexical_e_nao_por_nome() {
        let oferta = ler_oferta(&HtmlServido::de_teste(TELA)).unwrap();
        assert_eq!(selecionar(&oferta, "0013").unwrap().id, "013");
        assert_eq!(selecionar(&oferta, "13").unwrap().id, "13");
        assert_eq!(selecionar(&oferta, "13").unwrap().campo, "chkInfraItem1");
        assert!(selecionar(&oferta, "013").is_err());
    }

    #[test]
    fn seleciona_caixa_explicita_mesmo_desmarcada() {
        let tela = TELA.replace(" checked", "");
        let oferta = ler_oferta(&HtmlServido::de_teste(&tela)).unwrap();
        let escolhido = selecionar(&oferta, "0013").unwrap();
        assert_eq!(escolhido.campo, "chkInfraItem0");
        assert_eq!(escolhido.id, "013");
    }

    #[test]
    fn caixa_escolhida_precisa_ser_unica_no_formulario() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let action = format!(
            "controlador.php?acao=procedimento_duplicar&id_procedimento=1&infra_hash={}",
            "a".repeat(64)
        );
        let tela = format!("<form action='{action}'>{TELA}</form>");
        let html = HtmlServido::de_teste(&tela);
        let oferta = ler_oferta(&html).unwrap();
        let escolhido = selecionar(&oferta, "0013").unwrap();
        conferir_formulario(&instalacao, &html, "1", escolhido).unwrap();
        let duplicada = tela.replace("</form>", "<input name='chkInfraItem0' value='13'></form>");
        assert!(
            conferir_formulario(
                &instalacao,
                &HtmlServido::de_teste(&duplicada),
                "1",
                escolhido
            )
            .is_err()
        );
    }

    #[test]
    fn recusa_identidades_ambiguas() {
        for tela in [
            TELA.replace("value=\"13\"", "value=\"013\""),
            TELA.replace("<td>13</td>", "<td>0013</td>"),
            TELA.replace("chkInfraItem1", "chkInfraItem0"),
            TELA.replace("Nº SEI", "Outra coluna"),
            format!("{TELA}{TELA}"),
        ] {
            assert!(ler_oferta(&HtmlServido::de_teste(&tela)).is_err());
        }
    }
}

mod aceite;

#[cfg(test)]
mod acervo {
    use super::{ler_oferta, selecionar};
    use crate::cassette::acervo::gravacao;
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
    use crate::tela_html::HtmlServido;
    use std::path::{Path, PathBuf};

    #[test]
    #[ignore = "ZIP público conferido no cache; sem rede"]
    fn replay_de_processo_duplicar_oferta_pen1() {
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md");
        let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
            || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
            PathBuf::from,
        );
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, "pen1");
        let mut ofertas = 0;
        for r in gravacao::respostas(&original.json) {
            if r.operacao != "procedimento_duplicar" || r.metodo != "GET" || r.status != 200 {
                continue;
            }
            let html = HtmlServido::de_teste(&html_da_resposta(r.interacao).unwrap());
            if !html.as_str().contains("tblDocumentos") {
                continue;
            }
            let oferta = ler_oferta(&html).expect("oferta original");
            if let [primeiro, segundo, ..] = oferta.as_slice() {
                assert_ne!(primeiro.id, segundo.id);
                assert_ne!(primeiro.numero, segundo.numero);
                assert_ne!(primeiro.campo, segundo.campo);
                assert_eq!(selecionar(&oferta, &primeiro.numero).unwrap(), primeiro);
                assert_eq!(selecionar(&oferta, &segundo.numero).unwrap(), segundo);
                ofertas += 1;
            }
        }
        assert!(ofertas > 0, "nenhuma oferta original com dois documentos");
        println!("PEN1: {ofertas} ofertas originais com seleção lexical; sem POST");
    }

    #[test]
    #[ignore = "ZIP público conferido no cache; sem rede"]
    fn replay_de_processo_duplicar_aceite_pen1() {
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/pen1/processo-duplicar-pen1--edfdba8a1991.md");
        let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
            || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
            PathBuf::from,
        );
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let respostas = gravacao::respostas(&original.json);
        let aceites: Vec<_> = respostas
            .iter()
            .filter(|r| {
                r.operacao == "procedimento_duplicar" && r.metodo == "POST" && r.status == 200
            })
            .collect();
        let [aceite] = aceites.as_slice() else {
            panic!("PEN1: esperado um POST 200 de duplicação");
        };
        let origem = gravacao::id_procedimento(aceite.interacao).expect("identidade da origem");
        let html = HtmlServido::de_teste(&html_da_resposta(aceite.interacao).unwrap());
        let novo = super::aceite::id_novo(&instalacao, &html, &origem).expect("aceite PEN1");
        for operacao in ["procedimento_trabalhar", "procedimento_visualizar"] {
            assert!(
                respostas.iter().any(|r| {
                    r.passo > aceite.passo
                        && r.operacao == operacao
                        && r.metodo == "GET"
                        && r.status == 200
                        && gravacao::id_procedimento(r.interacao).as_deref() == Some(novo.as_str())
                }),
                "PEN1: falta GET posterior da identidade nova em {operacao}"
            );
        }
        println!("PEN1: POST 200 e GETs posteriores correlacionados; corpo do POST não comprovado");
    }
}
