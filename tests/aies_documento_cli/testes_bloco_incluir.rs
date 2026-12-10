//! BDD-381-01 (#381): prévia de inclusão de documento em bloco de assinatura.
//! CLI real → TLS local → anti-IES → SQLite. Hipótese sintética derivada do
//! card `bloco-incluir-anotar-retirar-unb` (barra do documento com
//! `bloco_escolher`; `frmBlocoEscolher` com `selBloco` e caixas por número
//! SEI); não valida equivalência ao SEI de treinamento.
use super::*;
use iesei::bloco_detalhe::{self, Detalhe, Item};
use iesei::blocos::{self, Linha as LinhaBloco, Pagina, Tipo};

const BLOCO: &str = "2195";

/// Documento 42 (DOC) disponível; bloco 2195 de assinatura sem DOC.
fn preparar(pasta: &Pasta) {
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO.into(),
                estado: "Gerado".into(),
                descricao: "Despachos de teste".into(),
            }],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            numero: BLOCO.into(),
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: "00001.000002/2026-02".into(),
                documento: Some("0011600".into()),
                tipo: Some("Ofício".into()),
                anotacoes: String::new(),
            }],
        },
    )
    .unwrap();
}

#[test]
fn bdd_381_01_previa_documental_sem_incluir() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    // Documento até a árvore, tela de escolha do bloco; Controle, lista e
    // detalhe do bloco. Nenhum POST de inclusão.
    let saida = executar(
        &pasta,
        &["--json", "bloco", "incluir", BLOCO, "--documento", DOC],
        REQUISICOES_DA_PREVIA,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    let previa = json(&saida);
    assert_eq!(previa["bloco"], BLOCO);
    assert_eq!(previa["tipo_bloco"], "assinatura");
    assert_eq!(previa["alvo"]["documento"], DOC);
    assert_eq!(previa["presente_antes"], false);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    assert_eq!(previa["presente_depois"], false);

    // Nova execução no MESMO SQLite da prévia: o bloco continua sem DOC.
    let lido = executar(&pasta, &["--json", "bloco", BLOCO], 3);
    assert_eq!(lido.status.code(), Some(0));
    let itens = json(&lido)["bloco"]["itens"].clone();
    assert!(
        itens
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["documento"] != DOC),
        "{itens}"
    );

    // Consulta direta ao mesmo arquivo: o detalhe guardado é o semeado.
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 0, false);
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .expect("bloco semeado");
    assert_eq!(detalhe.total, 1);
    assert_eq!(detalhe.itens.len(), 1);
    assert_eq!(detalhe.itens[0].documento.as_deref(), Some("0011600"));
}

/// BDD-381-03: pertencimento comprovado antes da confirmação.
/// A presença não depende da oferta de inclusão; o estado vem do SQLite.
fn preparar_documento_ja_incluido(pasta: &Pasta) {
    preparar(pasta);
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            numero: BLOCO.into(),
            tipo: Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            itens: vec![
                Item {
                    processo: "00001.000002/2026-02".into(),
                    documento: Some("0011600".into()),
                    tipo: Some("Ofício".into()),
                    anotacoes: String::new(),
                },
                Item {
                    processo: "00001.000001/2026-01".into(),
                    documento: Some(DOC.into()),
                    tipo: Some("Despacho".into()),
                    anotacoes: String::new(),
                },
            ],
        },
    )
    .unwrap();
}

#[test]
fn bdd_381_03_idempotencia_sem_nova_escrita() {
    let pasta = Pasta::nova();
    preparar_documento_ja_incluido(&pasta);
    // Mesmo quando a árvore oferece incluir, a CLI consulta primeiro o
    // pertencimento específico e encerra sem tela adicional ou POST.
    let saida = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO,
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_SEM_ACAO,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    let retorno = json(&saida);
    assert_eq!(retorno["presente_antes"], true);
    assert_eq!(retorno["confirmado"], true);
    assert_eq!(retorno["alterado"], false);
    assert_eq!(retorno["presente_depois"], true);

    // Outra execução e o banco provam ausência de duplicação.
    let leitura = executar(&pasta, &["--json", "bloco", BLOCO], 3);
    let itens = json(&leitura)["bloco"]["itens"].as_array().unwrap().clone();
    assert_eq!(itens.iter().filter(|i| i["documento"] == DOC).count(), 1);
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 2);

    let humana = executar(
        &pasta,
        &["bloco", "incluir", BLOCO, "--documento", DOC, "--confirmar"],
        REQUISICOES_SEM_ACAO,
    );
    assert_eq!(humana.status.code(), Some(0));
    let texto = String::from_utf8_lossy(&humana.stdout);
    assert!(texto.contains("já está no bloco"), "{texto}");
    assert!(!texto.contains("repita com --confirmar"), "{texto}");
}

