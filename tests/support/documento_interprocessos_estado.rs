//! Estado SQLite descartável para o BDD de documento entre processos.
//! Hipóteses sintéticas não são observações das cassettes.
use super::*;
use iesei::observacao::FaixaObservada;

fn semear_documento_sem_src(banco: &Connection, origem: &Instalacao) {
    // Hipotese minima no SQLite: identidade publicada, mas sem link de conteudo.
    use iesei::documentos_simulados::{self as internos, Processo, Tipo};
    internos::registrar_processo(
        banco,
        origem,
        CENARIO,
        &Processo {
            id: "7".into(),
            nup: NUP_A.into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
    internos::registrar_tipo(
        banco,
        origem,
        CENARIO,
        "7",
        &Tipo {
            id: "291".into(),
            nome: "Despacho".into(),
        },
    )
    .unwrap();
    let sem_conteudo =
        internos::criar(banco, origem, CENARIO, "7", "291", "Metadados sem conteudo").unwrap();
    assert_eq!(sem_conteudo.numero_sei, "1000001");
}

#[derive(Clone, Copy)]
pub(super) enum EstadoExtra {
    Nenhum,
    MesmoProcesso,
    SemSrc,
    Cancelado,
    NumeroRepetido,
    NumeroIgualEmOutroProcesso,
    RevogadoAoVisualizar,
    TituloTrocadoAoVisualizar,
    SessaoRevogadaAoVisualizar,
    SessaoRevogadaAntesDaLista,
    VersaoRevogadaAoVisualizar,
    SemListaNaUnidade,
    CanceladoAntesDaLista,
    PdfNumeroDuplicado,
    PastaPendente,
    Movimento(bool),
    MovimentoNoControle,
    Email(bool),
    InclusaoMultipla(bool),
    BaixarPdf,
}

fn semear_numero_repetido(banco: &mut Connection, origem: &Instalacao) {
    // Hipótese mínima para BDD-60-05: dois nós com mesmo número SEI
    // e IDs distintos no mesmo processo, sem qualquer corpo substituto.
    documento_versoes::guardar(
        banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: "44".into(),
            id_procedimento: "7".into(),
            numero_processo: NUP_A.into(),
            numero: DOC_A.into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "TESTE".into(),
                unidade: "TESTE".into(),
                modificacao: "01/11/2026".into(),
                html_corpo: "<p>Outro corpo que não pode substituir DOC_A</p>".into(),
            }],
        },
    )
    .unwrap();
}

fn semear_pdf_numero_repetido(banco: &Connection, origem: &Instalacao) {
    // A UnB registra documentos internos e uploads externos, mas não uma
    // colisão de número SEI entre os dois tipos. Esta é hipótese mínima
    // para testar se a CLI recusa selecionar arbitrariamente um corpo.
    use iesei::pdf_externo::{self, Processo, TipoExterno};
    pdf_externo::semear(
        banco,
        origem,
        CENARIO,
        &Processo {
            id: "7".into(),
            nup: NUP_A.into(),
            unidade: "TESTE".into(),
        },
        &TipoExterno {
            id: "293".into(),
            nome: "Anexo".into(),
            limite_bytes: 1024,
        },
    )
    .unwrap();
    let upload = pdf_externo::receber_conteudo(
        banco,
        origem,
        CENARIO,
        "7",
        "anexo.pdf",
        b"%PDF-1.4\n%%EOF\n",
    )
    .unwrap();
    let pdf = pdf_externo::cadastrar(banco, origem, CENARIO, "7", "293", upload.id).unwrap();
    let alterados = banco
        .execute(
            "UPDATE externo_documento SET numero_sei=?1
             WHERE origem=?2 AND cenario=?3 AND id=?4 AND numero_sei=?5",
            rusqlite::params![DOC_A, origem.url_base(), CENARIO, pdf.id, pdf.numero_sei],
        )
        .unwrap();
    assert_eq!(alterados, 1, "apenas o PDF do ensaio é renumerado");
}

fn semear_movimento(banco: &Connection, origem: &Instalacao) {
    use iesei::pdf_externo::{self, Processo, TipoExterno};
    // A gravação de Goiás mostra a movimentação de um TXT externo.
    // O PDF sintético torna verificável a preservação dos bytes no anti-IES.
    for (id, nup) in [("7", NUP_A), ("8", NUP_B)] {
        pdf_externo::semear(
            banco,
            origem,
            CENARIO,
            &Processo {
                id: id.into(),
                nup: nup.into(),
                unidade: "TESTE".into(),
            },
            &TipoExterno {
                id: "293".into(),
                nome: "Anexo".into(),
                limite_bytes: 1024,
            },
        )
        .unwrap();
    }
    let upload =
        pdf_externo::receber_conteudo(banco, origem, CENARIO, "7", "movimentacao.pdf", BYTES_PDF)
            .unwrap();
    let pdf = pdf_externo::cadastrar(banco, origem, CENARIO, "7", "293", upload.id).unwrap();
    assert_eq!(pdf.numero_sei, DOC_PDF);
    assert_eq!(pdf.id_publico(), ID_PDF);
}

