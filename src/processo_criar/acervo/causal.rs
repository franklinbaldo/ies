//! Cadeia causal de criação observada na cassette de marcadores de Goiás.
//! O acervo preserva respostas e redirecionamento, mas não o corpo enviado.
use super::{Path, PathBuf, ZipDoAcervo, conferir_cassette_ate, gravacao, html_da_resposta};
use crate::arvore_processo::{
    ler_arvore, ler_link_das_propriedades, ler_tela_do_processo, nup_declarado_na_arvore,
};
use crate::dominio::{NivelDeAcesso, NivelDeCriacao};
use crate::instalacao::Instalacao;
use crate::processo_criar_cadastro::conferir_cadastro;
use crate::propriedades_processo::{PropriedadesLidas, ler_propriedades};
use crate::tela_html::HtmlServido;
use iesei::banco_cassettes::{self, ControleResumido};
use iesei::criacao_processo::{self, TipoDeProcesso};
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};

use super::super::links::retorno_da_criacao;

const CENARIO: &str = "cassette-go-criacao-causal";

fn conferir_arvore(html: &HtmlServido, id: &str) -> String {
    let nup = nup_declarado_na_arvore(html).expect("NUP declarado na raiz da árvore");
    assert!(
        ler_arvore(html, &nup, id).is_ok(),
        "árvore confirma o ID do 302 e o NUP"
    );
    nup
}

fn resposta_http(
    banco: &Connection,
    origem: &Instalacao,
    metodo: &str,
    alvo: &str,
    corpo: &str,
) -> String {
    std::thread::scope(|s| {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let endereco = listener.local_addr().unwrap();
        let cliente = s.spawn(move || {
            let mut fluxo = TcpStream::connect(endereco).unwrap();
            write!(
                fluxo,
                "{metodo} {alvo} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{corpo}",
                corpo.len(),
            )
            .unwrap();
            fluxo.shutdown(Shutdown::Write).unwrap();
            let mut resposta = String::new();
            fluxo.read_to_string(&mut resposta).unwrap();
            resposta
        });
        let (mut fluxo, _) = listener.accept().unwrap();
        anti_ies::atender_http(&mut fluxo, Some((banco, origem, CENARIO))).unwrap();
        drop(fluxo);
        cliente.join().unwrap()
    })
}

fn html_de_anti_ies(banco: &Connection, origem: &Instalacao, url: &str) -> HtmlServido {
    let alvo = url
        .strip_prefix("https://sei.test")
        .expect("origem da bancada");
    let bruta = resposta_http(banco, origem, "GET", alvo, "");
    assert!(bruta.starts_with("HTTP/1.1 200 "));
    let (_, html) = bruta.split_once("\r\n\r\n").unwrap();
    HtmlServido::de_teste(html)
}

fn conferir_anti_ies(observado: &PropriedadesLidas, tipo: &TipoDeProcesso, unidade: &str) {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova(unidade).unwrap(),
            recebidos: vazia.clone(),
            gerados: vazia,
        },
    )
    .unwrap();
    criacao_processo::registrar(&banco, &origem, CENARIO, tipo).unwrap();

    // O corpo é reconstruído com os campos do simulador. A especificação
    // vem da releitura original, não de um corpo POST que não foi gravado.
    let assunto = format!("{}±{}", tipo.id_assunto, tipo.assunto);
    let mut corpo = form_urlencoded::Serializer::new(String::new());
    corpo.extend_pairs([
        ("hdnIdTipoProcedimento", tipo.id.as_str()),
        ("txtDescricao", observado.especificacao.as_str()),
        ("hdnFlagProcedimentoCadastro", "2"),
        ("rdoNivelAcesso", "0"),
        ("hdnAssuntos", assunto.as_str()),
    ]);
    let alvo = "/sei/controlador.php?acao=procedimento_gerar";
    let post = resposta_http(&banco, &origem, "POST", alvo, &corpo.finish());
    assert!(post.starts_with("HTTP/1.1 302 "));
    let location = post
        .lines()
        .find_map(|linha| linha.strip_prefix("Location: "))
        .expect("302 com Location");
    let (url, id) = retorno_da_criacao(&origem, location, "https://sei.test/sei/controlador.php")
        .expect("redirecionamento causal do anti-IES");
    let trabalho = html_de_anti_ies(&banco, &origem, &url);
    let tela = ler_tela_do_processo(&origem, &trabalho, &id, Some(unidade)).unwrap();
    let arvore = html_de_anti_ies(&banco, &origem, tela.arvore.as_str());
    let nup = conferir_arvore(&arvore, &id);
    let endereco = ler_link_das_propriedades(&origem, &arvore, &id)
        .unwrap()
        .expect("barra do novo processo oferece as suas propriedades");
    let propriedades = html_de_anti_ies(&banco, &origem, endereco.as_str());
    let relido = ler_propriedades(&propriedades, &nup, &id, endereco.fonte).unwrap();
    assert!(relido.id_tipo == observado.id_tipo);
    assert!(relido.tipo == observado.tipo);
    assert!(relido.especificacao == observado.especificacao);
    assert_eq!(relido.nivel_de_acesso, observado.nivel_de_acesso);
    let persistido = criacao_processo::ler_criado(&banco, &origem, CENARIO, &id)
        .unwrap()
        .expect("identidade que o POST persistiu");
    assert_eq!(persistido.nup, nup);
}

