use super::*;
use crate::tela_html::HtmlServido;
use std::io::Cursor;

fn pasta_pessoal_ux() -> PathBuf {
    static CONTADOR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let pasta = std::env::temp_dir().join(format!("ies-wizard-ux-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    pasta
}

#[test]
fn url_colada_no_primeiro_prompt_e_normalizada_e_lista_orgaos() {
    let pasta = pasta_pessoal_ux();
    let mut saida = Vec::new();
    let respostas = concat!(
        "https://sei.wizard-url-direta.test/sip/login.php?sigla_orgao_sistema=RO\n",
        "2\n",
        "76450694220\n",
        "\n",
    );
    let gravado = configurar_completo(
        &mut Cursor::new(respostas.as_bytes()),
        &mut saida,
        || Ok("senha-direta".to_owned()),
        &pasta,
        None,
        false,
        |instalacao| {
            assert_eq!(instalacao.url_base(), "https://sei.wizard-url-direta.test");
            vec!["IPERON".to_owned(), "PGE".to_owned(), "SEFIN".to_owned()]
        },
        || {},
    )
    .unwrap();
    let perfil = pasta.join(".ies/sei.wizard-url-direta.test");
    assert_eq!(gravado.perfil, "sei.wizard-url-direta.test");
    assert_eq!(
        std::fs::read_to_string(perfil.join("origem")).unwrap(),
        "https://sei.wizard-url-direta.test\n"
    );
    assert_eq!(
        std::fs::read_to_string(perfil.join("credenciais")).unwrap(),
        "usuario=76450694220\norgao=PGE\n"
    );
    let texto_saida = String::from_utf8(saida).unwrap();
    assert!(texto_saida.contains("Órgãos disponíveis na tela de login:"));
    assert!(texto_saida.contains("2) PGE"));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn substituir_credencial_no_cofre_com_confirmacao_e_rollback_restaura_anterior() {
    let pasta = pasta_pessoal_ux();
    let instalacao = Instalacao::interpretar("https://sei.wizard-troca.test/sei").unwrap();
    let chave = ChaveDoCofre::nova(&instalacao, "fulano");
    cofre::salvar(&chave, "senha-antiga").unwrap();

    // Falha no disco após confirmar substituição: restaura "senha-antiga".
    let erro = configurar_completo(
        &mut Cursor::new(b"5\nhttps://sei.wizard-troca.test/sei\nPGE\nfulano\ns\n".to_vec()),
        &mut Vec::new(),
        || Ok("senha-nova".to_owned()),
        &pasta,
        Some("com-falha"),
        true,
        |_| Vec::new(),
        || {
            assert_eq!(cofre::obter(&chave).unwrap().as_deref(), Some("senha-nova"));
            std::fs::create_dir(pasta.join(".ies/com-falha/cookie")).unwrap();
        },
    )
    .unwrap_err();
    assert!(matches!(erro, ErroWizard::Gravacao(_)));
    assert_eq!(
        cofre::obter(&chave).unwrap().as_deref(),
        Some("senha-antiga")
    );
    assert!(!pasta.join(".ies/com-falha").exists());

    // Confirmando substituição sem falha: grava "senha-nova" no cofre.
    let ok = configurar_completo(
        &mut Cursor::new(b"5\nhttps://sei.wizard-troca.test/sei\nPGE\nfulano\nsim\n".to_vec()),
        &mut Vec::new(),
        || Ok("senha-nova".to_owned()),
        &pasta,
        Some("ok"),
        true,
        |_| Vec::new(),
        || {},
    )
    .unwrap();
    assert!(ok.config.is_file());
    assert_eq!(cofre::obter(&chave).unwrap().as_deref(), Some("senha-nova"));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn mensagens_de_erro_sao_legiveis_em_portugues() {
    assert!(
        ErroWizard::OpcaoInvalida
            .to_string()
            .contains("URL HTTPS da instalação")
    );
    assert!(
        ErroWizard::CredencialCompartilhada
            .to_string()
            .contains("ies credenciais")
    );
    assert!(
        ErroWizard::OrigemNaoReconhecida
            .to_string()
            .contains("https://")
    );
}

#[test]
fn listar_orgaos_do_login_ignora_placeholder_e_duplicatas() {
    let html = HtmlServido::do_corpo(
        br#"<html><body><form id="frmLogin">
            <select name="selOrgao">
                <option value="null">&nbsp;</option>
                <option value="">Selecione</option>
                <option value="1">PGE</option>
                <option value="2">IPERON</option>
                <option value="3">PGE</option>
                <option value="4">  SEFIN  </option>
            </select>
        </form></body></html>"#,
        "text/html; charset=utf-8",
    )
    .unwrap();
    let orgaos = crate::sessao_login::tela::listar_orgaos_do_login(&html);
    assert_eq!(orgaos, vec!["PGE", "IPERON", "SEFIN"]);
}

#[test]
fn instrucoes_incluem_cmd_powershell_e_posix() {
    let texto = instrucoes_de_ativacao(
        r"C:\Users\teste\.ies\sei\ies-config.json",
        r"C:\Users\teste\.ies\sei\credenciais",
    );
    assert!(texto.contains("export IES_CONFIG_FILE="));
    assert!(texto.contains("$env:IES_CONFIG_FILE = "));
    assert!(texto.contains(r#"set "IES_CONFIG_FILE=C:\Users\teste\.ies\sei\ies-config.json""#));
    assert!(texto.contains(r#"set "IES_CREDENCIAIS_FILE=C:\Users\teste\.ies\sei\credenciais""#));
}
