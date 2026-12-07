//! Prova da oferta, aceite e releitura da liberação integral no PEN1.
use super::{ler, link};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo;
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::instalacao::Instalacao;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::javascript::url_de_autocomplete;
use crate::tela_html::javascript::visitar_codigo;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

const FORMULARIO: &str = "frmAcessoExternoGerenciar";
const ACAO: AcaoDoSei = AcaoDoSei::AcessoExternoDisponibilizar;
const AUTOCOMPLETE: &str =
    "objAutoCompletarDestinatario = new infraAjaxAutoCompletar('hdnIdContato','txtDestinatario','";
const COMPLEMENTO: &str = "objAjaxComplementarDestinatario = new infraAjaxComplementar(null,'";

fn destino_do_script(codigo: &str) -> Option<Option<&str>> {
    let mut dentro = false;
    let mut existe = false;
    let mut url = None;
    visitar_codigo(codigo, |posicao, c, profundidade, ultimo| {
        let trecho = codigo.get(posicao..)?;
        if c == 'f' && profundidade == 0 && trecho.starts_with("function disponibilizar(") {
            if existe || matches!(ultimo, '=' | '(' | ',' | '[' | ':') {
                return None;
            }
            dentro = true;
            existe = true;
        } else if c == '}' && profundidade == 1 {
            dentro = false;
        }
        if dentro
            && c == '.'
            && let Some(atribuicao) = trecho.strip_prefix(".action")
            && let Some(literal) = atribuicao.trim_start().strip_prefix('=')
        {
            let valor = literal.trim_start().strip_prefix('\'')?;
            let (endereco, depois) = valor.split_once('\'')?;
            if !depois.trim_start().starts_with(';') || url.replace(endereco).is_some() {
                return None;
            }
        }
        Some(())
    })?;
    Some(url)
}

fn destino(instalacao: &Instalacao, html: &HtmlServido, processo: &str) -> Option<String> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO).ok()?;
    let mut botoes = form.com_id("btnDisponibilizar");
    let botao = botoes.next()?;
    if botoes.next().is_some() || botao.presente("disabled") {
        return None;
    }
    if !matches!(
        botao.atributo("onclick")?.trim(),
        "disponibilizar();" | "disponibilizar()" | "return disponibilizar();"
    ) {
        return None;
    }
    let mut resultado = None;
    for script in dom.elementos("script").filter(|script| {
        !script.presente("src")
            && script
                .atributo("type")
                .is_none_or(|tipo| tipo.trim().eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if codigo.contains("function disponibilizar(")
            && let Some(relativo) = destino_do_script(&codigo)?
        {
            let url = conferir_endereco_relativo(instalacao, relativo, ACAO, processo).ok()?;
            if resultado.replace(url).is_some() {
                return None;
            }
        }
    }
    resultado
}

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
            .then(|| link(&instalacao, html(p).as_str(), &id).ok())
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
    assert!(form.com_id("selEmailUnidade").any(|no| {
        no.elementos("option").any(|op| {
            op.atributo("value")
                .is_some_and(|v| !v.is_empty() && v != "null")
        })
    }));
    assert!(
        form.com_id("pwdSenha").next().is_some(),
        "senha pedida pela ação"
    );
    let url = destino(&instalacao, &tela, &id).expect("destino publicado em disponibilizar()");
    assert!(pos.interacao["response"]["url"].as_str() == Some(url.as_str()));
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
    let location = pos.interacao["response"]["headers"]
        .as_object()
        .and_then(|headers| {
            headers
                .iter()
                .find(|(nome, _)| nome.eq_ignore_ascii_case("location"))
        })
        .and_then(|(_, valor)| valor.as_str())
        .expect("redirecionamento observado");
    let consulta = crate::formulario_web::consulta_do_controlador(location, &url).unwrap();
    let consulta = ConsultaDoControlador::ler(consulta).unwrap();
    assert!(consulta.unico("id_procedimento") == Ok(id.as_str()));
    assert!(consulta.acao() == Ok(AcaoDoSei::AcessoExternoGerenciar.como_na_url()));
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
