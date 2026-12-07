//! Catálogo e seleção sintéticos de órgãos, separados da unidade da sessão.
use crate::{Estado, documentos::campo_formulario_unico, escapar};
use iesei::pesquisa_processo::{Orgao, chave_orgaos};
use std::fmt::Write as _;

pub(super) fn selecionados(corpo: &str, catalogo: &[Orgao]) -> Result<Vec<String>, Estado> {
    // A leitura avançada decodifica os nomes antes de separar esta lista.
    // A mesma identidade de campo precisa ser usada aqui, inclusive %5b.
    let mut ids = Vec::new();
    for par in corpo.split('&').filter(|par| !par.is_empty()) {
        let nome = par.split('=').next().ok_or(Estado::RequisicaoInvalida)?;
        let decodificado = crate::processo_envio::decodificar_formulario(nome)
            .ok_or(Estado::RequisicaoInvalida)?;
        if decodificado == "selOrgaoPesquisa[]" {
            ids.push(campo_formulario_unico(par, nome).ok_or(Estado::RequisicaoInvalida)?);
        }
    }
    let refs: Vec<_> = ids.iter().map(String::as_str).collect();
    chave_orgaos(&refs).map_err(|_| Estado::RequisicaoInvalida)?;
    if ids.iter().any(|id| !catalogo.iter().any(|o| &o.id == id)) {
        return Err(Estado::DadosInsuficientes);
    }
    Ok(ids)
}

pub(super) fn restringe(catalogo: &[Orgao], ids: &[&str]) -> bool {
    let padrao: Vec<_> = catalogo
        .iter()
        .filter(|o| o.selecionado)
        .map(|o| o.id.as_str())
        .collect();
    ids.len() < catalogo.len()
        && (ids.len() != padrao.len() || ids.iter().any(|id| !padrao.contains(id)))
}

pub(super) fn renderizar(html: String, catalogo: &[Orgao], ids: &[&str]) -> String {
    let mut opcoes = String::new();
    for o in catalogo {
        let selected = if ids.contains(&o.id.as_str()) {
            " selected=\"selected\""
        } else {
            ""
        };
        let _ = write!(
            opcoes,
            "<option value=\"{}\"{selected}>{}</option>",
            escapar(&o.id),
            escapar(&o.nome)
        );
    }
    html.replacen(
        "<option value=\"0\" selected=\"selected\">ORGAO</option>",
        &opcoes,
        1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::{
        banco_cassettes::{self, ControleResumido, Linha},
        instalacao::Instalacao,
        observacao::{TabelaObservada, UnidadeExibida},
        pesquisa_processo::{
            Criterios, CriteriosComOrgaos, registrar_orgaos, registrar_sem_resultado_com_orgaos,
        },
    };
    use rusqlite::Connection;

    fn catalogo() -> Vec<Orgao> {
        ["0", "01", "1"]
            .into_iter()
            .map(|id| Orgao {
                id: id.into(),
                nome: id.into(),
                selecionado: id == "0",
            })
            .collect()
    }

    #[test]
    fn repeticao_e_identidade_lexical() {
        let catalogo = catalogo();
        assert_eq!(
            selecionados(
                "selOrgaoPesquisa%5B%5D=01&selOrgaoPesquisa%5B%5D=1",
                &catalogo
            )
            .unwrap(),
            ["01", "1"]
        );
        for corpo in [
            "",
            "selOrgaoPesquisa%5B%5D=01&selOrgaoPesquisa[]=01",
            "selOrgaoPesquisa%5B%5D=%ZZ",
            "selOrgaoPesquisa%5B%5D=",
        ] {
            assert!(selecionados(corpo, &catalogo).is_err());
        }
        assert!(selecionados("selOrgaoPesquisa%5B%5D=9", &catalogo).is_err());
        assert_eq!(
            selecionados(
                "selOrgaoPesquisa%5b%5d=01&%73elOrgaoPesquisa%5B%5D=1",
                &catalogo
            )
            .unwrap(),
            ["01", "1"]
        );
        for corpo in [
            "selOrgaoPesquisa%5B%5D=0&selOrgaoPesquisa%5b%5d=0",
            "selOrgaoPesquisa%5B%5D=0&%73elOrgaoPesquisa%5B%5D=9",
            "selOrgaoPesquisa%5B%5D=0&selOrgaoPesquisa%5b%5d",
            "selOrgaoPesquisa%5B%5D=0&selOrgaoPesquisa%5b%5d=%ZZ",
        ] {
            assert!(selecionados(corpo, &catalogo).is_err(), "{corpo}");
        }
        assert!(restringe(&catalogo, &["01", "1"]));
        assert!(!restringe(&catalogo, &["0"]));
        assert!(!restringe(&catalogo, &["1", "0", "01"]));
    }

    #[test]
    fn rota_eco_e_zero_pertencem_ao_conjunto_exato() {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let unidade = UnidadeExibida::nova("TESTE").unwrap();
        banco_cassettes::guardar(
            &mut banco,
            "c",
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: unidade.clone(),
                recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        registrar_orgaos(&mut banco, &instalacao, "c", &unidade, &catalogo()).unwrap();
        let base = Criterios {
            tipo_id: "",
            de: "",
            ate: "",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        };
        registrar_sem_resultado_com_orgaos(
            &banco,
            &instalacao,
            "c",
            &unidade,
            CriteriosComOrgaos {
                base,
                orgaos: &["01", "1"],
            },
        )
        .unwrap();
        let responder = |metodo, corpo| {
            super::super::responder_pesquisa(
                metodo,
                "/sei/controlador.php?acao=protocolo_pesquisar",
                corpo,
                &banco,
                &instalacao,
                "c",
            )
        };
        let get = responder("GET", "");
        assert!(
            get.corpo
                .contains("<option value=\"0\" selected=\"selected\">")
        );
        assert!(get.corpo.contains("<option value=\"01\">"));
        let zero = responder(
            "POST",
            "rdoPesquisarEm=P&hdnInicio=0&selOrgaoPesquisa%5B%5D=1&selOrgaoPesquisa%5B%5D=01",
        );
        assert!(zero.corpo.contains("pesquisaSemResultado"));
        assert!(
            zero.corpo
                .contains("<option value=\"01\" selected=\"selected\">")
        );
        assert!(
            zero.corpo
                .contains("<option value=\"1\" selected=\"selected\">")
        );
        assert!(!zero.corpo.contains("<option value=\"0\" selected="));
        let desconhecida = responder(
            "POST",
            "rdoPesquisarEm=P&hdnInicio=0&selOrgaoPesquisa%5B%5D=1",
        );
        assert_eq!(desconhecida.estado, Estado::DadosInsuficientes);
        assert!(!desconhecida.corpo.contains("pesquisaSemResultado"));
    }
}
