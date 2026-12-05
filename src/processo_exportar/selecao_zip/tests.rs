use super::{ErroZip, conferir};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

fn arquivo(nomes: &[&str]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for nome in nomes {
        zip.start_file(
            *nome,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"conteudo").unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn confere_bijecao_nominal_sem_perder_zeros() {
    let pedidos = ["0001".into(), "0002".into()];
    for nomes in [
        ["0001.pdf", "0002.html"],
        ["[3]-0002_Anexo.pdf", "[4]-0001_Termo.html"],
    ] {
        assert!(conferir(Cursor::new(arquivo(&nomes)), &pedidos, 100).is_ok());
    }
    for nomes in [
        vec!["0001.pdf"],
        vec!["0001.pdf", "9999.pdf"],
        vec!["0001.pdf", "0001.html"],
        vec!["0001.pdf", "2.pdf"],
        vec!["0001_0002.pdf", "9999.pdf"],
        vec!["dir/0001.pdf", "0002.pdf"],
        vec!["0001.pdf", "0002.pdf", "9999.pdf"],
    ] {
        assert!(matches!(
            conferir(Cursor::new(arquivo(&nomes)), &pedidos, 100),
            Err(ErroZip::SelecaoZipDivergente)
        ));
    }
}

#[test]
fn recusa_nome_central_repetido_mesmo_se_a_biblioteca_colapsar() {
    let pedidos = ["0001".into(), "0002".into()];
    let mut bytes = arquivo(&["0001.pdf", "0002.pdf", "0003.pdf"]);
    let posicoes: Vec<_> = bytes
        .windows(8)
        .enumerate()
        .filter_map(|(i, trecho)| (trecho == b"0003.pdf").then_some(i))
        .collect();
    assert_eq!(posicoes.len(), 2);
    for i in posicoes {
        bytes[i..i + 8].copy_from_slice(b"0001.pdf");
    }
    assert!(matches!(
        conferir(Cursor::new(bytes), &pedidos, 100),
        Err(ErroZip::SelecaoZipDivergente)
    ));
}

#[test]
fn recusa_zip_invalido_e_expansao_excessiva() {
    let pedidos = ["0001".into(), "0002".into()];
    let bytes = arquivo(&["0001.pdf", "0002.pdf"]);
    assert!(matches!(
        conferir(Cursor::new(&bytes[..4]), &pedidos, 100),
        Err(ErroZip::ZipInvalido)
    ));
    assert!(matches!(
        conferir(Cursor::new(bytes), &pedidos, 15),
        Err(ErroZip::ZipExpandidoAcimaDoLimite)
    ));
}

#[test]
fn recusa_payload_corrompido_e_nome_local_divergente() {
    let pedidos = ["0001".into(), "0002".into()];
    let bytes = arquivo(&["0001.pdf", "0002.pdf"]);
    for (original, falso) in [
        (b"conteudo".as_slice(), b"Xonteudo".as_slice()),
        (b"0001.pdf".as_slice(), b"9999.pdf".as_slice()),
    ] {
        let mut mutante = bytes.clone();
        let i = mutante
            .windows(original.len())
            .position(|trecho| trecho == original)
            .unwrap();
        mutante[i..i + original.len()].copy_from_slice(falso);
        assert!(matches!(
            conferir(Cursor::new(mutante), &pedidos, 100),
            Err(ErroZip::ZipInvalido)
        ));
    }
}
