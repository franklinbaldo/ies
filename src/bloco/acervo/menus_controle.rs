use super::*;
use crate::bloco::ErroBloco;
use crate::cassette::acervo::gravacao;
use crate::consulta_do_controlador::id_decimal;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Recusas {
    html_ou_forma: u64,
    escopo_controle: u64,
    escopo_menu: u64,
    forma_menu: u64,
}

#[test]
#[ignore = "diagnóstico temporário; lê os ZIPs verificados do acervo no runner"]
fn diagnostico_de_ofertas_dos_menus_de_bloco_no_controle_original() {
    let mut por_instalacao: BTreeMap<String, [u64; 4]> = BTreeMap::new();
    let mut recusas = Recusas::default();
    let mut parciais = BTreeSet::new();
    let mut ausencias = 0u64;
    let mut relevantes = 0u64;

    let lidos = crate::cassette::acervo::percorrer(
        &["procedimento_controlar"],
        |nome, instalacao, json| {
            let respostas = gravacao::respostas(json);
            if !respostas.iter().any(|r| {
                r.status == 200
                    && matches!(
                        r.operacao,
                        "bloco_assinatura_listar" | "bloco_interno_listar" | "bloco_reuniao_listar"
                    )
            }) {
                return;
            }
            relevantes += 1;
            let Some(instalacao_url) = gravacao::instalacao(json) else {
                recusas.escopo_controle += 1;
                return;
            };
            for resposta in respostas
                .iter()
                .filter(|r| r.operacao == "procedimento_controlar" && r.status == 200)
            {
                let html = match crate::cassette::html_da_resposta(resposta.interacao) {
                    Ok(html) => HtmlServido::de_teste(&html),
                    Err(_) => {
                        recusas.html_ou_forma += 1;
                        continue;
                    }
                };
                if crate::controle_reconhecido::unidade_do_controle(&html).is_err() {
                    recusas.html_ou_forma += 1;
                    continue;
                }
                let Some(url_controle) = resposta.interacao["response"]["url"].as_str() else {
                    recusas.escopo_controle += 1;
                    continue;
                };
                let (Ok(sistema), Ok(unidade_id)) = (
                    id_decimal(url_controle, "infra_sistema"),
                    id_decimal(url_controle, "infra_unidade_atual"),
                ) else {
                    recusas.escopo_controle += 1;
                    continue;
                };

                let mut ofertas = 0usize;
                let mut recusada = false;
                let mut ausentes = 0u64;
                for tipo in TipoBloco::TODOS {
                    match super::super::link_do_menu(&instalacao_url, url_controle, &html, tipo) {
                        Ok(url) => {
                            if id_decimal(&url, "infra_sistema").is_ok_and(|id| id == sistema)
                                && id_decimal(&url, "infra_unidade_atual")
                                    .is_ok_and(|id| id == unidade_id)
                            {
                                ofertas += 1;
                            } else {
                                recusas.escopo_menu += 1;
                                recusada = true;
                            }
                        }
                        Err(ErroBloco::LinkDeBlocosAusente) => ausentes += 1,
                        Err(_) => {
                            recusas.forma_menu += 1;
                            recusada = true;
                        }
                    }
                }
                if recusada {
                    continue;
                }
                ausencias += ausentes;
                por_instalacao.entry(instalacao.to_owned()).or_default()[ofertas] += 1;
                if ofertas < 3 {
                    parciais.insert((instalacao.to_owned(), nome.to_owned(), ofertas));
                }
            }
        },
    );

    println!(
        "Cassettes verificadas lidas: {lidos}; cassettes de blocos com Controle: {relevantes}"
    );
    println!("Controles reconhecidos por ofertas válidas, por instalação:");
    for instalacao in crate::cassette::acervo::INSTALACOES {
        let contagem = por_instalacao.get(instalacao).copied().unwrap_or([0; 4]);
        println!(
            "{instalacao}: 0={} 1={} 2={} 3={}",
            contagem[0], contagem[1], contagem[2], contagem[3]
        );
    }
    println!(
        "Recusas separadas: forma_controle={} escopo_controle={} escopo_menu={} forma_menu={}; ausências explícitas de menu={ausencias}",
        recusas.html_ou_forma, recusas.escopo_controle, recusas.escopo_menu, recusas.forma_menu,
    );
    println!("Controles parciais reconhecidos (instalação, cenário, número de ofertas):");
    for (instalacao, nome, ofertas) in parciais {
        println!("{instalacao} {nome}: {ofertas}");
    }
    assert!(relevantes > 0, "nenhuma cassette de blocos com Controle");
}
