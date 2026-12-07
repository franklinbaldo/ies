//! Evidência offline da gravação e da limpeza de uma anotação na UnB.
use super::{TipoBloco, gravacao, ler_lista};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::resolver_link;
use crate::bloco_detalhe::{ItemDoBloco, ler_detalhe_anotacoes_literais};
use crate::bloco_estado::EstadoDoBloco;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::localizar_formulario;
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::url_observada::UrlHttps;
use std::path::{Path, PathBuf};

const LISTA_DOCUMENTOS: &str = "rel_bloco_protocolo_listar";
const ASSINATURAS: &str = "bloco_assinatura_listar";
const ANOTAR: &str = "rel_bloco_protocolo_alterar";
const FORMULARIO: &str = "frmRelBlocoProtocoloCadastro";

struct Contexto<'a> {
    instalacao: &'a Instalacao,
    bloco: &'a str,
    sistema: &'a str,
    unidade: &'a str,
    documento: &'a str,
}

fn url<'a>(resposta: &gravacao::Resposta<'a>) -> &'a str {
    resposta.interacao["response"]["url"]
        .as_str()
        .expect("URL da resposta gravada")
}

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    assert_eq!(resposta.status, 200);
    let mime = gravacao::mime(resposta.interacao);
    assert_eq!(mime, "text/html; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(resposta.interacao), &mime)
        .expect("HTML e charset gravados")
}

fn consulta<'a>(instalacao: &Instalacao, url: &'a str, acao: &str) -> ConsultaDoControlador<'a> {
    let destino = UrlHttps::interpretar(url).expect("URL HTTPS canônica da gravação");
    assert!(instalacao.autoriza_controlador(destino.host, destino.caminho));
    let consulta = ConsultaDoControlador::da_url(destino.consulta).expect("consulta canônica");
    assert_eq!(consulta.acao(), Ok(acao));
    assert!(consulta.sem_chaves_repetidas());
    assert!(consulta.valores("acao_ajax").next().is_none());
    assert!(
        consulta
            .unico("infra_hash")
            .is_ok_and(|hash| { hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) })
    );
    consulta
}

impl<'a> Contexto<'a> {
    fn gravado(instalacao: &'a Instalacao, url: &'a str) -> Self {
        let consulta = consulta(instalacao, url, ANOTAR);
        let id = |chave| {
            consulta
                .unico(chave)
                .ok()
                .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
                .expect("identidade decimal gravada")
        };
        Self {
            instalacao,
            bloco: id("id_bloco"),
            sistema: id("infra_sistema"),
            unidade: id("infra_unidade_atual"),
            documento: id("id_documento"),
        }
    }

    fn conferir_contexto(&self, consulta: &ConsultaDoControlador<'_>) {
        for (chave, esperado) in [
            ("id_bloco", self.bloco),
            ("infra_sistema", self.sistema),
            ("infra_unidade_atual", self.unidade),
        ] {
            assert!(
                consulta.unico(chave) == Ok(esperado),
                "contexto divergente: {chave}"
            );
        }
    }

    fn abrir_relativo(&self, href: &str, acao: &str, origem: &str) -> String {
        assert!(href.starts_with("controlador.php?"));
        let url = format!("{}/{href}", self.instalacao.url_base());
        let query = consulta(self.instalacao, &url, acao);
        self.conferir_contexto(&query);
        assert_eq!(query.acao_de_origem(), Ok(origem));
        assert!(query.unico("id_bloco_anotacao") == Ok(self.bloco));
        url
    }
}

fn unico<'a>(mut itens: impl Iterator<Item = Elemento<'a>>) -> Elemento<'a> {
    let primeiro = itens.next().expect("elemento original ausente");
    assert!(itens.next().is_none(), "elemento original repetido");
    primeiro
}

fn ler_item(
    contexto: &Contexto<'_>,
    blocos: &gravacao::Resposta<'_>,
    documentos: &gravacao::Resposta<'_>,
) -> (ItemDoBloco, HtmlServido) {
    assert_eq!((blocos.metodo, blocos.operacao), ("GET", ASSINATURAS));
    assert_eq!(
        (documentos.metodo, documentos.operacao),
        ("GET", LISTA_DOCUMENTOS)
    );
    let lista = ler_lista(&html(blocos), TipoBloco::Assinatura).expect("lista original de blocos");
    let bloco = lista
        .lista
        .itens
        .iter()
        .find(|b| b.numero == contexto.bloco)
        .expect("bloco gravado na lista");
    assert_eq!(bloco.estado, EstadoDoBloco::Gerado);
    let href = lista
        .href_do_bloco(contexto.bloco)
        .expect("oferta da lista de documentos");
    let alvo = resolver_link(
        contexto.instalacao,
        url(blocos),
        href,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(contexto.bloco),
    )
    .expect("link assinado da lista de documentos");
    assert!(
        alvo == url(documentos),
        "GET de documentos tem de vir da oferta gravada"
    );
    let query = consulta(contexto.instalacao, &alvo, LISTA_DOCUMENTOS);
    contexto.conferir_contexto(&query);
    assert_eq!(query.acao_de_origem(), Ok(ASSINATURAS));
    let html = html(documentos);
    let detalhe =
        ler_detalhe_anotacoes_literais(&html, contexto.bloco, TipoBloco::Assinatura, bloco.estado)
            .expect("leitura literal dos documentos do bloco");
    assert_eq!(detalhe.total_declarado, 1);
    let Ok([item]) = <[ItemDoBloco; 1]>::try_from(detalhe.itens) else {
        panic!("um documento no bloco");
    };
    (item, html)
}