#[test]
#[ignore = "cassette de Goiás no IES_ACERVO_CACHE; apenas HTTP loopback"]
fn replay_de_criacao_causal_go() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/marcador-escritas-go--7c45b39d550f.md");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let zip = ZipDoAcervo::ler(&cache.join("todos-sei-cassettes-go.zip")).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let orig = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let conferir_passo = |numero: usize, metodo, operacao, status| {
        let resposta = passos.get(numero - 1).expect("passo publicado");
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            (metodo, operacao, status)
        );
        resposta.interacao
    };
    let html_de = |passo| HtmlServido::de_teste(&html_da_resposta(passo).unwrap());
    let controle = html_de(conferir_passo(1, "GET", "procedimento_controlar", 200));
    let unidade = crate::unidade_atual_cli::unidade_validada(&controle).unwrap();
    let cadastro = html_de(conferir_passo(4, "GET", "procedimento_gerar", 200));
    let post = conferir_passo(5, "POST", "procedimento_gerar", 302);
    let (_, id) = retorno_da_criacao(
        &orig,
        gravacao::localizacao(post).expect("Location original"),
        &gravacao::url_sem_consulta(&captura.json, post),
    )
    .expect("redirecionamento causal original");
    let trabalho = conferir_passo(6, "GET", "procedimento_trabalhar", 200);
    assert_eq!(
        gravacao::id_procedimento(trabalho).as_deref(),
        Some(id.as_str())
    );
    let tela = ler_tela_do_processo(&orig, &html_de(trabalho), &id, Some(&unidade)).unwrap();
    let arvore = conferir_passo(7, "GET", "procedimento_visualizar", 200);
    assert_eq!(
        gravacao::id_procedimento(arvore).as_deref(),
        Some(id.as_str())
    );
    assert!(
        crate::consulta_do_controlador::id_decimal(tela.arvore.as_str(), "id_procedimento")
            .is_ok_and(|v| v == id)
    );
    let arvore = html_de(arvore);
    let nup = conferir_arvore(&arvore, &id);
    let endereco = ler_link_das_propriedades(&orig, &arvore, &id)
        .unwrap()
        .expect("oferta na árvore original");
    let propriedades = conferir_passo(31, "GET", "procedimento_alterar", 200);
    // A captura intermediária manipula marcadores, mas não regrava o cadastro.
    assert!(passos[5..30].iter().all(|passo| {
        passo.metodo != "POST"
            || !matches!(
                passo.operacao,
                "procedimento_alterar" | "procedimento_gerar"
            )
    }));
    assert_eq!(
        gravacao::id_procedimento(propriedades).as_deref(),
        Some(id.as_str())
    );
    let observado = ler_propriedades(&html_de(propriedades), &nup, &id, endereco.fonte).unwrap();
    assert_eq!(observado.nivel_de_acesso, NivelDeAcesso::Publico);
    let cadastro =
        conferir_cadastro(&cadastro, &observado.id_tipo, NivelDeCriacao::Publico).unwrap();
    let tipo = TipoDeProcesso {
        id: cadastro.id_tipo,
        nome: observado.tipo.clone(),
        id_assunto: cadastro.id_assunto,
        assunto: cadastro.assunto,
    };
    conferir_anti_ies(&observado, &tipo, &unidade);
}