fn semear_pdf_para_baixar(banco: &Connection, origem: &Instalacao) {
    use iesei::pdf_externo::{self, Processo, TipoExterno};
    pdf_externo::semear(
        banco,
        origem,
        CENARIO,
        &Processo {
            id: "7".into(),
            nup: NUP_A.into(),
            unidade: "TESTE".into(),
        },
        &TipoExterno {
            id: "293".into(),
            nome: "Anexo".into(),
            limite_bytes: 1024,
        },
    )
    .unwrap();
    let upload =
        pdf_externo::receber_conteudo(banco, origem, CENARIO, "7", "baixar.pdf", BYTES_PDF)
            .unwrap();
    let pdf = pdf_externo::cadastrar(banco, origem, CENARIO, "7", "293", upload.id).unwrap();
    assert_eq!(pdf.numero_sei, DOC_PDF);
    assert_eq!(pdf.id_publico(), ID_PDF);
}

/// A revisão 2 existe apenas no ensaio da recusa após a lista publicada.
fn revisoes_para(id: &str, modo: EstadoExtra, corpo: &str) -> Vec<Revisao> {
    let mut revisoes = vec![Revisao {
        versao: NonZeroU32::new(1).unwrap(),
        usuario: "TESTE".into(),
        unidade: "TESTE".into(),
        modificacao: "01/11/2026".into(),
        html_corpo: format!("<p>{corpo}</p>"),
    }];
    if id == "42" && matches!(modo, EstadoExtra::VersaoRevogadaAoVisualizar) {
        revisoes.push(Revisao {
            versao: NonZeroU32::new(2).unwrap(),
            usuario: "TESTE".into(),
            unidade: "TESTE".into(),
            modificacao: "02/11/2026".into(),
            html_corpo: "<p>Segunda versao ainda acessivel</p>".into(),
        });
    }
    revisoes
}

