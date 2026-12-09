use super::*;
use crate::cassette::acervo::gravacao as fonte;
use crate::transporte::testes_http::resposta_post;
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::collections::VecDeque;
use std::io::Cursor;
use std::path::{Path, PathBuf};

// Os bytes, status e MIME são originais; a query da requisição e o
// corpo POST não foram gravados. A conferência é de método/ação/rota,
// não de igualdade de requisições nem da data histórica consultada.
struct Gravado<'a> {
    json: &'a serde_json::Value,
    passos: VecDeque<fonte::Resposta<'a>>,
    pagina: usize,
    periodo: (DataCivil, DataCivil),
}

impl Gravado<'_> {
    fn proxima(
        &mut self,
        metodo: &str,
        url: &str,
    ) -> crate::formulario_web::RespostaDoPost<Cursor<Vec<u8>>> {
        let r = self.passos.pop_front().expect("requisição além do roteiro");
        assert_eq!(metodo, r.metodo, "passo {}", r.passo);
        let (rota, query) = url.split_once('?').expect("consulta da requisição");
        assert!(
            rota == fonte::url_sem_consulta(self.json, r.interacao),
            "rota divergente no passo {}",
            r.passo
        );
        assert!(
            query
                .split('&')
                .any(|p| p.strip_prefix("acao=") == Some(r.operacao)),
            "ação divergente no passo {}",
            r.passo
        );
        resposta_post(
            i32::try_from(r.status).unwrap(),
            &fonte::mime(r.interacao),
            fonte::corpo(r.interacao),
            None,
            fonte::localizacao(r.interacao).map(str::to_owned),
        )
    }
}

impl EnvioDoControle for Gravado<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        cookie: &str,
    ) -> Result<crate::formulario_web::RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        // O corpo gravado não existe; conferir a intenção da CLI contra
        // um oráculo independente, sem inferir igualdade com o POST real.
        let corpo = std::str::from_utf8(submissao.corpo()).expect("corpo URL encoded");
        let conferir = |nome: &str, esperado: &str| {
            let mut valores = corpo
                .split('&')
                .filter_map(|par| par.split_once('='))
                .filter(|(chave, _)| *chave == nome)
                .map(|(_, valor)| valor);
            assert!(
                valores.next() == Some(esperado) && valores.next().is_none(),
                "campo {nome} divergente ou repetido"
            );
        };
        match self.passos.front().expect("POST além do roteiro").operacao {
            "gerar_estatisticas_unidade" => {
                conferir("selOrgao", "");
                conferir(
                    "txtPeriodoDe",
                    &self.periodo.0.to_string().replace('/', "%2F"),
                );
                conferir(
                    "txtPeriodoA",
                    &self.periodo.1.to_string().replace('/', "%2F"),
                );
                conferir("sbmPesquisar", "Pesquisar");
            }
            "estatisticas_detalhar_unidade" => {
                self.pagina += 1;
                conferir("hdnInfraPaginaAtual", &self.pagina.to_string());
            }
            _ => panic!("POST inesperado no roteiro"),
        }
        Ok(self.proxima("POST", submissao.url()))
    }

    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        Ok(self.proxima("GET", url).resposta)
    }
}

