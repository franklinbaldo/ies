//! Cadastro, autocomplete do membro e releitura original do grupo.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::unidade_grupos_contatos::acervo::{cassette, get_da_operacao, html, url};
use crate::unidade_grupos_contatos::web;
use std::path::PathBuf;

#[test]
#[ignore = "requer os ZIPs verificados dos ciclos no cache do acervo"]
fn replay_grupo_contato_criar_original() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache verificado"));
    for (pasta, card, total) in [
        ("unb", "grupo-contato-ciclo-unb--8b63c99ba09a", 6),
        ("pen1", "grupo-contato-ciclo-pen1--bedf3697cd6e", 1),
        ("pen2", "grupo-contato-ciclo-pen2--41a81f6551bb", 0),
        ("pen3", "grupo-contato-ciclo-pen3--ef478028ecd9", 0),
        ("pen4", "grupo-contato-ciclo-pen4--c678fbf5b6dc", 0),
        ("ufrj", "grupo-contato-ciclo-ufrj--26ab74662672", 0),
    ] {
        let original = cassette(&cache, pasta, card);
        let instalacao = gravacao::instalacao(&original).expect("instalação gravada");
        let respostas = gravacao::respostas(&original);
        let p = |n: usize| &respostas[n - 1];
        let controle = p(1);
        assert!(get_da_operacao(controle, "procedimento_controlar"));
        let (unidade, contexto, menu) =
            web::menu(&instalacao, url(controle), &html(controle), None).expect("menu do catálogo");
        let lista_inicial = p(5);
        let formulario = p(6);
        let ajax = p(7);
        let post = p(8);
        let lista_relida = p(9);
        let detalhes = p(10);
        assert!(
            url(lista_inicial) == menu && url(lista_relida) == menu,
            "releitura pelo menu original"
        );
        let inicial = html(lista_inicial);
        let antes = super::super::ler(&instalacao, &inicial, &unidade, &contexto)
            .expect("catálogo anterior")
            .grupos;
        let depois = super::super::ler(&instalacao, &html(lista_relida), &unidade, &contexto)
            .expect("catálogo posterior");
        assert_eq!(antes.len(), total, "{pasta}");
        let endereco = url_novo(&instalacao, &menu, &inicial).expect("oferta do botão Novo");
        assert!(
            endereco == url(formulario),
            "URL assinada original do botão Novo"
        );
        let html_formulario = html(formulario);
        let mime = gravacao::mime(formulario.interacao);
        assert_eq!(mime, "text/html; charset=iso-8859-1");
        let tela = TelaServida {
            url: &endereco,
            html: &html_formulario,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .expect("charset do cadastro"),
        };
        assert_eq!(
            (ajax.metodo, ajax.operacao, ajax.status),
            ("POST", "contato_auto_completar_contexto_RI1225", 200)
        );
        assert_eq!(
            (post.metodo, post.operacao, post.status),
            ("POST", "grupo_contato_cadastrar", 302)
        );
        let retorno =
            Redirecionamento302::sintetico(gravacao::localizacao(post.interacao), url(post));
        let id = id_do_aceite(&instalacao, &retorno).expect("ID e âncora do 302");
        let publicado = depois
            .grupos
            .iter()
            .find(|g| g.id == id)
            .expect("novo grupo pelo ID");
        let criado =
            grupo_criado(&antes, &depois.grupos, id, &publicado.nome).expect("só um grupo criado");
        assert!(
            criado.consulta == url(detalhes),
            "consulta publicada e GET gravado"
        );
        let relido = html(detalhes);
        let observado = ler_detalhes(&relido, &unidade, criado).expect("detalhes do grupo");
        let [membro] = observado.contatos.as_slice() else {
            panic!("um contato publicado em {pasta}");
        };
        let mime_xml = gravacao::mime(ajax.interacao);
        assert_eq!(mime_xml, "application/xml; charset=iso-8859-1");
        let xml = HtmlServido::do_corpo(&gravacao::corpo(ajax.interacao), &mime_xml)
            .expect("XML original");
        let itens =
            crate::processo_enviar::itens_do_autocompletar(&xml).expect("sugestões originais");
        let escolhido =
            contato::escolher(&membro.nome, &itens).expect("membro oferecido pelo autocomplete");
        assert!(
            escolhido.id == membro.id,
            "mesmo ID lexical no XML e no GET de consulta"
        );
        let autocomplete = contato::preparar(&instalacao, &tela, "Revisão & Jurídico")
            .expect("submissão consultiva derivada");
        assert!(
            autocomplete.url() == url(ajax),
            "URL assinada publicada do autocomplete"
        );
        assert_eq!(
            autocomplete.corpo(),
            b"palavras_pesquisa=Revis%C3%A3o+%26+Jur%C3%ADdico"
        );
        let cadastro = Cadastro {
            nome: "Revisão & Jurídico".into(),
            descricao: "Descrição de ensaio".into(),
            contatos: vec!["Contato sintético".into()],
            confirmar: false,
        };
        let s = derivar(
            &instalacao,
            &tela,
            &unidade,
            &cadastro,
            &[Contato {
                id: "007".into(),
                nome: "Contato sintético".into(),
            }],
        )
        .expect("corpo candidato derivado dos controles");
        assert!(s.url() == url(post), "action do cadastro e POST gravado");
        assert_eq!(s.corpo(), b"hdnInfraTipoPagina=1&sbmCadastrarGrupoContato=Salvar&txtNome=Revis%E3o+%26+Jur%EDdico&txaDescricao=Descri%E7%E3o+de+ensaio&txtContato=&hdnIdContato=&hdnIdGrupoContato=&hdnContatos=007%B1Contato+sint%E9tico");
        conferir_detalhes(
            &relido,
            &unidade,
            criado,
            &Cadastro {
                nome: observado.nome,
                descricao: observado.descricao,
                contatos: vec![membro.nome.clone()],
                confirmar: false,
            },
            &[escolhido],
        )
        .expect("consulta confirma a descrição e o contato");
        assert!(ajax.interacao["request"].get("body_base64").is_none());
        assert!(post.interacao["request"].get("body_base64").is_none());
    }
}
