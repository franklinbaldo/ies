//! Identidade lexical publicada no Location de cadastro.
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{Redirecionamento302, consulta_do_controlador};

/// O 302 é somente evidência de identidade, nunca uma ordem de navegação.
/// A validação literal simétrica evita ler parâmetros de um fragmento, mas
/// aceita a âncora `#ID-<id>` publicada pelo SEI real após a criação.
pub(super) fn id_publicado(redir: &Redirecionamento302) -> Option<&str> {
    let local = redir.localizacao()?;
    if local.contains('\\') || !local.bytes().all(|b| (33..=126).contains(&b)) {
        return None;
    }
    let (sem_fragmento, fragmento) = match local.split_once('#') {
        Some((antes, frag)) => (antes, Some(frag)),
        None => (local, None),
    };
    let consulta = ConsultaDoControlador::ler(consulta_do_controlador(
        sem_fragmento,
        redir.url_do_envio(),
    )?)
    .ok()?;
    if consulta.acao().ok()? != "grupo_unidade_listar" {
        return None;
    }
    let id = consulta.unico("id_grupo").ok()?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if fragmento.is_some_and(|frag| frag != format!("ID-{id}")) {
        return None;
    }
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: &str = "https://example.invalid/sei/controlador.php?acao=grupo_unidade_cadastrar";

    #[test]
    fn identidade_lexical_e_controlador() {
        for local in [
            "controlador.php?acao=grupo_unidade_listar&id_grupo=001",
            "controlador.php?acao=grupo_unidade_listar&acao_origem=grupo_unidade_cadastrar&id_grupo=6&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa#ID-6",
            "https://example.invalid/sei/controlador.php?acao=grupo_unidade_listar&id_grupo=001",
            "http://example.invalid/sei/controlador.php?acao=grupo_unidade_listar&id_grupo=001",
        ] {
            let r = Redirecionamento302::sintetico(Some(local), POST);
            let esperado = if local.contains("id_grupo=6") {
                "6"
            } else {
                "001"
            };
            assert_eq!(id_publicado(&r), Some(esperado));
        }
    }

    #[test]
    fn identidade_nao_publicada_ou_ambigua() {
        for local in [
            None,
            Some("controlador.php?acao=grupo_unidade_listar&x=y#fragment&id_grupo=001"),
            Some("controlador.php?x=y#fragment&acao=grupo_unidade_listar&id_grupo=001"),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo=001&x=y#fragment"),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo=001#ID-002"),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo=001&id_grupo=002"),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo_unidade=001"),
            Some("controlador.php?acao=grupo_unidade_consultar&id_grupo=001"),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo="),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo=%30%31"),
            Some(
                "https://other.invalid/sei/controlador.php?acao=grupo_unidade_listar&id_grupo=001",
            ),
            Some(
                "https://example.invalid/outra/controlador.php?acao=grupo_unidade_listar&id_grupo=001",
            ),
        ] {
            let r = Redirecionamento302::sintetico(local, POST);
            assert_eq!(id_publicado(&r), None);
        }
    }
}