fn roteiro<'a>(
    json: &'a serde_json::Value,
    inst: &Instalacao,
    detalhes: usize,
) -> (Gravado<'a>, Vec<ProcessoDoAcervo>) {
    let respostas = fonte::respostas(json);
    let detalhe = respostas
        .iter()
        .position(|r| r.operacao == "estatisticas_detalhar_unidade")
        .expect("detalhe original");
    // Só a última consulta estatística precede o detalhe.
    let relatorio = respostas[..detalhe]
        .iter()
        .rposition(|r| r.operacao == "gerar_estatisticas_unidade" && r.metodo == "POST")
        .expect("relatório original");
    let formulario = respostas[..relatorio]
        .iter()
        .rposition(|r| r.operacao == "gerar_estatisticas_unidade" && r.metodo == "GET")
        .expect("formulário original");
    let controle = respostas[..formulario]
        .iter()
        .rposition(|r| r.operacao == "procedimento_controlar" && r.metodo == "GET")
        .expect("Controle original");
    let html = crate::cassette::html_da_resposta(respostas[relatorio].interacao)
        .expect("relatório original");
    let (total, _) =
        total_do_resultado(&HtmlServido::de_teste(&html), inst).expect("TOTAL original");
    assert_eq!(
        respostas
            .iter()
            .filter(|r| r.operacao == "estatisticas_detalhar_unidade")
            .count(),
        detalhes
    );
    let mut esperados = Vec::new();
    let mut paginas = 0;
    for r in &respostas[detalhe..] {
        assert_eq!(r.operacao, "estatisticas_detalhar_unidade");
        assert_eq!(r.status, 200);
        assert_eq!(r.metodo, if paginas == 0 { "GET" } else { "POST" });
        let html = crate::cassette::html_da_resposta(r.interacao).expect("detalhe original");
        let pagina = super::detalhe(&HtmlServido::de_teste(&html)).expect("página original");
        conferir_pagina(&pagina, total, esperados.len(), paginas == 0)
            .expect("primeira travessia contínua");
        esperados.extend(pagina.processos);
        paginas += 1;
        if esperados.len() == total {
            break;
        }
    }
    assert_eq!(esperados.len(), total);
    println!(
        "páginas={paginas} detalhes_posteriores={}",
        detalhes - paginas
    );
    let mut passos = VecDeque::new();
    for r in respostas {
        if [controle, formulario, relatorio].contains(&r.passo)
            || (detalhe..detalhe + paginas).contains(&r.passo)
        {
            assert_eq!(r.status, 200, "passo {}", r.passo);
            passos.push_back(r);
        }
    }
    assert_eq!(passos.len(), paginas + 3);
    (
        Gravado {
            json,
            passos,
            pagina: 0,
            periodo: (
                DataCivil::new(2024, 2, 29).unwrap(),
                DataCivil::new(2024, 2, 29).unwrap(),
            ),
        },
        esperados,
    )
}

#[test]
#[ignore = "acervo original: exige ZIPs verificados no cache"]
fn acervo_detalhe_original_fluxo() {
    use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};

    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for (nome, revisao, detalhes, conhecido) in [
        ("unb", "74b641c4a8a1", 1, Some((21, 1))),
        ("pen1", "5c557e93a6ce", 8, Some((305, 7))),
        ("pen2", "c64c576f9a9a", 15, Some((685, 14))),
        ("pen3", "16097c7cc146", 7, None),
        ("pen4", "0d47ebcf5ebc", 7, None),
        ("ufrj", "5d94a0dca37b", 5, None),
        ("go", "c43eb268ad0d", 172, None),
    ] {
        let card = raiz
            .join(nome)
            .join(format!("unidade-estatisticas-acervo-{nome}--{revisao}.md"));
        let arquivo = crate::cassette::archive_filename(&card).expect("card OKF");
        let zip = ZipDoAcervo::ler(&cache.join(&arquivo)).expect("ZIP original");
        let conferida =
            conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade do original");
        assert_eq!(conferida.instalacao, nome);
        let inst = fonte::instalacao(&conferida.json).expect("instalação original");
        println!("{nome}: original");
        let (gravado, esperados) = roteiro(&conferida.json, &inst, detalhes);
        let requisicoes = gravado.passos.len();
        let total = esperados.len();
        let mut envio = EnvioContado::novo(gravado);

        let data = DataCivil::new(2024, 2, 29).unwrap();
        let resultado = com_sessao_replay(&inst, nome, None, |sessao, _| {
            ler_via(sessao, None, data, &Colheita::nenhuma(), &mut envio)
        });

        let (_, processos) = resultado.unwrap_or_else(|_| panic!("{nome}: fluxo recusado"));
        assert!(envio.interno.passos.is_empty(), "{nome}: roteiro restante");
        assert_eq!(envio.total(), requisicoes, "{nome}");
        assert_eq!(processos.len(), total, "{nome}");
        assert!(processos == esperados, "{nome}: linhas divergentes");
        let distintos = processos
            .iter()
            .map(|p| p.processo.as_str())
            .collect::<std::collections::HashSet<_>>()
            .len();
        if let Some((n, p)) = conhecido {
            assert_eq!(total, n, "{nome}");
            assert_eq!(distintos, n, "{nome}");
            assert_eq!(requisicoes, p + 3, "{nome}");
        }
        println!("{nome}: fluxo={total} distintos={distintos} requisições={requisicoes}");
    }
}