fn conferir_oferta(
    contexto: &Contexto<'_>,
    tela: &HtmlServido,
    formulario: &gravacao::Resposta<'_>,
) {
    let dom = arvore(tela);
    let tabela = unico(dom.com_id("tblProtocolosBlocos"));
    let link = unico(tabela.elementos("a").filter(|a| {
        a.elementos("img")
            .any(|imagem| imagem.atributo("title") == Some("Anotações"))
    }));
    assert_eq!(link.atributo("href"), Some("javascript:void(0);"));
    let onclick = link.atributo("onclick").expect("abertura modal na linha");
    let href = onclick
        .strip_prefix("infraLimparFormatarTrAcessada(this.parentNode.parentNode);acaoAlterar('")
        .and_then(|v| v.strip_suffix("');"))
        .expect("ação literal de Anotações");
    let alvo = contexto.abrir_relativo(href, ANOTAR, LISTA_DOCUMENTOS);
    assert!(
        alvo == url(formulario),
        "oferta deve coincidir com o GET gravado"
    );
    let query = consulta(contexto.instalacao, &alvo, ANOTAR);
    assert_eq!(query.unico("acao_retorno"), Ok(LISTA_DOCUMENTOS));
    assert!(query.unico("id_documento") == Ok(contexto.documento));
    assert!(dom.elementos("script").any(|s| {
        let codigo = s.texto();
        codigo.contains("function acaoAlterar(link)")
            && codigo.contains("infraAbrirJanelaModal(link,")
    }));
}

fn conferir_formulario(
    contexto: &Contexto<'_>,
    resposta: &gravacao::Resposta<'_>,
    post: &gravacao::Resposta<'_>,
) -> (String, Vec<String>) {
    let html = html(resposta);
    let dom = arvore(&html);
    assert!(dom.com_id("lnkInfraUnidade").next().is_none());
    assert_eq!(
        unico(dom.com_id("divInfraBarraLocalizacao")).texto().trim(),
        "Anotações"
    );
    let form = localizar_formulario(&dom, FORMULARIO).expect("formulário original de Anotações");
    assert_eq!(form.atributo("method"), Some("post"));
    assert_eq!(form.atributo("onsubmit"), Some("return OnSubmitForm();"));
    assert!(!form.presente("enctype") && !form.presente("accept-charset"));
    let action = form.atributo("action").expect("action publicada");
    let alvo = contexto.abrir_relativo(action, ANOTAR, ANOTAR);
    assert!(
        alvo == url(post),
        "action do formulário deve coincidir com o POST gravado"
    );
    let query = consulta(contexto.instalacao, &alvo, ANOTAR);
    assert!(query.valores("id_documento").next().is_none());
    for (nome, valor) in [
        ("hdnInfraTipoPagina", "2"),
        ("hdnIdProtocolo", contexto.documento),
        ("hdnIdBloco", contexto.bloco),
    ] {
        let campo = unico(
            form.elementos("input")
                .filter(|e| e.atributo("name") == Some(nome)),
        );
        assert_eq!(campo.atributo("type"), Some("hidden"));
        assert!(!campo.presente("disabled") && campo.atributo("value") == Some(valor));
    }
    let texto = unico(
        form.elementos("textarea")
            .filter(|e| e.atributo("name") == Some("txtAnotacao")),
    );
    assert_eq!(texto.atributo("maxlength"), Some("2000"));
    assert!(!texto.presente("disabled") && !texto.presente("readonly"));
    let salvar = unico(
        form.elementos("button")
            .filter(|e| e.atributo("name") == Some("sbmAlterarRelBlocoProtocolo")),
    );
    assert_eq!(salvar.atributo("type"), Some("submit"));
    assert_eq!(salvar.atributo("value"), Some("Salvar"));
    assert!(!salvar.presente("disabled"));
    let mut voltas = Vec::new();
    let mut validador = false;
    for script in dom.elementos("script") {
        let js = script.texto();
        let linhas = js.lines().map(str::trim).collect::<Vec<_>>();
        validador |= linhas
            .windows(3)
            .any(|w| w == ["function validarCadastroRI1297() {", "return true;", "}"])
            && linhas.windows(3).any(|w| {
                w == [
                    "function OnSubmitForm() {",
                    "return validarCadastroRI1297();",
                    "}",
                ]
            });
        voltas.extend(linhas.iter().filter_map(|linha| {
            linha
                .strip_prefix("window.parent.location = '")?
                .strip_suffix("';")
                .map(str::to_owned)
        }));
    }
    assert!(validador);
    (texto.texto(), voltas)
}

