use super::*;
use crate::formulario_web::tests::{instalacao, tela_iso};
use crate::processo_concluir::tests_apoio as bancada;
use crate::propriedades_processo::tests_apoio::{
    acao_da_barra, link_das_propriedades, tela_das_propriedades, tela_restrita,
};
use crate::tela_html::HtmlServido;

const NUP: &str = "00001.000001/2026-01";

fn preparar_html(html: &str) -> Result<PropriedadesLidas, ErroAlterar> {
    let html = HtmlServido::de_teste(html);
    let url = format!(
        "https://sei.exemplo.gov.br/sei/{}",
        link_das_propriedades(AcaoDoSei::ProcedimentoAlterar, "10")
    );
    preparar(
        &instalacao(),
        &tela_iso(&url, &html),
        NUP,
        "10",
        Campo::Especificacao,
        "Nova",
        None,
    )
    .map(|(lidas, _)| lidas)
}

#[test]
fn confirmacao_promovida_para_producao() {
    for origem in [
        "https://sei.test/sei",
        "https://sei.exemplo.gov.br/sei",
        "https://sei.treinamento.unb.br/sei",
        "https://sei.test/sei/extra",
        ORIGEM_ASSUNTOS_PEN3,
    ] {
        for campo in [
            Campo::Especificacao,
            Campo::Observacao,
            Campo::Tipo,
            Campo::Nivel,
        ] {
            assert!(
                exigir_origem_de_confirmacao(origem, campo).is_ok(),
                "{origem}"
            );
        }
    }
}

#[test]
fn recarga_de_tipo_preserva_assunto_existente_e_aceita_sugestao_do_novo_tipo() {
    let mut antes = preparar_html(&tela_das_propriedades(NUP, "10")).unwrap();
    let mut recarregado = antes.clone();
    recarregado.id_tipo = "99".to_owned();
    recarregado.tipo = "Outro Tipo".to_owned();
    recarregado.assuntos.insert(
        0,
        super::super::Assunto {
            id: "999".to_owned(),
            codigo: "052.211".to_owned(),
            descricao: "RECEITA CORRENTE".to_owned(),
        },
    );
    let mut esperado = antes.clone();
    esperado.id_tipo = "99".to_owned();
    esperado.tipo = "Outro Tipo".to_owned();
    assert!(recarga::recarregado_compativel(&recarregado, &esperado));

    antes.assuntos.clear();
    assert!(!recarga::recarregado_compativel(&antes, &esperado));
}

#[test]
fn confirmacao_recusa_perfil_fora_da_bancada_antes_do_post() {
    let html = tela_das_propriedades(NUP, "10");
    let sem_interessados = |tela: &str| {
        tela.replace(
            "<option value=\"301\">Pessoa Sintetica A</option>\n<option value=\"302\">Entidade Sintetica B</option>",
            "",
        )
    };
    let sem_observacao =
        |tela: &str| tela.replace("Observação sintética</textarea>", "</textarea>");
    let restrita = sem_interessados(&sem_observacao(&tela_restrita(NUP, "10")));
    let so_nivel = restrita.replace(
        "<option value=\"7\" selected=\"selected\">Hipotese Sintetica (Art. 1)</option>",
        "",
    );
    let so_hipotese = restrita
        .replace(
            "value=\"1\" checked=\"checked\" class",
            "value=\"1\"  class",
        )
        .replace("value=\"0\" class", "value=\"0\" checked=\"checked\" class");
    for (tela, perfil) in [
        (sem_observacao(&html), (true, false, false, false)),
        (sem_interessados(&html), (false, true, false, false)),
        (so_nivel, (false, false, true, false)),
        (so_hipotese, (false, false, false, true)),
    ] {
        let lidas = preparar_html(&tela).unwrap();
        assert_eq!(
            (
                !lidas.interessados.is_empty(),
                !lidas.observacoes.is_empty(),
                lidas.nivel_de_acesso != super::super::NivelDeAcesso::Publico,
                lidas.id_hipotese_legal.is_some(),
            ),
            perfil
        );
        let fora_do_perfil = perfil.2 || perfil.3;
        let mut alteracoes = vec![
            (Campo::Especificacao, lidas.especificacao.as_str()),
            (Campo::Observacao, lidas.observacoes.as_str()),
        ];
        if fora_do_perfil {
            alteracoes.extend([(Campo::Especificacao, "Nova"), (Campo::Observacao, "Nova")]);
        }
        for (campo, pedida) in alteracoes {
            let amb = bancada::ambiente();
            let arvore = bancada::arvore(
                &[bancada::UNIDADE],
                &[acao_da_barra(&link_das_propriedades(
                    AcaoDoSei::ProcedimentoAlterar,
                    "10",
                ))],
            );
            let mut respostas = bancada::abertura(arvore);
            respostas.push(bancada::ok(tela.clone()));
            let (r, pedidos) =
                bancada::rodar_com(&amb, respostas, |sessao, nup, indice, roteiro| {
                    let origem = "https://sei.test/sei";
                    let url = sessao.url_do_controle.replace(bancada::ORIGEM, origem);
                    let sessao = SessaoDoProcesso {
                        url_do_controle: &url,
                        origem,
                        cookie: sessao.cookie,
                    };
                    prever(&sessao, nup, (campo, pedida), true, None, indice, roteiro)
                });
            if fora_do_perfil {
                assert!(matches!(r, Err(ErroAlterar::CadastroForaDoPerfilSintetico)));
            } else {
                let previa = r.unwrap();
                assert!(previa.confirmado);
                assert!(!previa.alterado);
            }
            assert!(pedidos.iter().all(|p| p.metodo == "GET"));
            assert!(
                pedidos
                    .last()
                    .unwrap()
                    .url
                    .contains("acao=procedimento_alterar&")
            );
        }
    }
}

