//! Recusa pré-rede da escrita ainda não aprovada, via CLI real e escuta local.
//! BDD-620-01/02 reconciliados pelo Elefante em 10/11/2026 (#620).
//! Comentar continua restrito (ensaio de 20/11/2026); atribuição foi promovida.
//! Não usa credenciais, rede externa, cassette sintética ou SEI.
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const NUP: &str = "00001.000001/2026-01";

fn privado(caminho: &Path, conteudo: &str) {
    fs::write(caminho, conteudo).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(caminho, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn executar(args: &[&str]) -> Output {
    static SEQUENCIA: AtomicU64 = AtomicU64::new(0);
    let pasta = std::env::temp_dir().join(format!(
        "ies-620-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        SEQUENCIA.fetch_add(1, Ordering::Relaxed),
    ));
    fs::create_dir(&pasta).unwrap();

    // O endereço é deliberadamente não autorizado. Se a guarda falhar,
    // uma eventual tentativa de conexão será detectada nesta escuta.
    let escuta = TcpListener::bind("127.0.0.1:0").unwrap();
    escuta.set_nonblocking(true).unwrap();
    let origem = format!(
        "https://127.0.0.1:{}/sei",
        escuta.local_addr().unwrap().port()
    );
    let url = format!(
        "{origem}/controlador.php?acao=procedimento_controlar&infra_hash={}",
        "a".repeat(64)
    );
    let arquivo_origem = pasta.join("origem");
    let arquivo_url = pasta.join("url");
    let arquivo_cookie = pasta.join("cookie");
    privado(&arquivo_origem, &origem);
    privado(&arquivo_url, &url);
    privado(&arquivo_cookie, "PHPSESSID=SINTETICO");

    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_ORIGEM_FILE", &arquivo_origem)
        .env("IES_URL_CONTROLE_FILE", &arquivo_url)
        .env("IES_COOKIE_FILE", &arquivo_cookie)
        .env("IES_INDICE_FILE", pasta.join("indice.sqlite3"))
        .env("HOME", &pasta)
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env("NO_PROXY", "*")
        .output()
        .unwrap();

    let tentativa = escuta.accept();
    assert!(
        tentativa
            .as_ref()
            .is_err_and(|erro| erro.kind() == std::io::ErrorKind::WouldBlock),
        "zero conexões, inclusive GET: {tentativa:?}"
    );
    fs::remove_dir_all(&pasta).unwrap();
    saida
}

#[test]
fn documento_criar_relacionada_promovida_nao_recusa_por_origem_fora_do_treinamento() {
    for args in [
        &[
            "documento",
            "criar-relacionada",
            "0000001",
            "--processo",
            NUP,
            "--confirmar",
        ][..],
        &[
            "--json",
            "documento",
            "criar-relacionada",
            "0000001",
            "--processo",
            NUP,
            "--confirmar",
        ][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?} -> {erro}"
        );
    }
}

#[test]
fn escritas_promovidas_nao_recusam_por_origem_fora_do_treinamento() {
    for args in [
        vec!["processo", "comentar", NUP, "--texto", "T", "--confirmar"],
        vec![
            "--json",
            "processo",
            "enviar",
            NUP,
            "--grupo",
            "004",
            "--confirmar",
        ],
        vec!["bloco", "criar", "--descricao", "B", "--confirmar"],
        vec![
            "bloco",
            "anotar",
            "001",
            "--documento",
            "0000001",
            "--texto",
            "T",
            "--confirmar",
        ],
        vec![
            "bloco",
            "retirar",
            "001",
            "--documento",
            "0000001",
            "--confirmar",
        ],
        vec!["grupo-envio", "criar", "--nome", "G", "--confirmar"],
        vec!["grupo-bloco", "criar", "--nome", "G", "--confirmar"],
        vec![
            "grupo-contato",
            "criar",
            "--nome",
            "G",
            "--contato",
            "C",
            "--confirmar",
        ],
        vec![
            "documento",
            "agendar-publicacao",
            "0000001",
            "--data",
            "31/12/2026",
            "--resumo",
            "R",
            "--confirmar",
        ],
        vec![
            "documento",
            "cancelar-publicacao",
            "0000001",
            "--publicacao",
            "1",
            "--confirmar",
        ],
        vec![
            "documento",
            "--processo",
            NUP,
            "enviar-email",
            "0000001",
            "--de",
            "a@b.test",
            "--para",
            "c@d.test",
            "--assunto",
            "A",
            "--mensagem",
            "M",
            "--confirmar",
        ],
        vec![
            "documento",
            "liberar-assinatura-externa",
            "0000001",
            "--usuario",
            "u@b.test",
            "--dias",
            "5",
            "--confirmar",
        ],
        vec![
            "documento",
            "cancelar-assinatura-externa",
            "0000001",
            "--acesso",
            "1",
            "--motivo",
            "M",
            "--confirmar",
        ],
        vec!["processo", "acompanhar", NUP, "--deixar", "--confirmar"],
        vec![
            "grupo-acompanhamento",
            "criar",
            "--nome",
            "GA",
            "--confirmar",
        ],
        vec!["grupo-email", "criar", "--nome", "GE", "--confirmar"],
        vec!["texto-padrao", "excluir", "1", "--confirmar"],
        vec![
            "processo",
            "ponto-de-controle",
            NUP,
            "--retirar",
            "--confirmar",
        ],
        vec![
            "processo",
            "duplicar",
            NUP,
            "--documento",
            "0000001",
            "--confirmar",
        ],
        vec!["processo", "excluir", NUP, "--confirmar"],
        vec![
            "documento",
            "alterar",
            "0000001",
            "--descricao",
            "D",
            "--confirmar",
        ],
        vec![
            "documento",
            "comentar",
            "0000001",
            "--texto",
            "C",
            "--confirmar",
        ],
        vec!["documento", "excluir", "0000001", "--confirmar"],
        vec![
            "documento",
            "incluir",
            "--processo",
            NUP,
            "--tipo",
            "Despacho",
            "--modelo",
            "0000001",
            "--confirmar",
        ],
        vec![
            "documento",
            "mover",
            "0000001",
            "--para",
            NUP,
            "--motivo",
            "M",
            "--confirmar",
        ],
        vec![
            "processo",
            "enviar-email",
            NUP,
            "--de",
            "a@b.c",
            "--para",
            "d@e.f",
            "--assunto",
            "A",
            "--mensagem",
            "M",
            "--confirmar",
        ],
        vec![
            "documento",
            "--processo",
            NUP,
            "enviar-email",
            "0000001",
            "--de",
            "a@b.c",
            "--para",
            "d@e.f",
            "--assunto",
            "A",
            "--mensagem",
            "M",
            "--confirmar",
        ],
        vec![
            "processo",
            "liberar-acesso-externo",
            NUP,
            "--destinatario",
            "D",
            "--dias",
            "5",
            "--motivo",
            "M",
            "--confirmar",
        ],
        vec![
            "processo",
            "cancelar-acesso-externo",
            NUP,
            "--acesso",
            "1",
            "--motivo",
            "M",
            "--confirmar",
        ],
        vec!["grupo-bloco", "criar", "--nome", "GB", "--confirmar"],
        vec![
            "grupo-bloco",
            "alterar",
            "1",
            "--nome",
            "GB2",
            "--confirmar",
        ],
        vec!["grupo-bloco", "excluir", "1", "--confirmar"],
        vec![
            "grupo-contato",
            "criar",
            "--nome",
            "GC",
            "--contato",
            "C",
            "--confirmar",
        ],
        vec![
            "grupo-contato",
            "alterar",
            "1",
            "--descricao",
            "D",
            "--contato",
            "C",
            "--confirmar",
        ],
        vec!["grupo-contato", "excluir", "1", "--confirmar"],
        vec![
            "bloco",
            "anotar",
            "1",
            "--documento",
            "0000001",
            "--texto",
            "A",
            "--confirmar",
        ],
        vec![
            "bloco",
            "retirar",
            "1",
            "--documento",
            "0000001",
            "--confirmar",
        ],
        vec!["bloco", "alterar", "1", "--para", "UNIDADE", "--confirmar"],
        vec!["grupo-envio", "alterar", "1", "--nome", "GE", "--confirmar"],
        vec!["grupo-envio", "excluir", "1", "--confirmar"],
        vec![
            "marcador",
            "criar",
            "--nome",
            "M",
            "--cor",
            "Branco",
            "--confirmar",
        ],
        vec![
            "marcador",
            "alterar",
            "--id",
            "1",
            "--nome",
            "M",
            "--confirmar",
        ],
        vec!["marcador", "desativar", "--id", "1", "--confirmar"],
        vec!["marcador", "reativar", "--id", "1", "--confirmar"],
        vec!["marcador", "excluir", "--id", "1", "--confirmar"],
        vec!["bloco", "disponibilizar", "1", "--confirmar"],
        vec!["bloco", "cancelar-disponibilizacao", "1", "--confirmar"],
        vec!["bloco", "concluir", "1", "--confirmar"],
        vec!["bloco", "reabrir", "1", "--confirmar"],
        vec!["bloco", "excluir", "1", "--confirmar"],
        vec!["bloco", "devolver", "1", "--confirmar"],
        vec![
            "documento",
            "criar",
            "--processo",
            NUP,
            "--tipo",
            "Despacho",
            "--nivel",
            "publico",
            "--texto-padrao",
            "TP",
            "--confirmar",
        ],
        vec![
            "documento",
            "criar",
            "--processo",
            NUP,
            "--tipo",
            "Despacho",
            "--nivel",
            "publico",
            "--modelo",
            "0000001",
            "--confirmar",
        ],
        vec![
            "documento",
            "criar-relacionada",
            "0000001",
            "--processo",
            NUP,
            "--confirmar",
        ],
    ] {
        let saida = executar(&args);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?} -> {erro}"
        );
    }
}

