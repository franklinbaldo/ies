//! Replay das duas alterações gravadas na UFRJ.
use super::super::acervo::{carregar, html};
use super::{SEM_PONTO, conferir_efeito, derivar, ler_tela, retorno_confere};
use crate::cassette::acervo::gravacao;
use crate::formulario_web::TelaServida;
use crate::pagina_do_controle::codificacao_da_tela;

#[test]
#[ignore = "ZIP original verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_alterar_ponto_de_controle_na_ufrj() {
    let json = carregar("ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md");
    let instalacao = gravacao::instalacao(&json).expect("instalação gravada");
    let respostas = gravacao::respostas(&json);
    for (get_antes, post, get_depois, selecao) in [(17, 18, 19, Some("1")), (24, 25, 26, None)] {
        let antes = &respostas[get_antes - 1];
        let envio = &respostas[post - 1];
        let depois = &respostas[get_depois - 1];
        let id = gravacao::id_procedimento(antes.interacao).expect("identidade do processo");
        assert_eq!(
            gravacao::id_procedimento(depois.interacao).as_deref(),
            Some(id.as_str())
        );
        for resposta in [antes, envio, depois] {
            assert_eq!(resposta.operacao, "andamento_situacao_gerenciar");
        }
        assert_eq!((envio.metodo, envio.status), ("POST", 302));
        let link = antes.interacao["response"]["url"]
            .as_str()
            .expect("URL servida");
        let fonte = html(antes);
        let tela = TelaServida {
            url: link,
            html: &fonte,
            codificacao: codificacao_da_tela(&gravacao::mime(antes.interacao))
                .expect("charset gravado"),
        };
        let derivado = derivar(&instalacao, &tela, &id, selecao.unwrap_or(SEM_PONTO))
            .expect("formulário gravado");
        let url_post = envio.interacao["response"]["url"]
            .as_str()
            .expect("destino gravado");
        assert!(
            derivado.url() == url_post,
            "destino derivado diverge do POST gravado"
        );
        let corpo = std::str::from_utf8(derivado.corpo()).expect("campos ASCII codificados");
        for (nome, valor) in [
            ("selSituacao", selecao.unwrap_or(SEM_PONTO)),
            ("sbmGerenciarSituacao", "Salvar"),
            ("hdnIdProtocolo", id.as_str()),
        ] {
            let pares = corpo
                .split('&')
                .filter_map(|par| par.split_once('='))
                .filter(|(campo, _)| *campo == nome)
                .map(|(_, valor)| valor);
            assert!(
                pares.eq([valor]),
                "campo {nome} diverge do formulário servido"
            );
        }
        retorno_confere(
            &instalacao,
            &id,
            url_post,
            gravacao::localizacao(envio.interacao),
        )
        .expect("redirecionamento gravado");
        let antes = ler_tela(&fonte, &instalacao, &id, link).expect("histórico anterior");
        let url_depois = depois.interacao["response"]["url"]
            .as_str()
            .expect("releitura gravada");
        let depois =
            ler_tela(&html(depois), &instalacao, &id, url_depois).expect("histórico posterior");
        let pedido = selecao.map(|id| {
            antes
                .opcoes
                .iter()
                .find(|opcao| opcao.id == id)
                .expect("ponto oferecido")
        });
        assert_ne!(antes.ponto_atual.as_deref(), selecao);
        conferir_efeito(&antes, &depois, pedido).expect("histórico confirma a alteração");
    }
}
