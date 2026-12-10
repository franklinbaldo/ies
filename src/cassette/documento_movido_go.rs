//! Replay de uma ida em Goiás. Nenhuma solicitação ao SEI é executada.
use super::acervo::gravacao;
use super::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::arvore_processo::{
    ArvoreLida, barra_do_no, ler_arvore, ler_destinos_dos_movidos, nup_declarado_na_arvore,
};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::localizar_formulario;
use crate::tela_html::{HtmlServido, arvore};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn consulta(url: &str) -> ConsultaDoControlador<'_> {
    ConsultaDoControlador::da_url(url.split_once('?').map(|(_, query)| query))
        .unwrap_or_else(|_| panic!("consulta da gravação legível"))
}

fn html(interacao: &Value) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(interacao).expect("resposta HTML conferida"))
}

fn arvore_lida(interacao: &Value, html: &HtmlServido) -> ArvoreLida {
    let nup = nup_declarado_na_arvore(html).expect("NUP publicado na árvore");
    let id = gravacao::id_procedimento(interacao).expect("ID decimal publicado na resposta");
    ler_arvore(html, &nup, &id).unwrap_or_else(|_| panic!("árvore reconhecida"))
}

fn conferir_oferta(antes: &HtmlServido, tela: &Value, origem: &str, documento: &str) {
    let barra = barra_do_no(antes.as_str(), documento)
        .ok()
        .flatten()
        .expect("barra do documento original");
    let dom = arvore(&barra);
    let ofertas = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter_map(|url| {
            ConsultaDoControlador::da_url(url.split_once('?').map(|(_, query)| query)).ok()
        })
        .filter(|c| c.acao() == Ok("documento_mover"))
        .collect::<Vec<_>>();
    let [oferta] = ofertas.as_slice() else {
        panic!("uma oferta de mover na barra do documento");
    };
    assert!(oferta.unico("id_procedimento") == Ok(origem));
    assert!(oferta.unico("id_documento") == Ok(documento));
    assert!(gravacao::id_procedimento(tela).as_deref() == Some(origem));
    assert!(gravacao::parametro(tela, "id_documento") == [documento]);

    let html_da_tela = html(tela);
    let dom = arvore(&html_da_tela);
    let form = localizar_formulario(&dom, "frmDocumentoMover")
        .unwrap_or_else(|_| panic!("formulário de movimentação"));
    let envio = consulta(
        form.atributo("action")
            .expect("ação publicada no formulário"),
    );
    assert!(envio.acao() == Ok("documento_mover"));
    assert!(envio.unico("id_procedimento") == Ok(origem));
    assert!(envio.unico("id_documento") == Ok(documento));
    for nome in [
        "txtProcedimentoDestino",
        "hdnIdProcedimentoDestino",
        "txaMotivo",
    ] {
        assert_eq!(
            form.descendentes()
                .filter(|n| n.atributo("name") == Some(nome))
                .count(),
            1
        );
    }
}