fn semear_segundo_processo_se_necessario(
    banco: &mut Connection,
    origem: &Instalacao,
    modo: EstadoExtra,
) {
    if !matches!(
        modo,
        EstadoExtra::NumeroIgualEmOutroProcesso
            | EstadoExtra::Movimento(_)
            | EstadoExtra::MovimentoNoControle
            | EstadoExtra::InclusaoMultipla(_)
    ) {
        return;
    }
    processos::guardar(
        banco,
        origem,
        CENARIO,
        &ProcessoSimulado {
            id: "8".into(),
            numero: NUP_B.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
}

fn semear_pasta_pendente(banco: &Connection, origem: &Instalacao) {
    use iesei::pastas_incompletas::{self, PastaPendente};
    // DOC_A é visível; os protocolos da pasta ainda não estão carregados.
    pastas_incompletas::guardar(
        banco,
        origem,
        CENARIO,
        "7",
        &PastaPendente {
            indice: 1,
            protocolo_declarado: "900".into(),
        },
    )
    .unwrap();
}

/// Cadastra os documentos canônicos do cenário em estado descartável.
fn semear_documentos_iniciais(
    banco: &mut Connection,
    origem: &Instalacao,
    com_segundo: bool,
    modo: EstadoExtra,
) {
    for (id, processo, nup, numero, corpo) in [
        (
            "42",
            "7",
            NUP_A,
            DOC_A,
            "Conteudo exclusivo do primeiro processo",
        ),
        (
            "43",
            "8",
            NUP_B,
            DOC_B,
            "Conteudo exclusivo do segundo processo",
        ),
    ]
    .into_iter()
    .take(if com_segundo { 2 } else { 1 })
    {
        let (processo, nup, corpo) = if id == "43" && matches!(modo, EstadoExtra::MesmoProcesso) {
            ("7", NUP_A, "Conteudo do segundo documento na mesma arvore")
        } else {
            (processo, nup, corpo)
        };
        documento_versoes::guardar(
            banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: id.into(),
                id_procedimento: processo.into(),
                numero_processo: nup.into(),
                numero: if id == "43" && matches!(modo, EstadoExtra::NumeroIgualEmOutroProcesso) {
                    DOC_A.into()
                } else {
                    numero.into()
                },
                tipo: "Despacho".into(),
                revisoes: revisoes_para(id, modo, corpo),
            },
        )
        .unwrap();
    }
}

pub(super) fn estado(com_segundo: bool, modo: EstadoExtra) -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let recebidos = if matches!(
        modo,
        EstadoExtra::InclusaoMultipla(_) | EstadoExtra::MovimentoNoControle
    ) {
        [("7", NUP_A), ("8", NUP_B)]
            .into_iter()
            .map(|(id, numero)| Linha {
                id: id.into(),
                numero: numero.into(),
                visualizado: false,
                sigiloso: false,
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(
                Some(recebidos.len()),
                FaixaObservada::nova(1, recebidos.len()),
                recebidos,
            )
            .unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    // O NUP da recusa precisa ser navegável: sem processo cadastrado o
    // anti-IES devolve 503 na pesquisa e testa apenas transporte, não
    // o BDD-60-05. A árvore mantém somente DOC_A sob NUP_A.
    processos::guardar(
        &mut banco,
        &origem,
        CENARIO,
        &ProcessoSimulado {
            id: "7".into(),
            numero: NUP_A.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: if matches!(modo, EstadoExtra::SemListaNaUnidade) {
                vec!["OUTRA".into()]
            } else {
                vec!["TESTE".into()]
            },
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    semear_segundo_processo_se_necessario(&mut banco, &origem, modo);
    semear_documentos_iniciais(&mut banco, &origem, com_segundo, modo);

    match modo {
        EstadoExtra::Nenhum
        | EstadoExtra::MesmoProcesso
        | EstadoExtra::RevogadoAoVisualizar
        | EstadoExtra::TituloTrocadoAoVisualizar
        | EstadoExtra::SessaoRevogadaAoVisualizar
        | EstadoExtra::SessaoRevogadaAntesDaLista
        | EstadoExtra::VersaoRevogadaAoVisualizar
        | EstadoExtra::SemListaNaUnidade
        | EstadoExtra::CanceladoAntesDaLista
        | EstadoExtra::NumeroIgualEmOutroProcesso => {}
        EstadoExtra::Movimento(_) | EstadoExtra::MovimentoNoControle => {
            semear_movimento(&banco, &origem)
        }
        EstadoExtra::BaixarPdf => semear_pdf_para_baixar(&banco, &origem),
        EstadoExtra::InclusaoMultipla(_) => {
            for processo in ["7", "8"] {
                iesei::documentos_simulados::registrar_tipo(
                    &banco,
                    &origem,
                    CENARIO,
                    processo,
                    &iesei::documentos_simulados::Tipo {
                        id: "291".into(),
                        nome: "Despacho".into(),
                    },
                )
                .unwrap();
            }
            banco
                .execute(
                    "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, conteudo_html)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![
                        origem.url_base(),
                        CENARIO,
                        "TESTE",
                        "501",
                        "Modelo Padrao",
                        "<p>Texto padrao sintético</p>"
                    ],
                )
                .unwrap();
            iesei::blocos::guardar(
                &mut banco,
                &origem,
                CENARIO,
                &iesei::blocos::Pagina {
                    tipo: iesei::blocos::Tipo::Assinatura,
                    total: 1,
                    faixa: Some((1, 1)),
                    linhas: vec![iesei::blocos::Linha {
                        numero: "2195".into(),
                        estado: "Aberto".into(),
                        descricao: "Bloco lote".into(),
                    }],
                },
            )
            .unwrap();
            iesei::bloco_detalhe::guardar(
                &mut banco,
                &origem,
                CENARIO,
                &iesei::bloco_detalhe::Detalhe {
                    numero: "2195".into(),
                    tipo: iesei::blocos::Tipo::Assinatura,
                    total: 0,
                    faixa: None,
                    itens: Vec::new(),
                },
            )
            .unwrap();
        }
        EstadoExtra::Email(_) => iesei::andamentos::guardar(
            &banco,
            &origem,
            CENARIO,
            "7",
            &iesei::andamentos::Historico {
                total_declarado: 1,
                linhas: vec![iesei::andamentos::Linha {
                    ocorrido_em: "09/11/2026 10:00".into(),
                    unidade: "TESTE".into(),
                    usuario: "TESTE".into(),
                    descricao: "Histórico inicial".into(),
                }],
            },
        )
        .unwrap(),
        EstadoExtra::SemSrc => semear_documento_sem_src(&banco, &origem),
        EstadoExtra::Cancelado => {
            assert_eq!(
                cancelamento_documento::aplicar(
                    &banco,
                    &origem,
                    CENARIO,
                    "42",
                    "7",
                    "Motivo sintético"
                )
                .unwrap(),
                Aplicacao::Aplicada
            );
        }
        EstadoExtra::NumeroRepetido => semear_numero_repetido(&mut banco, &origem),
        EstadoExtra::PdfNumeroDuplicado => semear_pdf_numero_repetido(&banco, &origem),
        EstadoExtra::PastaPendente => semear_pasta_pendente(&banco, &origem),
    }
    (banco, origem)
}
