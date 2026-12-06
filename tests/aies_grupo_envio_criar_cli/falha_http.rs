//! Injeções HTTP exclusivamente no proxy sintético de testes.

pub(super) fn indisponivel() -> Vec<u8> {
    b"HTTP/1.1 503 Service Unavailable\r\nContent-Type: text/plain\r\nContent-Length: 7\r\nConnection: close\r\n\r\nIndispo".to_vec()
}

// Substitui a resposta somente após encaminhar o POST ao anti-IES.
// A trilha registra o POST; SQL comprova o efeito persistido.
pub(super) fn apos_exclusao(
    metodo: &str,
    acao: &str,
    falha: Option<&str>,
    resposta: Vec<u8>,
) -> Vec<u8> {
    if metodo == "POST" && acao == "grupo_unidade_excluir" && falha == Some("resposta_exclusao") {
        assert!(resposta.starts_with(b"HTTP/1.1 302 "));
        indisponivel()
    } else {
        resposta
    }
}