#[test]
fn previa_confere_identidade_e_action() {
    let html = tela_das_propriedades(NUP, "10");
    assert!(preparar_html(&html).is_ok());
    let outra_action = html.replacen("id_procedimento=10&", "id_procedimento=11&", 1);
    assert!(matches!(
        preparar_html(&outra_action),
        Err(ErroAlterar::ActionRecusada(
            EnderecoRecusado::DeOutroProcesso
        ))
    ));
    let outro = tela_das_propriedades(NUP, "11");
    assert!(matches!(
        preparar_html(&outro),
        Err(ErroAlterar::Propriedades(
            ErroPropriedades::IdDasPropriedadesDiferenteDoAberto
        ))
    ));
}

#[test]
fn previa_recusa_individual() {
    let html = tela_das_propriedades(NUP, "10").replace(
        "name=\"hdnSinIndividual\" value=\"N\"",
        "name=\"hdnSinIndividual\" value=\"S\"",
    );
    assert!(matches!(
        preparar_html(&html),
        Err(ErroAlterar::Propriedades(
            ErroPropriedades::CadastroIndividualNaoSuportado
        ))
    ));
}

#[test]
fn recusa_explicita_do_sei_nao_reconcilia_pela_releitura() {
    let html_recusa = "<html><body><textarea id=\"txaInfraValidacao\">Especificação recusada pelo SEI.</textarea></body></html>";
    let amb = bancada::ambiente();
    let arvore = bancada::arvore(
        &[bancada::UNIDADE],
        &[acao_da_barra(&link_das_propriedades(
            AcaoDoSei::ProcedimentoAlterar,
            "10",
        ))],
    );
    let mut respostas = bancada::abertura(arvore);
    respostas.push(bancada::ok(tela_das_propriedades(NUP, "10")));
    respostas.push(bancada::ok(html_recusa.to_owned()));
    let (r, pedidos) = bancada::rodar_com(&amb, respostas, |sessao, nup, indice, roteiro| {
        let origem = "https://sei.test/sei";
        let url = sessao.url_do_controle.replace(bancada::ORIGEM, origem);
        let sessao = SessaoDoProcesso {
            url_do_controle: &url,
            origem,
            cookie: sessao.cookie,
        };
        prever(
            &sessao,
            nup,
            (Campo::Especificacao, "Nova"),
            true,
            None,
            indice,
            roteiro,
        )
    });
    assert!(matches!(
        r,
        Err(ErroAlterar::Formulario(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(ref m)
        )) if m == "Especificação recusada pelo SEI."
    ));
    assert_eq!(pedidos.iter().filter(|p| p.metodo == "POST").count(), 1);
    assert_eq!(pedidos.len(), 5);
}
