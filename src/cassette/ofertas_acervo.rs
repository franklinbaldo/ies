//! Frequência de GETs repetidos em respostas originais, sem emitir URLs.
use super::acervo::gravacao;
use super::{ZipDoAcervo, archive_filename, campo, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const LEITURAS: [&str; 14] = [
    "acesso_externo_gerenciar",
    "acompanhamento_listar",
    "andamento_marcador_gerenciar",
    "andamento_situacao_gerenciar",
    "assinatura_externa_gerenciar",
    "comentario_listar",
    "documento_versao_listar",
    "grupo_bloco_listar",
    "grupo_contato_listar",
    "grupo_email_listar",
    "painel_controle_visualizar",
    "procedimento_consultar_historico",
    "protocolo_ciencia_listar",
    "publicacao_listar",
];

#[derive(Default)]
struct Contagem {
    gets: usize,
    com_escopo: usize,
    repetidos: usize,
    repetidos_sem_arvore: usize,
}

fn lotes_do_acervo(raiz: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut lotes = BTreeMap::<_, Vec<_>>::new();
    for sigla in ["unb", "ufrj", "go", "pen1", "pen2", "pen3", "pen4"] {
        for entrada in std::fs::read_dir(raiz.join(sigla)).expect("cartões da instalação") {
            let caminho = entrada.expect("cartão legível").path();
            if caminho.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let carta = std::fs::read_to_string(&caminho).expect("cartão em UTF-8");
            if campo(&carta, "type") != Some("Cassette") {
                continue;
            }
            let lote = archive_filename(&caminho).expect("ZIP do cartão");
            lotes.entry(lote).or_default().push(caminho);
        }
    }
    lotes
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn escopo_e_assinatura(url: &str, acao: &str) -> bool {
    url.split_once('?')
        .and_then(|(_, consulta)| ConsultaDoControlador::ler(consulta).ok())
        .is_some_and(|consulta| {
            consulta.sem_chaves_repetidas()
                && consulta.acao() == Ok(acao)
                && consulta.unico("infra_unidade_atual").is_ok_and(decimal)
                && consulta.unico("infra_hash").is_ok_and(|hash| {
                    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
}

fn contar(json: &serde_json::Value, totais: &mut BTreeMap<&'static str, Contagem>) {
    let mut rodada_da_arvore = 0;
    let mut vistas = BTreeMap::new();
    for passo in gravacao::respostas(json) {
        if passo.metodo != "GET" || passo.status != 200 {
            continue;
        }
        if matches!(
            passo.operacao,
            "procedimento_visualizar" | "arvore_visualizar"
        ) {
            rodada_da_arvore += 1;
        }
        let Some(acao) = LEITURAS.into_iter().find(|acao| *acao == passo.operacao) else {
            continue;
        };
        let total = totais.entry(acao).or_default();
        total.gets += 1;
        let Some(url) = passo.interacao["response"]["url"].as_str() else {
            continue;
        };
        if !escopo_e_assinatura(url, acao) {
            continue;
        }
        total.com_escopo += 1;
        if let Some(anterior) = vistas.insert((acao, url), rodada_da_arvore) {
            total.repetidos += 1;
            total.repetidos_sem_arvore += usize::from(anterior == rodada_da_arvore);
        }
    }
}

#[test]
#[ignore = "requer ZIPs originais verificados em IES_ACERVO_CACHE"]
fn replay_audita_urls_assinadas_repetidas_no_acervo() {
    let acervo = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let mut totais = BTreeMap::new();
    let mut conferidas = 0;
    let mut sem_prova = BTreeMap::<String, usize>::new();
    for (nome, caminhos) in lotes_do_acervo(&raiz) {
        let zip = match ZipDoAcervo::ler(&acervo.join(nome)) {
            Ok(zip) => zip,
            Err(erro) => {
                *sem_prova.entry(erro).or_default() += caminhos.len();
                continue;
            }
        };
        for caminho in caminhos {
            match conferir_cassette_ate(&caminho, &zip, 120_000_000) {
                Ok(cassette) => {
                    contar(&cassette.json, &mut totais);
                    conferidas += 1;
                }
                Err(erro) => *sem_prova.entry(erro).or_default() += 1,
            }
        }
    }
    println!("Cassettes verificadas: {conferidas}; sem verificação: {sem_prova:?}");
    println!("ação | GET 200 | unidade e assinatura | URL repetida | repetida sem GET de árvore");
    for acao in LEITURAS {
        let c = totais.remove(acao).unwrap_or_default();
        println!(
            "{acao} | {} | {} | {} | {}",
            c.gets, c.com_escopo, c.repetidos, c.repetidos_sem_arvore
        );
    }
    assert!(conferidas > 0, "nenhuma cassette verificada");
}