fn conferir_post(
    contexto: &Contexto<'_>,
    post: &gravacao::Resposta<'_>,
    releitura: &gravacao::Resposta<'_>,
) -> String {
    assert_eq!((post.metodo, post.operacao), ("POST", ANOTAR));
    let request = post.interacao["request"]
        .as_object()
        .expect("metadados do POST");
    assert_eq!(request.len(), 4);
    assert!(
        ["method", "operation", "operation_parameter", "pathname"]
            .into_iter()
            .all(|k| request.contains_key(k))
    );
    assert!(gravacao::localizacao(post.interacao).is_none());
    let (anotacao, voltas) = conferir_formulario(contexto, post, post);
    let [volta, repetida] = voltas.as_slice() else {
        panic!("duas publicações do retorno no JavaScript original");
    };
    assert!(volta == repetida);
    let (href, ancora) = volta
        .split_once('#')
        .expect("retorno aponta para a âncora da linha");
    assert!(ancora == format!("ID-{}-{}", contexto.documento, contexto.bloco));
    let consulta = href
        .strip_prefix("controlador.php?")
        .expect("retorno ao controlador");
    let mut pares: Vec<_> = consulta.split('&').collect();
    let posicao = pares
        .iter()
        .position(|p| p.starts_with("seiRandom="))
        .expect("seiRandom publicado");
    let sei_random = pares.remove(posicao).strip_prefix("seiRandom=").unwrap();
    assert!(sei_random.len() == 13 && sei_random.bytes().all(|b| b.is_ascii_alphanumeric()));
    assert!(!pares.iter().any(|p| p.starts_with("seiRandom=")));
    // A projeção canônica confere a rota e a identidade, sem navegar o retorno do modal.
    let projecao = format!("controlador.php?{}", pares.join("&"));
    contexto.abrir_relativo(&projecao, LISTA_DOCUMENTOS, ANOTAR);
    let alvo_html = format!("{}/{href}", contexto.instalacao.url_base());
    assert!(
        alvo_html != url(releitura),
        "releitura gravada vem da lista independente"
    );
    let html = html(releitura);
    let dom = arvore(&html);
    let tabela = unico(dom.com_id("tblProtocolosBlocos"));
    unico(
        tabela
            .elementos("a")
            .filter(|e| e.atributo("name") == Some(ancora)),
    );
    anotacao
}

#[test]
#[ignore = "ZIP UnB verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_da_anotacao_e_limpeza_de_documento_no_bloco_unb() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
        .expect("ZIP UnB no cache");
    let gravada = conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade da gravação");
    assert_eq!(gravada.instalacao, "unb");
    let instalacao = gravacao::instalacao(&gravada.json).expect("instalação gravada");
    let respostas = gravacao::respostas(&gravada.json);
    let passo = |n: usize| &respostas[n - 1];
    let contexto = Contexto::gravado(&instalacao, url(passo(79)));
    assert_eq!(
        respostas
            .iter()
            .filter(|r| r.metodo == "POST" && r.operacao == ANOTAR)
            .count(),
        2
    );
    let (apos_salvar, _) = ler_item(&contexto, passo(89), passo(90));
    let (apos_limpar, _) = ler_item(&contexto, passo(122), passo(123));
    assert!(!apos_salvar.anotacoes.is_empty());
    assert!(apos_limpar.anotacoes.is_empty());
    assert!(
        apos_salvar.processo == apos_limpar.processo
            && apos_salvar.documento == apos_limpar.documento
            && apos_salvar.tipo == apos_limpar.tipo
    );
    for (blocos, documentos, form, post, esperado) in [
        (77, 78, 79, 84, &apos_limpar),
        (81, 82, 83, 84, &apos_limpar),
        (110, 111, 112, 117, &apos_salvar),
        (114, 115, 116, 117, &apos_salvar),
    ] {
        let formulario = passo(form);
        assert_eq!((formulario.metodo, formulario.operacao), ("GET", ANOTAR));
        let (item, tela) = ler_item(&contexto, passo(blocos), passo(documentos));
        assert!(
            &item == esperado,
            "mesma identidade e anotação na lista antes do POST {post}"
        );
        conferir_oferta(&contexto, &tela, formulario);
        let (publicada, voltas) = conferir_formulario(&contexto, formulario, passo(post));
        assert!(publicada == item.anotacoes);
        assert!(matches!(voltas.as_slice(), [a, b] if a.is_empty() && b.is_empty()));
    }
    assert!(conferir_post(&contexto, passo(84), passo(90)) == apos_salvar.anotacoes);
    assert!(conferir_post(&contexto, passo(117), passo(123)) == apos_limpar.anotacoes);
    println!(
        "UnB: quatro ofertas e formulários, dois POSTs 200 sem corpo de requisição, gravação e limpeza conferidas por GET independente"
    );
}
