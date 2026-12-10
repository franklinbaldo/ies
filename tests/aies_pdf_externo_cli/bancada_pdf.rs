use super::{CENARIO, NUP, ORIGEM};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::pdf_externo::{self, Processo, TipoExterno};
use iesei::processos::{self, ProcessoSimulado};
use rusqlite::Connection;
use std::io::{Cursor, Read};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

pub(super) fn aceitar(escuta: &TcpListener, parar: &AtomicBool) -> Option<TcpStream> {
    loop {
        match escuta.accept() {
            Ok((conexao, peer)) => {
                assert!(peer.ip().is_loopback(), "ensaio somente em loopback");
                conexao
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                conexao
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(conexao);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::SeqCst) {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}

pub(super) fn preparar_banco() -> (Connection, Instalacao) {
    preparar_banco_com_numero(NUP)
}

pub(super) fn preparar_banco_com_numero(nup: &str) -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut banco,
        &origem,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: nup.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    pdf_externo::semear(
        &banco,
        &origem,
        CENARIO,
        &Processo {
            id: "10".into(),
            nup: nup.into(),
            unidade: "TESTE".into(),
        },
        &TipoExterno {
            id: "293".into(),
            nome: "Anexo".into(),
            limite_bytes: 10 * 1024 * 1024,
        },
    )
    .unwrap();
    (banco, origem)
}

// Intervenção sintética: troca apenas o nome do segundo membro, no
// cabeçalho local e no central; mantém comprimento HTTP e bytes do PDF.
pub(super) fn trocar_membro_zip(resposta: &mut [u8]) {
    let inicio = resposta
        .windows(4)
        .position(|janela| janela == b"\r\n\r\n")
        .unwrap()
        + 4;
    let corpo = &mut resposta[inicio..];
    let original = b"050000002.pdf";
    let alheio = b"999999999.pdf";
    let posicoes: Vec<_> = corpo
        .windows(original.len())
        .enumerate()
        .filter_map(|(i, janela)| (janela == original).then_some(i))
        .collect();
    assert_eq!(posicoes.len(), 2);
    for i in posicoes {
        corpo[i..i + original.len()].copy_from_slice(alheio);
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(corpo)).unwrap();
    assert_eq!(zip.len(), 2);
    assert!(zip.by_name("050000002.pdf").is_err());
    assert!(!zip.has_duplicate_names());
    for (nome, esperado) in [
        ("050000001.pdf", b"%PDF-1.4\n1 0 obj\n%%EOF\n"),
        ("999999999.pdf", b"%PDF-1.4\n2 0 obj\n%%EOF\n"),
    ] {
        let mut bytes = Vec::new();
        zip.by_name(nome).unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, esperado);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Leitura<'a> {
    Nenhuma,
    MedirJuntada {
        aquecida: bool,
        com_escopo: bool,
        unidade: Option<&'a str>,
    },
    Pdf,
    Zip,
    ZipComIndice,
    ZipComIndiceUnidade,
    ZipUnidade,
    PdfComIndice,
    PdfComIndiceUnidade,
    PdfUnidade,
    PdfProcesso,
    PdfIntegralObservado(&'a [u8]),
    ZipSelecao(&'static [&'static str]),
    PdfSelecao(&'static [&'static str]),
}

impl Leitura<'_> {
    pub(super) fn usa_indice(self) -> bool {
        matches!(
            self,
            Self::MedirJuntada { aquecida: true, .. }
                | Self::ZipComIndice
                | Self::ZipComIndiceUnidade
                | Self::PdfComIndice
                | Self::PdfComIndiceUnidade
        )
    }

    pub(super) fn exporta_unidade(self) -> bool {
        matches!(
            self,
            Self::ZipComIndiceUnidade
                | Self::ZipUnidade
                | Self::PdfComIndiceUnidade
                | Self::PdfUnidade
        )
    }

    pub(super) fn exporta_pdf(self) -> bool {
        matches!(
            self,
            Self::PdfProcesso
                | Self::PdfComIndice
                | Self::PdfComIndiceUnidade
                | Self::PdfUnidade
                | Self::PdfIntegralObservado(_)
                | Self::PdfSelecao(_)
        )
    }

    pub(super) fn exporta_processo(self) -> bool {
        matches!(
            self,
            Self::Zip
                | Self::ZipComIndice
                | Self::ZipComIndiceUnidade
                | Self::ZipUnidade
                | Self::PdfProcesso
                | Self::PdfComIndice
                | Self::PdfComIndiceUnidade
                | Self::PdfUnidade
                | Self::PdfIntegralObservado(_)
        )
    }

    pub(super) fn desliga_indice(self) -> bool {
        matches!(
            self,
            Self::Zip | Self::ZipUnidade | Self::PdfProcesso | Self::PdfUnidade
        )
    }

    pub(super) fn guarda_exportacao(self) -> bool {
        self.exporta_processo() || matches!(self, Self::ZipSelecao(_) | Self::PdfSelecao(_))
    }
}

pub(super) enum EntradaDeJuntada {
    Documento { previa: bool },
    Processo { previa: bool },
}
