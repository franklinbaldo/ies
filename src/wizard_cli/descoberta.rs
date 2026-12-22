//! Auxiliares de usabilidade do `ies wizard`: normalização de URLs coladas da
//! tela de login ou do navegador, seleção interativa de órgão descoberto no
//! HTML de login e ajuste de console UTF-8 no Windows.
use super::{ErroWizard, responder};
use std::fmt::Write as _;
use std::io::{BufRead, Write};

const SUFIXOS_CONHECIDOS: [&str; 5] = [
    "/sip/login.php",
    "/sip/controlador.php",
    "/sei/controlador.php",
    "/controlador.php",
    "/login.php",
];

/// Verdadeiro quando o texto parece uma URL HTTP/HTTPS colada direto no
/// primeiro prompt do assistente.
pub(super) fn parece_url(entrada: &str) -> bool {
    let limpa = entrada.trim();
    limpa
        .get(..8)
        .is_some_and(|prefixo| prefixo.eq_ignore_ascii_case("https://"))
        || limpa
            .get(..7)
            .is_some_and(|prefixo| prefixo.eq_ignore_ascii_case("http://"))
}

/// Reduz uma URL colada da tela de login ou do navegador (ex.:
/// `https://sei.sistemas.ro.gov.br/sip/login.php?sigla_orgao_sistema=RO` ou
/// `https://sei.exemplo.gov.br/sei/controlador.php?acao=...`) para a URL base
/// da instalação aceita por [`crate::instalacao::Instalacao::interpretar`].
///
/// Mantém o esquema original (para que `http://` continue sendo recusado).
pub(super) fn normalizar_url_instalacao(entrada: &str) -> String {
    let limpa = entrada.trim();
    if !parece_url(limpa) {
        return limpa.to_owned();
    }
    let sem_fragmento = limpa.split_once('#').map_or(limpa, |(antes, _)| antes);
    let sem_consulta = sem_fragmento
        .split_once('?')
        .map_or(sem_fragmento, |(antes, _)| antes);
    let Some(inicio_host) = sem_consulta.find("://").map(|i| i + 3) else {
        return sem_consulta.to_owned();
    };
    let Some(offset_caminho) = sem_consulta[inicio_host..].find('/') else {
        return sem_consulta.to_owned();
    };
    let corte_autoridade = inicio_host + offset_caminho;
    let autoridade = &sem_consulta[..corte_autoridade];
    let mut caminho = sem_consulta[corte_autoridade..].trim_end_matches('/');

    // Módulos customizados de login (ex.: `/sei/modulos/goias/login-sei/...`).
    let caminho_minusculo = caminho.to_ascii_lowercase();
    if let Some(pos) = caminho_minusculo.find("/modulos/") {
        caminho = caminho[..pos].trim_end_matches('/');
    }

    // Remove sufixos conhecidos de login/controlador preservando prefixo de
    // instalação como `/sei` quando ele faz parte da URL base.
    loop {
        let minusculo = caminho.to_ascii_lowercase();
        let mut alterado = false;
        for sufixo in SUFIXOS_CONHECIDOS {
            if minusculo.ends_with(sufixo) {
                let novo_len = caminho.len() - sufixo.len();
                // `/sei/controlador.php` preserva `/sei`; `/sip/login.php` cai para raiz.
                caminho = if sufixo == "/sei/controlador.php" {
                    &caminho[..novo_len + 4]
                } else {
                    caminho[..novo_len].trim_end_matches('/')
                };
                alterado = true;
                break;
            }
        }
        if !alterado {
            break;
        }
    }

    if caminho.is_empty() {
        autoridade.to_owned()
    } else {
        format!("{autoridade}{caminho}")
    }
}

