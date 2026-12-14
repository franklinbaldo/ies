use crate::colheita_do_controle::Colheita;
use crate::processo_criar_fluxo::abrir_cadastro_para_hipoteses;
use crate::processo_obter::SessaoDoProcesso;
use crate::tela_html::{HtmlServido, arvore};
use crate::visao_do_controle::EnvioDoControle;
use anyhow::bail;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct PrioridadeCatalogo {
    pub(super) id: String,
    pub(super) nome: String,
}

#[derive(Debug, Serialize)]
pub(super) struct RespostaPrioridades {
    pub(super) unidade: String,
    pub(super) prioridades: Vec<PrioridadeCatalogo>,
    pub(super) total: usize,
    pub(super) requisicoes: u32,
}

pub(super) fn listar<V: EnvioDoControle>(
    sessao: &SessaoDoProcesso<'_>,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<RespostaPrioridades> {
    let cadastro = abrir_cadastro_para_hipoteses(sessao, unidade, colheita, envio)?;
    let prioridades = opcoes_de_prioridade(&cadastro.html)?;
    let total = prioridades.len();
    Ok(RespostaPrioridades {
        unidade: cadastro.unidade,
        prioridades,
        total,
        requisicoes: cadastro.requisicoes,
    })
}

pub(super) fn opcoes_de_prioridade(html: &HtmlServido) -> anyhow::Result<Vec<PrioridadeCatalogo>> {
    let dom = arvore(html);
    let forms: Vec<_> = dom
        .com_id("frmProcedimentoCadastro")
        .filter(|e| e.nome() == "form")
        .collect();
    let [form] = forms.as_slice() else {
        bail!("Formulário frmProcedimentoCadastro ausente ou duplicado");
    };
    let selects: Vec<_> = form
        .com_id("selTipoPrioridade")
        .filter(|e| e.nome() == "select" && e.atributo("name") == Some("selTipoPrioridade"))
        .collect();
    let [select] = selects.as_slice() else {
        bail!("Controle selTipoPrioridade ausente ou duplicado em frmProcedimentoCadastro");
    };
    if select.atributo("disabled").is_some() {
        bail!("Controle selTipoPrioridade desabilitado na unidade ativa");
    }
    let mut opcoes = Vec::new();
    for option in select.elementos("option") {
        if option.atributo("disabled").is_some() {
            continue;
        }
        let Some(valor) = option.atributo("value").map(str::trim) else {
            continue;
        };
        if valor.is_empty() || valor == "null" || valor.contains('#') {
            continue;
        }
        let nome = option
            .texto()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if nome.is_empty() {
            bail!("Opção sem nome para selTipoPrioridade value={valor}");
        }
        opcoes.push(PrioridadeCatalogo {
            id: valor.to_owned(),
            nome,
        });
    }
    Ok(opcoes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lista_opcoes_configuradas_e_ignora_null() {
        let html = HtmlServido::de_teste(
            r#"<form id="frmProcedimentoCadastro">
                <select id="selTipoPrioridade" name="selTipoPrioridade">
                    <option value="null">&nbsp;</option>
                    <option value="1">Pessoa com Deficiência - PcD</option>
                    <option value="2">Idoso com mais de 80 anos - ESPECIAL</option>
                    <option value="3" disabled>Inativa</option>
                </select>
            </form>"#,
        );
        assert_eq!(
            opcoes_de_prioridade(&html).unwrap(),
            vec![
                PrioridadeCatalogo {
                    id: "1".to_owned(),
                    nome: "Pessoa com Deficiência - PcD".to_owned(),
                },
                PrioridadeCatalogo {
                    id: "2".to_owned(),
                    nome: "Idoso com mais de 80 anos - ESPECIAL".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn lista_vazia_quando_so_existe_null() {
        let html = HtmlServido::de_teste(
            r#"<form id="frmProcedimentoCadastro">
                <select id="selTipoPrioridade" name="selTipoPrioridade">
                    <option value="null">&nbsp;</option>
                </select>
            </form>"#,
        );
        assert!(opcoes_de_prioridade(&html).unwrap().is_empty());
    }

    #[test]
    fn recusa_select_desabilitado_ou_ausente() {
        let desabilitado = HtmlServido::de_teste(
            r#"<form id="frmProcedimentoCadastro">
                <select id="selTipoPrioridade" name="selTipoPrioridade" disabled>
                    <option value="null">&nbsp;</option>
                </select>
            </form>"#,
        );
        assert!(opcoes_de_prioridade(&desabilitado).is_err());

        let ausente = HtmlServido::de_teste(r#"<form id="frmProcedimentoCadastro"></form>"#);
        assert!(opcoes_de_prioridade(&ausente).is_err());
    }
}