/// Abertura do documento (pesquisa e árvore) + três GETs do detalhe;
/// a tela de escolha nem chega a ser solicitada.
const REQUISICOES_SEM_ACAO: usize = REQUISICOES_DA_PREVIA - 1;

/// Contraprova técnica do BDD-381-03: presença em A não implica
/// ausência da ação de incluir no B. Cada bloco tem seu pertencimento.
#[test]
fn bdd_381_03_documento_em_a_pode_ser_incluido_em_b() {
    let pasta = Pasta::nova();
    preparar_documento_ja_incluido(&pasta);
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    let outro_bloco = "2196";
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            linhas: vec![
                LinhaBloco {
                    numero: BLOCO.into(),
                    estado: "Gerado".into(),
                    descricao: "Bloco A".into(),
                },
                LinhaBloco {
                    numero: outro_bloco.into(),
                    estado: "Gerado".into(),
                    descricao: "Bloco B".into(),
                },
            ],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            numero: outro_bloco.into(),
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: "00001.000002/2026-02".into(),
                documento: Some("0011600".into()),
                tipo: Some("Ofício".into()),
                anotacoes: String::new(),
            }],
        },
    )
    .unwrap();
    drop(banco);

    // DOC está em A, porém não em B. A CLI deve oferecer e executar a
    // inclusão em B, preservando A, no mesmo SQLite e sem retry.
    let saida = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            outro_bloco,
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_DA_PREVIA + 3,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    let resultado = json(&saida);
    assert_eq!(resultado["presente_antes"], false);
    assert_eq!(resultado["alterado"], true);
    assert_eq!(resultado["presente_depois"], true);

    for bloco in [BLOCO, outro_bloco] {
        let leitura = executar(&pasta, &["--json", "bloco", bloco], 3);
        assert_eq!(leitura.status.code(), Some(0));
        let itens = json(&leitura)["bloco"]["itens"].as_array().unwrap().clone();
        assert_eq!(
            itens.iter().filter(|item| item["documento"] == DOC).count(),
            1,
            "bloco={bloco}: {itens:?}"
        );
    }
    let (banco, instalacao) = estado(&caminho, true, 0, false);
    for bloco in [BLOCO, outro_bloco] {
        let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, bloco)
            .unwrap()
            .unwrap();
        assert_eq!(
            detalhe
                .itens
                .iter()
                .filter(|item| item.documento.as_deref() == Some(DOC))
                .count(),
            1,
        );
    }
}

/// O bloco 7737 existe somente na lista de blocos internos. A forma
/// documental não pode interpretá-lo como assinatura ou disparar POST.
#[test]
fn bdd_381_03_recusa_bloco_de_tipo_inadequado_sem_inclusao() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Interno,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: "7737".into(),
                estado: "Gerado".into(),
                descricao: "Bloco interno".into(),
            }],
        },
    )
    .unwrap();
    drop(banco);
    // Quatro leituras da identidade do DOC e dois GETs da listagem de
    // assinatura: a recusa impede formulário e qualquer POST mutador.
    let saida = executar(
        &pasta,
        &[
            "bloco",
            "incluir",
            "7737",
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_SEM_ACAO - 1,
    );
    assert_eq!(
        saida.status.code(),
        Some(1),
        "stdout={}; stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    // Controle, listas de assinatura e interno, detalhe: quatro GETs.
    let consulta = executar(&pasta, &["--json", "bloco", BLOCO], 4);
    assert_eq!(consulta.status.code(), Some(0));
    let itens = json(&consulta)["bloco"]["itens"]
        .as_array()
        .unwrap()
        .clone();
    assert!(itens.iter().all(|item| item["documento"] != DOC));
}

/// Pesquisa, Controle até a árvore do documento, tela de escolha; Controle,
/// lista e detalhe do bloco.
const REQUISICOES_DA_PREVIA: usize = 8;

/// BDD-381-02: única confirmação oferecida, aceita e comprovada no mesmo
/// SQLite; o segundo comando lê o estado produzido pelo primeiro.
#[test]
fn bdd_381_02_inclusao_documental_causal_e_persistente() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let saida = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO,
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_DA_PREVIA + 3, // um POST e dois GETs frescos da releitura
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    let incluido = json(&saida);
    assert_eq!(incluido["confirmado"], true);
    assert_eq!(incluido["presente_antes"], false);
    assert_eq!(incluido["presente_depois"], true);
    assert_eq!(incluido["alterado"], true);

    let consulta = executar(&pasta, &["--json", "bloco", BLOCO], 3);
    assert_eq!(consulta.status.code(), Some(0));
    let itens = json(&consulta)["bloco"]["itens"].clone();
    assert_eq!(
        itens
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["documento"] == DOC)
            .count(),
        1,
        "documento não persistiu no mesmo SQLite: {itens}"
    );
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 0, false);
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .expect("bloco publicado");
    assert_eq!(detalhe.total, 2);
    assert_eq!(
        detalhe
            .itens
            .iter()
            .filter(|i| i.documento.as_deref() == Some(DOC))
            .count(),
        1
    );
}