#[test]
fn escritas_promovidas_batch_2b_nao_recusam_por_origem_fora_do_treinamento() {
    for args in [
        &[
            "--json",
            "processo",
            "duplicar",
            NUP,
            "--documento",
            "0000001",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "duplicar",
            NUP,
            "--documento",
            "0000001",
            "--interessado",
            "Pessoa",
            "--com-relacionados",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "ponto-de-controle",
            NUP,
            "--retirar",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "enviar-email",
            NUP,
            "--de",
            "a@b.test",
            "--para",
            "c@d.test",
            "--assunto",
            "x",
            "--mensagem",
            "y",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "liberar-acesso-externo",
            NUP,
            "--destinatario",
            "Teste",
            "--dias",
            "1",
            "--motivo",
            "x",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "cancelar-acesso-externo",
            NUP,
            "--acesso",
            "1",
            "--motivo",
            "x",
            "--confirmar",
        ][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1));
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?}: {erro}"
        );
    }
}

#[test]
fn escritas_promovidas_batch_3_nao_recusam_por_origem_fora_do_treinamento() {
    for args in [
        &[
            "--json",
            "documento",
            "--processo",
            NUP,
            "enviar-email",
            "0000001",
            "--de",
            "a@b.test",
            "--para",
            "c@d.test",
            "--assunto",
            "x",
            "--mensagem",
            "y",
            "--confirmar",
        ][..],
        &[
            "--json",
            "documento",
            "--processo",
            NUP,
            "liberar-assinatura-externa",
            "0000001",
            "--usuario",
            "ext@b.test",
            "--dias",
            "1",
            "--confirmar",
        ][..],
        &[
            "--json",
            "documento",
            "--processo",
            NUP,
            "cancelar-assinatura-externa",
            "0000001",
            "--acesso",
            "1",
            "--motivo",
            "x",
            "--confirmar",
        ][..],
        &[
            "--json",
            "documento",
            "--processo",
            NUP,
            "agendar-publicacao",
            "0000001",
            "--data",
            "15/12/2026",
            "--resumo",
            "x",
            "--confirmar",
        ][..],
        &[
            "--json",
            "documento",
            "--processo",
            NUP,
            "cancelar-publicacao",
            "0000001",
            "--publicacao",
            "1",
            "--confirmar",
        ][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1));
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?}: {erro}"
        );
    }
}

