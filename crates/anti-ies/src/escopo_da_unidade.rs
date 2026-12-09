//! Contexto numérico opcional das listas da unidade na bancada.
use crate::parametro_unico;

#[derive(Clone, Copy)]
pub(super) struct Escopo<'a> {
    sistema: &'a str,
    unidade: &'a str,
}

impl Escopo<'_> {
    pub(super) fn query_html(self) -> String {
        format!(
            "&amp;infra_sistema={}&amp;infra_unidade_atual={}",
            self.sistema, self.unidade
        )
    }
}

pub(super) struct Html {
    pub(super) query: String,
    pub(super) unidade: Option<String>,
}

pub(super) fn do_alvo(alvo: &str) -> Option<Escopo<'_>> {
    let decimal = |nome| {
        parametro_unico(alvo, nome).filter(|valor| {
            !valor.is_empty()
                && valor.bytes().all(|byte| byte.is_ascii_digit())
                && valor.parse::<u64>().is_ok_and(|numero| numero > 0)
        })
    };
    Some(Escopo {
        sistema: decimal("infra_sistema")?,
        unidade: decimal("infra_unidade_atual")?,
    })
}

pub(super) fn html(escopo: Option<Escopo<'_>>, unidade: Option<&str>) -> Html {
    Html {
        query: escopo.map_or_else(String::new, Escopo::query_html),
        unidade: escopo.and(unidade).map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_requires_unique_positive_decimal_system_and_unit() {
        assert!(
            do_alvo("controlador.php?acao=bloco_assinatura_listar&infra_sistema=100").is_none()
        );
        assert!(
            do_alvo("controlador.php?acao=x&infra_sistema=100&infra_unidade_atual=0").is_none()
        );
        assert!(
            do_alvo(
                "controlador.php?acao=x&infra_sistema=100&infra_sistema=200&infra_unidade_atual=7"
            )
            .is_none()
        );
        assert_eq!(
            do_alvo("controlador.php?acao=x&infra_sistema=100&infra_unidade_atual=7")
                .unwrap()
                .query_html(),
            "&amp;infra_sistema=100&amp;infra_unidade_atual=7"
        );
    }
}
