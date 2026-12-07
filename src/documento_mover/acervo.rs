use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "cassette pública de Goiás verificada em IES_ACERVO_CACHE"]
fn replay_documento_mover_go_deriva_submissao_da_tela_original() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/documento-mover-cancelar-go--a152c0306b45.md");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let identificar = |passo, acao, metodo| {
        let r: &gravacao::Resposta<'_> = respostas.get(passo).expect("passo gravado");
        assert_eq!((r.operacao, r.metodo), (acao, metodo));
        r.interacao
    };
    let controle = identificar(0, "procedimento_controlar", "GET");
    let antes = identificar(36, "procedimento_visualizar", "GET");
    let formulario = identificar(37, "documento_mover", "GET");
    let ajax = identificar(38, "protocolo_RI1023", "POST");
    let resposta = identificar(39, "documento_mover", "POST");
    let id_origem = gravacao::id_procedimento(formulario).unwrap();
    let ids = gravacao::parametro(formulario, "id_documento");
    let [id_doc] = ids.as_slice() else {
        panic!("ID do documento único na ação")
    };
    let html_antes = HtmlServido::de_teste(&html_da_resposta(antes).unwrap());
    let url = oferta(&instalacao, html_antes.as_str(), &id_origem, id_doc)
        .unwrap_or_else(|_| panic!("CLI reconhece a oferta original"));
    assert!(formulario["response"]["url"].as_str() == Some(url.as_str()));
    let html = HtmlServido::de_teste(&html_da_resposta(formulario).unwrap());
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: codificacao_da_tela(&gravacao::mime(formulario)).unwrap(),
    };
    conferir_tela(&instalacao, &tela, &id_origem, id_doc)
        .unwrap_or_else(|_| panic!("CLI reconhece a tela original"));
    let xml = crate::transporte::corpo::legivel(
        &gravacao::corpo(ajax),
        ajax["response"]["encoding"].as_str(),
    )
    .unwrap();
    let destino = crate::processo_anexar::ler_destino(&HtmlServido::de_teste(&xml)).unwrap();
    let consulta = derivar_consulta_ajax(
        &IDENTIFICAR,
        &instalacao,
        &tela,
        url_ajax(html.as_str()).unwrap_or_else(|_| panic!("oferta AJAX")),
        &[("idProcedimento", &destino.nup)],
    )
    .unwrap_or_else(|_| panic!("CLI deriva a consulta publicada"));
    assert!(ajax["response"]["url"].as_str() == Some(consulta.url()));
    let html_controle = HtmlServido::de_teste(&html_da_resposta(controle).unwrap());
    let unidade = crate::controle_contexto::unidade_html(&crate::tela_html::arvore(&html_controle))
        .unwrap_or_else(|_| panic!("unidade da origem"))
        .expect("unidade exibida no Controle");
    let motivo = "Motivo de ensaio";
    let campos = [
        ("txtProcedimentoDestino", destino.nup.as_str()),
        ("txtIdentificacaoProcedimentoDestino", destino.tipo.as_str()),
        ("hdnIdProcedimentoDestino", destino.id.as_str()),
        ("txaMotivo", motivo),
    ];
    let pedido = derivar_submissao(&MOVER, &instalacao, &tela, Some(&unidade), &campos)
        .unwrap_or_else(|_| panic!("CLI deriva o POST a partir da tela original"));
    let corpo = std::str::from_utf8(pedido.corpo()).expect("formulário percent-encoded");
    for (nome, esperado) in campos {
        let bytes = match tela.codificacao {
            crate::formulario_web::CodificacaoDaTela::Utf8 => esperado.as_bytes().to_vec(),
            crate::formulario_web::CodificacaoDaTela::Iso88591 => esperado
                .chars()
                .map(|c| u8::try_from(u32::from(c)).unwrap())
                .collect(),
        };
        let valor: String = form_urlencoded::byte_serialize(&bytes).collect();
        let par = format!("{nome}={valor}");
        assert!(corpo.split('&').any(|presente| presente == par));
    }
    assert!(corpo.split('&').any(|par| par.starts_with("sbmMover=")));
    assert!(aceite(
        gravacao::localizacao(resposta).expect("302 gravado"),
        pedido.url(),
        &id_origem,
        id_doc,
    ));
}
