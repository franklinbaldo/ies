//! Prova da oferta, aceite e releitura da liberação integral no PEN1.
use super::liberacao::{Contato, DadosDoEnvio, aceite_302, derivar, remetente};
use super::liberacao_oferta::{ACAO, AUTOCOMPLETE, COMPLEMENTO, FORMULARIO, destino};
use super::{ler, link_dos_acessos_externos};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::TelaServida;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::javascript::url_de_autocomplete;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(passo: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(passo.interacao),
        &gravacao::mime(passo.interacao),
    )
    .expect("HTML original")
}

#[test]
#[ignore = "ZIP original do PEN1 em IES_ACERVO_CACHE"]
fn replay_liberacao_integral_de_acesso_externo_pen1() {
    let pasta = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("acervo verificado"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen1/processo-acesso-externo-pen1--a5fc9f019e6b.md");
    let zip = ZipDoAcervo::ler(&pasta.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let antes = &passos[10];
    let pos = &passos[13];
    let depois = &passos[15];
    assert_eq!(
        (antes.metodo, antes.operacao, antes.status),
        ("GET", "acesso_externo_gerenciar", 200)
    );
    assert_eq!(
        (pos.metodo, pos.operacao, pos.status),
        ("POST", ACAO.como_na_url(), 302)
    );
    assert_eq!(
        (depois.metodo, depois.operacao, depois.status),
        ("GET", "acesso_externo_gerenciar", 200)
    );
    let id = gravacao::id_procedimento(antes.interacao).expect("id do processo");
    let barra = passos.iter().find_map(|p| {
        (p.passo < antes.passo && p.operacao == "procedimento_visualizar")
            .then(|| link_dos_acessos_externos(&instalacao, html(p).as_str(), &id).ok())
            .flatten()
    });
    assert!(barra.is_some(), "a barra oferece gerenciar acessos");
    let tela = html(antes);
    let form = arvore(&tela);
    let form = crate::formulario_web::localizar_formulario(&form, FORMULARIO).unwrap();
    assert!(
        form.elementos("input").any(|no| {
            no.atributo("name") == Some("rdoTipo") && no.atributo("value") == Some("I")
        })
    );
    let remetente_ofertado = form
        .com_id("selEmailUnidade")
        .flat_map(|no| no.elementos("option"))
        .filter_map(|op| op.atributo("value"))
        .find(|v| !v.is_empty() && *v != "null")
        .expect("remetente ofertado");
    assert!(
        form.com_id("pwdSenha").next().is_some(),
        "senha pedida pela ação"
    );
    let url = destino(&instalacao, &tela, &id).expect("destino publicado em disponibilizar()");
    assert!(pos.interacao["response"]["url"].as_str() == Some(url.as_str()));
    let url_lista = antes.interacao["response"]["url"].as_str().unwrap();
    let url_releitura = depois.interacao["response"]["url"].as_str().unwrap();
    let composta = super::ler_lista(&instalacao, &tela, &id).expect("lista publicada");
    let sistema = crate::consulta_do_controlador::id_decimal(url_lista, "infra_sistema")
        .expect("sistema da lista");
    let unidade = crate::consulta_do_controlador::id_decimal(url_lista, "infra_unidade_atual")
        .expect("unidade da lista");
    assert!(
        barra.as_deref() == Some(url_lista),
        "lista publicada na árvore"
    );
    assert!(url_lista == url_releitura, "releitura da lista inicial");
    assert_eq!(composta.sistema.as_deref(), Some(sistema));
    assert_eq!(composta.unidade.as_deref(), Some(unidade));
    assert!(
        crate::consulta_do_controlador::id_decimal(&url, "infra_sistema") == Ok(sistema)
            && crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual")
                == Ok(unidade),
        "a oferta de liberação deve confirmar o mesmo sistema e unidade"
    );
    let mime = gravacao::mime(antes.interacao);
    let tela_servida = TelaServida {
        url: antes.interacao["response"]["url"].as_str().unwrap(),
        html: &tela,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    let remetente = remetente(&tela_servida, Some(remetente_ofertado)).unwrap();
    let contato = Contato {
        id: "007".into(),
        nome: "Contato Sintético".into(),
        participante: "12".into(),
        externo: "15".into(),
        email: "contato@example.test".into(),
    };
    let senha_da_bancada = format!("fixture-{}", std::process::id());
    let formulario_derivado = derivar(
        &instalacao,
        &tela_servida,
        None,
        &url,
        DadosDoEnvio {
            remetente: &remetente,
            contato: &contato,
            dias: 30,
            motivo: "Motivo da bancada",
            senha: &senha_da_bancada,
            hdn_protocolos: None,
        },
    )
    .expect("formulário original precisa aceitar o candidato integral");
    assert!(formulario_derivado.url() == url);
    let campos = std::str::from_utf8(formulario_derivado.corpo()).unwrap();
    for campo in [
        "rdoTipo=I",
        "hdnIdContato=007",
        "hdnIdParticipante=12",
        "hdnIdUsuarioExterno=15",
        "txtDias=30",
    ] {
        assert!(campos.split('&').any(|par| par == campo), "falta {campo}");
    }
    assert!(
        campos
            .split('&')
            .filter_map(|par| par.strip_prefix("pwdSenha="))
            .eq([senha_da_bancada.as_str()])
    );
    for (passo, esperado) in [
        (&passos[11], "contato_auto_completar_acesso_externo"),
        (&passos[12], "acesso_externo_dados_destinatario"),
    ] {
        assert_eq!(
            (passo.metodo, passo.operacao, passo.status),
            ("POST", esperado, 200)
        );
        assert!(!gravacao::corpo(passo.interacao).is_empty());
    }
    let dom = arvore(&tela);
    for (passo, prefixo) in [(&passos[11], AUTOCOMPLETE), (&passos[12], COMPLEMENTO)] {
        let relativo = url_de_autocomplete(&dom, prefixo).expect("consulta publicada na tela");
        let endereco = format!("{}/{relativo}", instalacao.url_base());
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(endereco.as_str()),
            "consulta publicada deve ser a que foi gravada"
        );
    }
    let contatos = RespostaAjax::ler(html(&passos[11]).as_str()).expect("XML do autocomplete");
    assert!(contatos.raiz_tem_nome("itens"));
    let opcoes = contatos.elementos("item");
    assert!(!opcoes.is_empty());
    assert!(opcoes.iter().all(|no| {
        no.atributo("id")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
            && no
                .atributo("descricao")
                .is_some_and(|s| !s.trim().is_empty())
    }));
    let dados = RespostaAjax::ler(html(&passos[12]).as_str()).expect("XML do complemento");
    assert!(dados.raiz_tem_nome("complementos"));
    let complementos = dados.elementos("complemento");
    for campo in ["IdUsuarioExterno", "IdParticipante", "Email"] {
        assert_eq!(
            complementos
                .iter()
                .filter(|no| no.atributo("nome") == Some(campo))
                .count(),
            1,
            "a resposta deve publicar um único complemento {campo}"
        );
    }
    assert!(aceite_302(gravacao::localizacao(pos.interacao), &url, &id));
    assert!(ler(&instalacao, &tela, &id).unwrap().is_empty());
    let liberacoes = ler(&instalacao, &html(depois), &id).unwrap();
    let [liberado] = liberacoes.as_slice() else {
        panic!("a lista relida deve mostrar uma única liberação nova");
    };
    assert!(
        !liberado.id.is_empty()
            && liberado.cancelada_em.is_empty()
            && !liberado.validade.is_empty()
    );
}