#[test]
#[ignore = "cassette pública de Goiás em IES_ACERVO_CACHE; sem rede"]
fn replay_documento_movido_go_confere_origem_e_destino() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/documento-mover-cancelar-go--a152c0306b45.md");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let passo = |numero: usize, metodo, operacao, status| {
        let r = passos.get(numero - 1).expect("posição da gravação");
        assert_eq!((r.metodo, r.operacao, r.status), (metodo, operacao, status));
        r.interacao
    };

    let antes = passo(37, "GET", "procedimento_visualizar", 200);
    let tela = passo(38, "GET", "documento_mover", 200);
    let ajax = passo(39, "POST", "protocolo_RI1023", 200);
    let post = passo(40, "POST", "documento_mover", 302);
    let origem = passo(41, "GET", "procedimento_visualizar", 200);
    let destino = passo(42, "GET", "procedimento_visualizar", 200);
    let ids = gravacao::parametro(post, "id_documento");
    let [documento] = ids.as_slice() else {
        panic!("documento único no POST");
    };
    let documento = *documento;
    let url_antes = antes["response"]["url"].as_str().unwrap_or("");
    let url_releitura = origem["response"]["url"].as_str().unwrap_or("");
    let antes_html = html(antes);
    let antes = arvore_lida(antes, &antes_html);
    let origem_id = antes.processo.id.as_str();
    let escopo_aceito = crate::documento_mover::url_de_arvore_processual(url_antes, origem_id);
    let consulta_antes = consulta(url_antes);
    let ids_documentais = consulta_antes.valores("id_documento").collect::<Vec<_>>();
    let mesma_arvore_processual = url_antes == url_releitura
        && escopo_aceito
        && consulta_antes.acao() == Ok("procedimento_visualizar")
        && consulta_antes.unico("id_procedimento") == Ok(origem_id)
        && (ids_documentais.is_empty() || ids_documentais == [""]);
    assert!(
        mesma_arvore_processual,
        "escopo da árvore original: mesma URL={}, escopo reutilizável={}, ação processual={}, mesmo processo={}, sem vínculo documental={}",
        url_antes == url_releitura,
        escopo_aceito,
        consulta_antes.acao() == Ok("procedimento_visualizar"),
        consulta_antes.unico("id_procedimento") == Ok(origem_id),
        ids_documentais.is_empty() || ids_documentais == [""]
    );
    assert!(gravacao::id_procedimento(post).as_deref() == Some(origem_id));
    conferir_oferta(&antes_html, tela, origem_id, documento);
    let original = antes
        .documentos
        .iter()
        .find(|d| d.id == documento)
        .expect("documento na origem antes do POST");
    assert!(
        !antes
            .documentos_movidos
            .iter()
            .any(|m| { m.id.split_once('-').is_some_and(|(id, _)| id == documento) })
    );

    let xml = crate::transporte::corpo::legivel(
        &gravacao::corpo(ajax),
        ajax["response"]["encoding"]
            .as_str()
            .filter(|e| !e.is_empty()),
    )
    .unwrap_or_else(|_| panic!("XML publicado pela consulta do destino"));
    let consultado = crate::processo_anexar::ler_destino(&HtmlServido::de_teste(&xml))
        .unwrap_or_else(|_| panic!("identidade do destino no AJAX"));
    assert!(consultado.id != origem_id);

    let location = consulta(gravacao::localizacao(post).expect("Location original"));
    assert!(location.acao() == Ok("documento_mover"));
    assert!(location.unico("resultado") == Ok("1"));
    assert!(location.unico("id_procedimento") == Ok(origem_id));
    let composto = location
        .unico("id_documento")
        .expect("nó movido no Location");
    assert!(
        composto
            .split_once('-')
            .is_some_and(|(id, _)| id == documento)
    );

    let origem_html = html(origem);
    let mut origem = arvore_lida(origem, &origem_html);
    assert!(origem.processo == antes.processo);
    assert!(origem.documentos_incluidos && !origem.pastas_nao_carregadas);
    assert!(!origem.documentos.iter().any(|d| d.id == documento));
    ler_destinos_dos_movidos(&instalacao, origem_html.as_str(), &mut origem)
        .unwrap_or_else(|_| panic!("vínculo da saída com o destino"));
    let movido = origem
        .documentos_movidos
        .iter()
        .find(|m| m.id == composto)
        .expect("nó movido com a identidade do Location");
    assert!(!movido.presente_entre_os_documentos);
    assert!(movido.numero_sei == original.numero_sei);
    let vinculo = movido
        .destino
        .as_ref()
        .expect("destino publicado pelo nó movido");

    let url_destino = destino["response"]["url"].as_str().unwrap_or("");
    let consulta_destino = consulta(url_destino);
    let documentos_na_url = consulta_destino.valores("id_documento").count();
    let ids_processo = consulta_destino
        .valores("id_procedimento")
        .collect::<Vec<_>>();
    let destino = arvore_lida(destino, &html(destino));
    let arvore_completa = destino.documentos_incluidos && !destino.pastas_nao_carregadas;
    eprintln!(
        "Goiás destino: ação árvore={}, processo único confere={}, parâmetros id_documento={}, árvore documental completa={}, documento movido presente={}",
        consulta_destino.acao() == Ok("procedimento_visualizar"),
        ids_processo.as_slice() == [vinculo.id_procedimento.as_str()],
        documentos_na_url,
        arvore_completa,
        destino
            .documentos
            .iter()
            .any(|d| d.id == documento && d.numero_sei == original.numero_sei),
    );
    assert!(vinculo.id_procedimento == consultado.id && consultado.id == destino.processo.id);
    assert!(vinculo.numero == consultado.nup && consultado.nup == destino.processo.nup);
    let recebido = destino
        .documentos
        .iter()
        .find(|d| d.id == documento)
        .expect("documento normal na árvore do destino");
    assert!(recebido.numero_sei.is_some() && recebido.numero_sei == original.numero_sei);
}