/// O formulário oferece dois documentos: a primeira caixa vem marcada,
/// mas DOC é a segunda. Só DOC pode chegar ao bloco (mesmo SQLite).
#[test]
fn bdd_381_02_caixa_posterior_nao_inclui_documento_vizinho() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 0, false);
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao,
            id_documento: "41".into(),
            id_procedimento: "7".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: "0011518".into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Ana".into(),
                unidade: "TESTE".into(),
                modificacao: "01/11/2026".into(),
                html_corpo: "<p>Documento anterior</p>".into(),
            }],
        },
    )
    .unwrap();
    drop(banco);
    let saida = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            BLOCO,
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_DA_PREVIA + 3,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={}; stdout={}",
        String::from_utf8_lossy(&saida.stderr),
        String::from_utf8_lossy(&saida.stdout)
    );
    assert_eq!(json(&saida)["alterado"], true);
    let leitura = executar(&pasta, &["--json", "bloco", BLOCO], 3);
    assert_eq!(leitura.status.code(), Some(0));
    let relido = json(&leitura);
    let itens = relido["bloco"]["itens"].as_array().unwrap();
    assert_eq!(itens.iter().filter(|i| i["documento"] == DOC).count(), 1);
    assert_eq!(
        itens.iter().filter(|i| i["documento"] == "0011518").count(),
        0
    );
    let (banco, instalacao) = estado(&caminho, true, 0, false);
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 2);
}

// Composição de duas capacidades existentes: nenhuma semeadura do novo ID.
#[test]
fn criar_e_incluir_documento_no_bloco_novo_mesmo_sqlite() {
    let pasta = Pasta::nova();
    preparar(&pasta);
    // O Controle desta bancada publica ids numéricos; a lista escopada permite
    // reler após a criação sem uma segunda descoberta pelo Controle.
    let criado = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "criar",
            "--descricao",
            "Novo bloco",
            "--confirmar",
        ],
        5,
    );
    assert_eq!(criado.status.code(), Some(0));
    let recibo = json(&criado);
    let novo = recibo["bloco"]["numero"].as_str().unwrap();
    assert_eq!(novo, "2196");
    let lido = executar(&pasta, &["--json", "bloco", novo], 3);
    assert_eq!(lido.status.code(), Some(0));
    let vazio = json(&lido);
    assert_eq!(vazio["bloco"]["numero"], novo);
    assert_eq!(vazio["bloco"]["total_declarado"], 0);
    assert!(vazio["bloco"]["itens"].as_array().unwrap().is_empty());
    let incluido = executar(
        &pasta,
        &[
            "--json",
            "bloco",
            "incluir",
            novo,
            "--documento",
            DOC,
            "--confirmar",
        ],
        REQUISICOES_DA_PREVIA + 3,
    );
    assert_eq!(incluido.status.code(), Some(0));
    let resultado = json(&incluido);
    assert_eq!(resultado["presente_antes"], false);
    assert_eq!(resultado["presente_depois"], true);
    assert_eq!(resultado["alterado"], true);
    let lido = executar(&pasta, &["--json", "bloco", novo], 3);
    assert_eq!(lido.status.code(), Some(0));
    let relido = json(&lido);
    assert_eq!(relido["bloco"]["total_declarado"], 1);
    let itens = relido["bloco"]["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0]["documento"], DOC);
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, novo)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 1);
    assert_eq!(detalhe.itens[0].documento.as_deref(), Some(DOC));
    let vizinho = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .unwrap();
    assert_eq!(vizinho.total, 1);
    assert_eq!(vizinho.itens[0].documento.as_deref(), Some("0011600"));
}

#[path = "testes_bloco_incluir_reuso.rs"]
mod reuso;

#[path = "testes_bloco_incluir_jornada.rs"]
mod jornada;
#[path = "testes_bloco_disponibilizar_jornada.rs"]
mod jornada_disponibilizar;