fn com_sessao_replay<T>(
    inst: &Instalacao,
    nome: &str,
    controle_original: Option<&str>,
    executar: impl FnOnce(&ReferenciasDaSessao, &Colheita<'_>) -> T,
) -> T {
    use crate::arquivo_privado::{Politica, gravar};
    // URL inicial e cookie sintéticos, nunca enviados à rede.
    let origem = inst.url_base();
    let url = format!(
        "{origem}/controlador.php?acao=procedimento_controlar&infra_hash={}",
        "a".repeat(64)
    );
    let pasta = std::env::temp_dir().join(format!(
        "ies-acervo-replay-{}-{nome}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&pasta).unwrap();
    for (arquivo, valor) in [
        ("url", controle_original.unwrap_or(&url)),
        ("origem", origem.as_str()),
        ("cookie", "PHPSESSID=SINTETICO"),
    ] {
        gravar(
            &pasta.join(arquivo),
            valor.as_bytes(),
            Politica::exclusiva().diretorio_do_ies(),
        )
        .unwrap();
    }
    let sessao = ReferenciasDaSessao::ler(
        &pasta.join("url"),
        &pasta.join("origem"),
        &pasta.join("cookie"),
    )
    .unwrap();
    let indice = crate::indice_local::IndiceLocal::em(pasta.join("indice/acervo.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = executar(&sessao, &colheita);
    std::fs::remove_dir_all(pasta).unwrap();
    resultado
}

#[test]
#[ignore = "requer os ZIPs verificados de UnB, GO e UFRJ no IES_ACERVO_CACHE"]
fn replay_unidade_estatisticas_agregadas() {
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};

    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let data = DataCivil::new(2026, 10, 12).unwrap();
    for (nome, revisao, esperado) in [
        (
            "unb",
            "74b641c4a8a1",
            (3, 24, 3, 21, "21h 1s", Some(4), Some(1)),
        ),
        (
            "go",
            "c43eb268ad0d",
            (17, 8534, 6, 8528, "23h 59m 41s", Some(6), None),
        ),
        (
            "ufrj",
            "5d94a0dca37b",
            (3, 195, 3, 192, "23h 51m 59s", None, None),
        ),
    ] {
        let card = raiz
            .join(nome)
            .join(format!("unidade-estatisticas-acervo-{nome}--{revisao}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(captura.instalacao, nome);
        let instalacao = fonte::instalacao(&captura.json).unwrap();
        let mut passos = fonte::respostas(&captura.json).into_iter().take(3);
        let mut roteiro = VecDeque::new();
        for (metodo, acao) in [
            ("GET", "procedimento_controlar"),
            ("GET", "gerar_estatisticas_unidade"),
            ("POST", "gerar_estatisticas_unidade"),
        ] {
            let resposta = passos.next().expect("resposta original");
            assert_eq!(
                (resposta.metodo, resposta.operacao, resposta.status),
                (metodo, acao, 200)
            );
            roteiro.push_back(resposta);
        }
        let url_controle = roteiro.front().unwrap().interacao["response"]["url"]
            .as_str()
            .expect("URL original do Controle");
        let mut envio = Gravado {
            json: &captura.json,
            passos: roteiro,
            pagina: 0,
            periodo: (data, data),
        };
        let tela = com_sessao_replay(&instalacao, nome, Some(url_controle), |sessao, colheita| {
            let (_, _, tela) = consultar_via(sessao, None, (data, data), colheita, &mut envio)
                .unwrap_or_else(|_| panic!("{nome}: consulta fria recusada"));
            assert!(envio.passos.is_empty());
            envio.passos = fonte::respostas(&captura.json)
                .into_iter()
                .skip(1)
                .take(2)
                .collect();
            let (_, _, quente) = consultar_via(sessao, None, (data, data), colheita, &mut envio)
                .unwrap_or_else(|_| panic!("{nome}: consulta indexada recusada"));
            assert!(envio.passos.is_empty());
            assert!(
                tela.html.as_str() == quente.html.as_str(),
                "{nome}: relatório divergente"
            );
            tela
        });
        let resumo = crate::unidade_estatisticas::ler(&tela.html, (data, data))
            .unwrap_or_else(|e| panic!("{nome}: {e}"));
        assert_eq!(
            (
                resumo.processos_gerados,
                resumo.processos_com_tramitacao,
                resumo.andamentos_fechados,
                resumo.andamentos_abertos,
                resumo.tempo_medio_de_tramitacao.as_str(),
                resumo.documentos_gerados,
                resumo.documentos_externos,
            ),
            esperado,
            "{nome}"
        );
    }
}