#[test]
fn bloco_incluir_processo_nao_recusa_por_origem_fora_do_treinamento() {
    let args = ["bloco", "incluir", "1", "--processo", NUP, "--confirmar"];
    let saida = executar(&args);
    assert_eq!(saida.status.code(), Some(1), "{args:?}");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        !erro.contains("OrigemForaDoTreinamento"),
        "{args:?}: {erro}"
    );
}

#[test]
fn escritas_promovidas_acompanhar_alterar_e_cancelar_reabertura_nao_recusam() {
    for args in [
        &[
            "--json",
            "processo",
            "acompanhar",
            NUP,
            "--alterar",
            "--observacao",
            "Nova",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "cancelar-reabertura",
            NUP,
            "--confirmar",
        ][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?}: {erro}"
        );
    }
}

#[test]
fn prioridade_em_processo_nao_recusa_por_origem_fora_do_treinamento() {
    for args in [
        &[
            "--json",
            "processo",
            "criar",
            "--tipo",
            "Tipo Teste",
            "--especificacao",
            "Spec Teste",
            "--prioridade",
            "1",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--prioridade",
            "1",
            "--confirmar",
        ][..],
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--sem-prioridade",
            "--confirmar",
        ][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?}: {erro}"
        );
    }
}

#[test]
fn favoritos_e_grupos_nao_recusam_por_origem_fora_do_treinamento() {
    for args in [
        &[
            "--json",
            "grupo-favorito",
            "criar",
            "--nome",
            "Grupo Teste",
            "--confirmar",
        ][..],
        &[
            "--json",
            "grupo-favorito",
            "alterar",
            "1",
            "--nome",
            "Grupo Editado",
            "--confirmar",
        ][..],
        &["--json", "grupo-favorito", "excluir", "1", "--confirmar"][..],
        &["--json", "processo", "favoritar", NUP, "--confirmar"][..],
        &["--json", "documento", "favoritar", "0000001", "--confirmar"][..],
        &[
            "--json",
            "favorito",
            "alterar",
            "1",
            "--descricao",
            "Desc Teste",
            "--confirmar",
        ][..],
        &["--json", "favorito", "excluir", "1", "--confirmar"][..],
    ] {
        let saida = executar(args);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            !erro.contains("OrigemForaDoTreinamento"),
            "{args:?}: {erro}"
        );
    }
}
