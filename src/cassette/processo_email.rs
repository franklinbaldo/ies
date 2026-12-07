//! Correspondência do processo em PEN1 e oferta por variável em Goiás.
use super::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::arvore_processo::{janela_email_do_processo, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::documento_email::web::{self, Email};
use crate::formulario_web::{TelaServida, localizar_formulario};
use crate::processo_email;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(interacao: &serde_json::Value) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(interacao).expect("HTML gravado"))
}

#[test]
#[ignore = "requer os ZIPs verificados de PEN1 e Goiás no IES_ACERVO_CACHE"]
fn replay_processo_enviar_email_pen1_e_oferta_go() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for (inst, revisao, no, janela) in [
        ("pen1", "e496d96004b2", 10, 11),
        ("go", "196c07d1d0f1", 10, 11),
    ] {
        let card = raiz
            .join(inst)
            .join(format!("processo-enviar-email-{inst}--{revisao}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let passo = |numero: usize, metodo, acao| {
            let r = respostas.get(numero - 1).expect("passo gravado");
            assert_eq!((r.metodo, r.operacao, r.status), (metodo, acao, 200));
            r.interacao
        };
        let no = html(passo(no, "GET", "procedimento_visualizar"));
        let janela_original = passo(janela, "GET", "arvore_visualizar");
        let processo = gravacao::id_procedimento(janela_original).unwrap();
        let acao = processo_email::ACAO.como_na_url();
        let janela = janela_email_do_processo(&instalacao, no.as_str(), &processo)
            .unwrap_or_else(|_| panic!("{inst}: a barra deve oferecer a janela"));
        assert!(janela_original["response"]["url"].as_str() == Some(janela.as_str()));
        let oferta =
            processo_email::link_do_formulario(&instalacao, &html(janela_original), &processo)
                .unwrap_or_else(|_| panic!("{inst}: a janela deve oferecer o formulário"));
        if inst == "go" {
            // A revisão de Goiás chega à oferta por variável, sem GET do formulário.
            assert!(!respostas.iter().any(|r| r.operacao == acao));
            continue;
        }

        let formulario = passo(12, "GET", acao);
        assert!(formulario["response"]["url"].as_str() == Some(oferta.as_str()));
        let tela = html(formulario);
        let dom = arvore(&tela);
        let form = localizar_formulario(&dom, "frmEmail").unwrap();
        let de = form
            .com_id("selDe")
            .next()
            .unwrap()
            .elementos("option")
            .filter_map(|o| o.atributo("value"))
            .find(|v| v.contains('@'))
            .expect("remetente publicado");
        let unidade =
            crate::controle_contexto::unidade_html(&arvore(&html(respostas[0].interacao))).unwrap();
        let submissao = web::derivar_processo(
            &instalacao,
            &TelaServida {
                url: &oferta,
                html: &tela,
                codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(
                    formulario,
                ))
                .unwrap(),
            },
            &processo,
            unidade.as_deref(),
            &Email {
                de,
                para: "ensaio@example.test",
                assunto: "Teste",
                mensagem: "Mensagem de ensaio",
            },
        )
        .unwrap_or_else(|_| panic!("a CLI deve derivar o envio sem anexar documentos"));
        let resposta = passo(15, "POST", acao);
        assert!(resposta["response"]["url"].as_str() == Some(submissao.url()));
        assert!(resposta["request"].get("body").is_none());
        assert!(web::aceita(&html(resposta)));
        let nup = nup_declarado_na_arvore(no.as_str()).unwrap();
        let ler_historico = |numero| {
            let h = passo(numero, "GET", "procedimento_consultar_historico");
            assert!(gravacao::id_procedimento(h).as_deref() == Some(processo.as_str()));
            crate::historico_processo::ler_andamentos(&html(h), &nup).unwrap()
        };
        assert!(web::novo_registro(ler_historico(14), ler_historico(17)).is_ok());
    }
}
