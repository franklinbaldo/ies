use super::liberacao::{
    OPERACAO, ancoras_anteriores, conferir_escopo_do_formulario, conferir_releitura,
    id_do_redirecionamento,
};
use super::liberacao_oferta::{destino, remetente};
use super::{conferir_url, ler, link};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{Redirecionamento302, TelaServida, derivar_submissao_com_action};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::{HtmlServido, arvore, javascript::url_de_autocomplete};
use crate::transporte::{RespostaWeb, decodificar_resposta_xml};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_liberar_assinatura_externa_ufrj() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let inst = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let passos = &respostas[21..28];
    assert_eq!(
        passos
            .iter()
            .map(|r| (r.metodo, r.operacao, r.status))
            .collect::<Vec<_>>(),
        [
            ("GET", "procedimento_visualizar", 200),
            ("GET", "assinatura_externa_gerenciar", 200),
            ("POST", "usuario_externo_auto_completar", 200),
            ("POST", "assinatura_externa_liberar", 302),
            ("GET", "assinatura_externa_gerenciar", 200),
            ("GET", "procedimento_visualizar", 200),
            ("GET", "assinatura_externa_gerenciar", 200),
        ]
    );

    let [arvore_antes, antes, ajax, post, retorno, arvore_apos, apos] = passos else {
        panic!("ciclo de liberação incompleto");
    };
    let processo = gravacao::id_procedimento(antes.interacao).unwrap();
    let docs = gravacao::parametro(antes.interacao, "id_documento");
    let [id_doc] = docs.as_slice() else {
        panic!("identidade do documento ausente");
    };
    let identidade = (*id_doc, processo.as_str());
    for it in [post, retorno, apos] {
        assert!(gravacao::id_procedimento(it.interacao).as_deref() == Some(identidade.1));
        assert!(gravacao::parametro(it.interacao, "id_documento") == [identidade.0]);
    }
    let mut nup_antes = None;
    for (tronco, lista) in [(arvore_antes, antes), (arvore_apos, apos)] {
        let html = html_da_resposta(tronco.interacao).unwrap();
        let nup = nup_declarado_na_arvore(&html).unwrap();
        assert!(nup_antes.get_or_insert_with(|| nup.clone()) == &nup);
        let lida = ler_arvore(&html, &nup, &processo).unwrap();
        assert!(lida.documentos.iter().any(|d| d.id == identidade.0));
        let oferta = link(&inst, &html, identidade).unwrap();
        assert!(lista.interacao["response"]["url"].as_str() == Some(oferta.as_str()));
    }

    let html = HtmlServido::de_teste(&html_da_resposta(antes.interacao).unwrap());
    let dom = arvore(&html);
    let form =
        crate::formulario_web::localizar_formulario(&dom, "frmGerenciarAssinaturaExterna").unwrap();
    assert!(conferir_url(&inst, form.atributo("action").unwrap(), identidade).is_ok());
    assert!(form.com_id("hdnInfraNroItens").next().is_none());
    assert!(ler(&inst, &html, identidade).is_err());
    assert!(
        ancoras_anteriores(&inst, &html, identidade)
            .unwrap()
            .is_empty()
    );
    assert!(form.elementos("button").any(|b| {
        b.atributo("id") == Some("btnLiberar")
            && b.atributo("onclick") == Some("liberar();")
            && !b.presente("disabled")
    }));
    for (nome, tipo) in [
        ("txtUsuario", "text"),
        ("hdnIdUsuario", "hidden"),
        ("hdnProtocolos", "hidden"),
        ("hdnSeries", "hidden"),
        ("txtDias", "text"),
        ("pwdSenha", "password"),
    ] {
        assert_eq!(
            form.elementos("input")
                .filter(|n| {
                    n.atributo("name") == Some(nome)
                        && n.atributo("type") == Some(tipo)
                        && !n.presente("disabled")
                })
                .count(),
            1
        );
    }
    assert!(form.elementos("select").any(|n| {
        n.atributo("name") == Some("selEmailUnidade")
            && !n.presente("disabled")
            && n.elementos("option").any(|o| {
                o.atributo("value")
                    .is_some_and(|v| !matches!(v, "" | "null"))
            })
    }));

    let url_ajax = url_de_autocomplete(
        &dom,
        "objAutoCompletarUsuario = new infraAjaxAutoCompletar('hdnIdUsuario','txtUsuario','",
    )
    .unwrap();
    assert!(
        ajax.interacao["response"]["url"].as_str()
            == Some(format!("{}/{url_ajax}", inst.url_base()).as_str())
    );
    let corpo = gravacao::corpo(ajax.interacao);
    let dados = decodificar_resposta_xml(RespostaWeb {
        status_code: i32::try_from(ajax.status).unwrap(),
        mime: gravacao::mime(ajax.interacao),
        content_length: Some(corpo.len()),
        localizacao: None,
        corpo: corpo.as_slice(),
    })
    .unwrap();
    let xml = RespostaAjax::ler(dados.as_str()).unwrap();
    let raizes = xml.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        panic!("resposta de usuários externos sem raiz única");
    };
    let itens = raiz.descendentes("item");
    let [usuario] = itens.as_slice() else {
        panic!("replay exige uma única opção original de usuário");
    };
    assert!(
        usuario
            .atributo("id")
            .is_some_and(|id| { !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) })
    );
    let (_, resto) = usuario
        .atributo("descricao")
        .unwrap()
        .rsplit_once(" (")
        .unwrap();
    let endereco = resto.strip_suffix(')').unwrap();

    const ATRIBUIR: &str = "document.getElementById('frmGerenciarAssinaturaExterna').action = '";
    let script = html.split_once("function liberar(){").unwrap().1;
    let rel = script
        .split_once(ATRIBUIR)
        .unwrap()
        .1
        .split_once('\'')
        .unwrap()
        .0;
    assert!(
        post.interacao["response"]["url"].as_str()
            == Some(format!("{}/{rel}", inst.url_base()).as_str())
    );
    assert!(post.interacao["request"].get("body").is_none());
    assert!(post.interacao["request"].get("body_base64").is_none());
    let action = destino(&inst, &dom, identidade).unwrap();
    assert!(action == rel);
    let tipo = antes.interacao["response"]["headers"]["content-type"]
        .as_str()
        .unwrap();
    let tela = TelaServida {
        url: antes.interacao["response"]["url"].as_str().unwrap(),
        html: &html,
        codificacao: codificacao_da_tela(tipo).unwrap(),
    };
    conferir_escopo_do_formulario(&tela).unwrap();
    let remetente = remetente(&tela, None).unwrap();
    let campos = [
        ("selEmailUnidade", remetente.as_str()),
        ("txtUsuario", usuario.atributo("descricao").unwrap()),
        ("hdnIdUsuario", usuario.atributo("id").unwrap()),
        ("txtDias", "15"),
        ("pwdSenha", "senha-ficticia"),
    ];
    let derivado =
        derivar_submissao_com_action(&OPERACAO, &inst, &tela, None, &campos, Some(&action))
            .unwrap();
    assert!(derivado.url() == post.interacao["response"]["url"].as_str().unwrap());
    let acao_lista = form.atributo("action").unwrap();
    for campo in ["infra_sistema", "infra_unidade_atual"] {
        let esperado = super::id_da_url(tela.url, campo).expect("escopo da oferta de lista");
        assert!(
            super::id_da_url(acao_lista, campo) == Ok(esperado)
                && super::id_da_url(derivado.url(), campo) == Ok(esperado),
            "{campo} diverge entre o gerenciador vazio e a submissão de liberação"
        );
    }
    assert_eq!(
        derivado.nomes_dos_campos(),
        [
            "hdnInfraTipoPagina",
            "selEmailUnidade",
            "txtUsuario",
            "hdnIdUsuario",
            "hdnProtocolos",
            "hdnSeries",
            "txtDias",
            "pwdSenha",
            "hdnInfraSelecoes",
        ]
    );

    let redir =
        Redirecionamento302::sintetico(gravacao::localizacao(post.interacao), derivado.url());
    let id = id_do_redirecionamento(&redir, identidade).unwrap();

    let (destino, ancora) = gravacao::localizacao(post.interacao)
        .unwrap()
        .split_once('#')
        .unwrap();
    assert!(conferir_url(&inst, destino, identidade).is_ok());
    let (_, consulta) = destino.split_once('?').unwrap();
    let consulta = ConsultaDoControlador::ler(consulta).unwrap();
    assert!(consulta.unico("acao_origem") == Ok("assinatura_externa_liberar"));
    let acesso = ancora.strip_prefix("ID-").unwrap();
    assert!(!acesso.is_empty() && acesso.bytes().all(|b| b.is_ascii_digit()));
    assert!(id == acesso);

    let mut publicadas = Vec::new();
    let url_releitura = retorno.interacao["response"]["url"].as_str().unwrap();
    assert!(
        url_releitura == tela.url,
        "a releitura usa a oferta inicial"
    );
    for passo in [retorno, apos] {
        let html = HtmlServido::de_teste(&html_da_resposta(passo.interacao).unwrap());
        conferir_releitura(&inst, &html, identidade, &id, endereco).unwrap();
        let linhas = ler(&inst, &html, identidade).unwrap();
        let [linha] = linhas.as_slice() else {
            panic!("uma única linha de liberação recém-publicada");
        };
        assert!(linha.usuario == endereco);
        assert!(!linha.liberacao.is_empty() && !linha.validade.is_empty());
        assert!(linha.cancelamento.is_empty());
        let dom = arvore(&html);
        let linhas_ancoradas: Vec<_> = dom
            .elementos("tr")
            .filter(|tr| {
                tr.elementos("a")
                    .any(|a| a.atributo("name") == Some(ancora))
            })
            .collect();
        let [ancorada] = linhas_ancoradas.as_slice() else {
            panic!("âncora não pertence a uma linha única");
        };
        assert!(
            ancorada
                .elementos("td")
                .nth(1)
                .is_some_and(|td| td.texto().trim() == endereco)
        );
        publicadas.push(linhas);
    }
    assert!(publicadas[0] == publicadas[1]);
}
