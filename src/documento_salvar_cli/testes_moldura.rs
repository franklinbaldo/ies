use super::corpos_da_edicao;

#[test]
fn urls_de_editor_e_releitura_usam_base_autorizada_canonica() {
    use super::{Instalacao, url_da_releitura, url_do_editor};

    for configuracao in [
        "https://sei.test/sei",
        "https://sei.test/sei/",
        "https://SEI.TEST/sei/",
    ] {
        let instalacao = Instalacao::interpretar(configuracao).unwrap();
        let origem = instalacao.url_base();
        assert_eq!(origem, "https://sei.test/sei");
        let editor = url_do_editor(&origem, "11519");
        let releitura = url_da_releitura(&origem, "11519", 4);
        assert!(editor.starts_with("https://sei.test/sei/controlador.php?acao="));
        assert!(editor.ends_with("&id_documento=11519"));
        assert!(releitura.starts_with("https://sei.test/sei/controlador.php?acao="));
        assert!(releitura.ends_with("&id_documento=11519&versao=4"));
        assert!(!editor.contains("/sei//controlador.php"));
        assert!(!releitura.contains("/sei//controlador.php"));
    }
}

const BASE: &str = "<html><head><title>Documento</title></head><body><main id='corpoEditavel'><p>Antes</p></main><div>Versão 3</div></body></html>";

#[test]
fn nao_publica_uma_edicao_que_tambem_mudou_a_moldura_nao_editavel() {
    let corpo_novo = BASE.replace("<p>Antes</p>", "<p>Depois</p>");
    for edicao in [
        corpo_novo.replace("<title>Documento</title>", "<title>Outro</title>"),
        corpo_novo.replace("<div>Versão 3</div>", "<div>Versão 99</div>"),
    ] {
        assert!(corpos_da_edicao(BASE, &edicao).is_err());
    }
}

#[test]
fn mantem_o_caminho_editavel_quando_so_o_corpo_muda() {
    let edicao = BASE.replace("<p>Antes</p>", "<p>Depois</p>");
    assert!(matches!(
        corpos_da_edicao(BASE, &edicao),
        Ok(("<p>Antes</p>", "<p>Depois</p>"))
    ));
}

#[cfg(unix)]
#[test]
fn base_utf8_invalida_preserva_causa_sem_expor_conteudo_privado() {
    use super::{ErroSalvarNoSei, ler_par};
    use crate::documento::NumeroDocumento;
    use crate::documento_versoes::VersaoDocumento;
    use std::error::Error;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PROXIMA: AtomicUsize = AtomicUsize::new(0);
    let pasta = std::env::temp_dir().join(format!(
        "ies-utf8-base-{}-{}",
        std::process::id(),
        PROXIMA.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&pasta).unwrap();
    let numero = NumeroDocumento::novo("719").unwrap();
    let arquivo = pasta.join("719.v1.html");
    let sigilo = b"SIGILO_MINUTA_719_\xff";
    std::fs::write(&arquivo, sigilo).unwrap();
    std::fs::set_permissions(&arquivo, std::fs::Permissions::from_mode(0o600)).unwrap();

    let erro = ler_par(&pasta, &numero, VersaoDocumento::nova(1).unwrap()).unwrap_err();
    std::fs::remove_file(&arquivo).unwrap();
    std::fs::remove_dir(&pasta).unwrap();

    assert!(matches!(erro, ErroSalvarNoSei::BaseNaoUtf8(_)));
    let fonte = erro.source().expect("fonte do UTF-8");
    assert!(
        fonte.is::<std::str::Utf8Error>(),
        "a causa não deve reter o Vec privado"
    );
    let exibido = format!("{erro:?}\n{erro}\n{fonte:?}\n{fonte}");
    assert!(
        !exibido.contains(&format!("{sigilo:?}")) && !exibido.contains("SIGILO_MINUTA_719_"),
        "nenhum formato público do erro deve conter bytes da minuta"
    );
}
