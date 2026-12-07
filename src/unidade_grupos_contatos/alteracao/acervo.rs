//! Reproduz a edição gravada com o corpo candidato e a releitura do mesmo ID.
use super::super::acervo::{cassette, get_da_operacao, html, url};
use super::{
    Contato, ID, TelaServida, conferir_aceite, conferir_catalogo, contato, ler_detalhes, oferta,
    preparar, web,
};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::formulario_web::Redirecionamento302;
use crate::tela_html::HtmlServido;
use std::path::PathBuf;

fn xml_dos_contatos(passo: &Resposta<'_>) -> HtmlServido {
    assert_eq!(
        (passo.metodo, passo.operacao, passo.status),
        ("POST", "contato_auto_completar_contexto_RI1225", 200)
    );
    let mime = gravacao::mime(passo.interacao);
    assert_eq!(mime, "application/xml; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(passo.interacao), &mime).expect("XML da sugestão")
}

#[test]
#[ignore = "requer os ZIPs verificados dos ciclos no cache do acervo"]
fn replay_grupo_contato_alterar_original() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache verificado"));
    for (pasta, card) in [
        ("unb", "grupo-contato-ciclo-unb--8b63c99ba09a"),
        ("pen1", "grupo-contato-ciclo-pen1--bedf3697cd6e"),
        ("pen2", "grupo-contato-ciclo-pen2--41a81f6551bb"),
        ("pen3", "grupo-contato-ciclo-pen3--ef478028ecd9"),
        ("pen4", "grupo-contato-ciclo-pen4--c678fbf5b6dc"),
        ("ufrj", "grupo-contato-ciclo-ufrj--26ab74662672"),
    ] {
        let original = cassette(&cache, pasta, card);
        let instalacao = gravacao::instalacao(&original).expect("instalação gravada");
        let respostas = gravacao::respostas(&original);
        let p = |n: usize| &respostas[n - 1];
        let (unidade, contexto, menu) = web::menu(&instalacao, url(p(1)), &html(p(1)), None)
            .expect("oferta do menu no Controle");
        let [lista, formulario, ajax, post, relista, consulta_depois] =
            [p(17), p(18), p(19), p(20), p(21), p(22)];
        assert!(
            url(lista) == menu && url(relista) == menu,
            "releitura pelo menu"
        );
        let antes = super::super::ler(&instalacao, &html(lista), &unidade, &contexto)
            .expect("catálogo antes");
        let depois = super::super::ler(&instalacao, &html(relista), &unidade, &contexto)
            .expect("catálogo depois");
        let ids = gravacao::parametro(formulario.interacao, ID);
        let [id] = ids.as_slice() else {
            panic!("ID singular no formulário de edição");
        };
        let grupo = antes
            .grupos
            .iter()
            .find(|g| g.id == *id)
            .expect("grupo a alterar");
        conferir_catalogo(&antes.grupos, &depois.grupos)
            .expect("a alteração mantém os IDs e nomes do catálogo");
        let alterado = depois
            .grupos
            .iter()
            .find(|g| g.id == *id)
            .expect("mesmo grupo relido");
        let anterior = respostas[9..16]
            .iter()
            .find(|r| {
                get_da_operacao(r, "grupo_contato_consultar")
                    && gravacao::parametro(r.interacao, ID) == [*id]
            })
            .expect("consulta anterior do mesmo grupo");
        let anterior = ler_detalhes(&html(anterior), &unidade, grupo).expect("dados anteriores");
        assert!(
            alterado.consulta == url(consulta_depois),
            "consulta do mesmo ID pelo catálogo relido"
        );
        let relido =
            ler_detalhes(&html(consulta_depois), &unidade, alterado).expect("dados relidos");
        assert!(
            relido.id == anterior.id
                && relido.nome == anterior.nome
                && relido.descricao != anterior.descricao
        );
        let [original] = anterior.contatos.as_slice() else {
            panic!("um membro anterior");
        };
        let [novo] = relido.contatos.as_slice() else {
            panic!("um membro posterior");
        };
        assert!(original.id != novo.id, "o membro foi substituído");
        let xml = xml_dos_contatos(ajax);
        let itens = crate::processo_enviar::itens_do_autocompletar(&xml).expect("candidatos XML");
        let escolhido = contato::escolher(&novo.nome, &itens).expect("membro relido foi oferecido");
        assert!(escolhido.id == novo.id);
        let tela_html = html(formulario);
        let form_url =
            oferta(&instalacao, &menu, &html(lista), id, &contexto).expect("link da linha");
        assert!(form_url == url(formulario), "GET de edição gravado");
        let mime = gravacao::mime(formulario.interacao);
        assert_eq!(mime, "text/html; charset=iso-8859-1");
        let tela = TelaServida {
            url: &form_url,
            html: &tela_html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .expect("charset original"),
        };
        let consulta_ajax =
            contato::preparar(&instalacao, &tela, "Contato sintético").expect("consulta derivada");
        assert!(
            consulta_ajax.url() == url(ajax),
            "URL do autocomplete gravado"
        );
        let s = preparar(
            &instalacao,
            &tela,
            &unidade,
            &anterior,
            "Descrição nova",
            &Contato {
                id: "007".into(),
                nome: "Contato sintético".into(),
            },
        )
        .expect("corpo candidato da substituição singular");
        assert_eq!(
            (post.metodo, post.operacao, post.status),
            ("POST", "grupo_contato_alterar", 302)
        );
        assert!(s.url() == url(post), "URL do POST gravado");
        let corpo = std::str::from_utf8(s.corpo()).expect("formulário codificado");
        assert!(corpo.starts_with("hdnInfraTipoPagina=1&sbmAlterarGrupoContato=Salvar&txtNome="));
        assert!(corpo.ends_with(&format!("&txaDescricao=Descri%E7%E3o+nova&txtContato=&hdnIdContato=&hdnIdGrupoContato={id}&hdnContatos=007%B1Contato+sint%E9tico")));
        assert!(post.interacao["request"].get("body_base64").is_none());
        assert!(ajax.interacao["request"].get("body_base64").is_none());
        let r = Redirecionamento302::sintetico(gravacao::localizacao(post.interacao), url(post));
        conferir_aceite(&r, &contexto, id).expect("âncora lexical do mesmo grupo");
    }
}