/// Pede a sigla do órgão. Se a tela de login publicou opções em `selOrgao`,
/// lista todas numeradas e aceita tanto o número quanto a sigla digitada;
/// caso contrário, pede a sigla diretamente.
pub(super) fn escolher_orgao(
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
    orgaos: &[String],
) -> Result<String, ErroWizard> {
    if orgaos.is_empty() {
        let orgao = responder(entrada, saida, "Órgão (a sigla da tela de login): ")?;
        if orgao.is_empty() {
            return Err(ErroWizard::OrgaoVazio);
        }
        return Ok(orgao);
    }
    let mut texto = String::from("Órgãos disponíveis na tela de login:\n");
    for (indice, sigla) in orgaos.iter().enumerate() {
        let _ = writeln!(texto, "  {}) {sigla}", indice + 1);
    }
    let _ = write!(texto, "Órgão [1-{} ou sigla]: ", orgaos.len());
    let resposta = responder(entrada, saida, &texto)?;
    if resposta.is_empty() {
        return Err(ErroWizard::OrgaoVazio);
    }
    if let Ok(numero) = resposta.parse::<usize>() {
        return numero
            .checked_sub(1)
            .and_then(|i| orgaos.get(i))
            .cloned()
            .ok_or(ErroWizard::OpcaoInvalida);
    }
    if let Some(exato) = orgaos
        .iter()
        .find(|item| item.eq_ignore_ascii_case(&resposta))
    {
        return Ok(exato.clone());
    }
    Ok(resposta)
}

/// No Windows (`cmd.exe` em CP850), muda a página de código do console para
/// UTF-8 para evitar acentos corrompidos nos prompts do assistente.
#[cfg(windows)]
pub(super) fn configurar_console_utf8() {
    const CP_UTF8: u32 = 65001;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleOutputCP(code_page_id: u32) -> i32;
        fn SetConsoleCP(code_page_id: u32) -> i32;
    }
    // SAFETY: chamadas Win32 sem ponteiros; falha em console redirecionado é inofensiva.
    unsafe {
        let _ = SetConsoleOutputCP(CP_UTF8);
        let _ = SetConsoleCP(CP_UTF8);
    }
}

#[cfg(not(windows))]
pub(super) fn configurar_console_utf8() {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn normaliza_urls_de_login_e_controlador() {
        assert_eq!(
            normalizar_url_instalacao(
                "https://sei.sistemas.ro.gov.br/sip/login.php?sigla_orgao_sistema=RO"
            ),
            "https://sei.sistemas.ro.gov.br"
        );
        assert_eq!(
            normalizar_url_instalacao(
                "https://sei.treinamento.unb.br/sei/controlador.php?acao=procedimento_controlar"
            ),
            "https://sei.treinamento.unb.br/sei"
        );
        assert_eq!(
            normalizar_url_instalacao(
                "https://seitreinamento.go.gov.br/sei/modulos/goias/login-sei/login.php#topo"
            ),
            "https://seitreinamento.go.gov.br/sei"
        );
        assert_eq!(
            normalizar_url_instalacao("https://sei.exemplo.gov.br/sei/"),
            "https://sei.exemplo.gov.br/sei"
        );
        // Mantém http:// intacto para ser rejeitado por Instalacao::interpretar.
        assert_eq!(
            normalizar_url_instalacao("http://sei.exemplo.test/sei/controlador.php"),
            "http://sei.exemplo.test/sei"
        );
    }

    #[test]
    fn escolher_orgao_aceita_numero_ou_sigla_case_insensitive() {
        let orgaos = vec!["IPERON".to_owned(), "PGE".to_owned(), "SEFIN".to_owned()];
        let mut saida = Vec::new();
        let escolhido = escolher_orgao(&mut Cursor::new(b"2\n"), &mut saida, &orgaos).unwrap();
        assert_eq!(escolhido, "PGE");
        let texto = String::from_utf8(saida).unwrap();
        assert!(texto.contains("1) IPERON"));
        assert!(texto.contains("2) PGE"));

        let por_sigla =
            escolher_orgao(&mut Cursor::new(b"sefin\n"), &mut Vec::new(), &orgaos).unwrap();
        assert_eq!(por_sigla, "SEFIN");

        let invalido =
            escolher_orgao(&mut Cursor::new(b"99\n"), &mut Vec::new(), &orgaos).unwrap_err();
        assert!(matches!(invalido, ErroWizard::OpcaoInvalida));
    }
}
