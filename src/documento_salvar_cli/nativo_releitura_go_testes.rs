//! Projeções para verificar a releitura a partir do POST observado em Goiás.
use super::{Conferencia, Protocolo, conferir};
use crate::tela_html::HtmlServido;
use serde_json::{Map, Value, json};

fn protocolo(versao: &Value, dados: &Value, atributos: &Map<String, Value>) -> Protocolo {
    let config = json!({
        "sei": {"versao": versao, "urlSalvar": "controlador_rest.php"},
        "initialData": dados,
        "rootsAttributes": atributos,
    });
    // Impede que o HTML de uma seção termine o script da projeção.
    let config = config.to_string().replace('<', "\\u003c");
    let html = format!("<script>window.INFRA_EDITOR_CONFIG = {config};</script>");
    Protocolo::ler(&HtmlServido::de_teste(&html)).unwrap()
}

#[test]
#[ignore = "requer a cassette privada em IES_CASSETTE_EDITOR_GO; sem rede"]
fn replay_editor_go_privado_confere_prova_parcial() {
    let caminho = std::env::var_os("IES_CASSETTE_EDITOR_GO").expect("caminho da cassette privada");
    let bytes = std::fs::read(caminho).expect("leitura da cassette privada");
    let captura: Value = serde_json::from_slice(&bytes).expect("JSON da cassette privada");
    conferir_cassette(&captura);
}

#[test]
#[ignore = "requer as duas montagens privadas em IES_EDITOR_GO_JORNADA"]
fn replay_editor_go_jornada_confere_vizinhas_com_as_quebras_originais() {
    let pasta = std::env::var_os("IES_EDITOR_GO_JORNADA").expect("diretório das montagens");
    let pasta = std::path::Path::new(&pasta);
    let ler = |nome| {
        let bytes = std::fs::read(pasta.join(nome)).expect("montagem original do CKEditor");
        let html = HtmlServido::do_corpo(&bytes, "text/html; charset=iso-8859-1").unwrap();
        Protocolo::ler(&html).unwrap()
    };
    let antes = ler("antes-editor-montar.html");
    let depois = ler("depois-editor-montar.html");
    assert_eq!(antes.versao().map(|v| v.numero()), Some(1));
    assert_eq!(antes.secoes().len(), 8);
    assert_eq!(depois.secoes().len(), 8);
    let principal = depois.principal().unwrap();
    let guardada = depois
        .secoes()
        .iter()
        .find(|s| s.nome == principal)
        .unwrap();
    assert!(guardada.html.contains("JORNADA-IES-GO-20261208"));
    assert!(guardada.html.contains("lnkSei8461706"));
    assert_eq!(
        conferir(&antes, &depois, 2, &guardada.html),
        Conferencia::Integral
    );
}

#[test]
#[ignore = "requer a visualização e a montagem privadas em IES_EDITOR_GO_JORNADA"]
fn replay_editor_go_foto_da_v2_preserva_referencia_para_editar_de_novo() {
    use super::super::copia_renderizada::corpo_editado;
    use crate::foto_documento::preparar_html;
    use crate::instalacao::Instalacao;

    let pasta = std::env::var_os("IES_EDITOR_GO_JORNADA").unwrap();
    let pasta = std::path::Path::new(&pasta);
    let ler = |nome| {
        let bytes = std::fs::read(pasta.join(nome)).unwrap();
        HtmlServido::do_corpo(&bytes, "text/html; charset=iso-8859-1").unwrap()
    };
    let html = ler("documento-v2-visualizacao-original.html");
    let origem = Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap();
    let copia = preparar_html(html, &origem, "8461704").unwrap();
    assert!(!copia.contains("infra_hash"));
    let montagem = Protocolo::ler(&ler("depois-editor-montar.html")).unwrap();
    let editado = copia.replacen("JORNADA-IES-GO-20261208", "SEGUNDA-EDICAO-GO", 1);
    let corpo = corpo_editado(
        &copia,
        &editado,
        montagem.secoes(),
        montagem.principal().unwrap(),
    )
    .expect("a cópia local conserva a região editável do editor");
    assert!(corpo.contains("SEGUNDA-EDICAO-GO"));
    assert!(corpo.contains(r#"id="lnkSei8461706""#));
}

fn conferir_cassette(captura: &Value) {
    assert!(captura["schema"] == "ies-cassette-editor-privada-v1");
    assert!(captura["ambiente"] == "GO treinamento");
    assert!(captura["versao_sei"] == "5.0.3");
    assert!(captura["post"]["acao"] == "editor_salvar_conteudo");
    assert!(captura["resposta"]["status"] == 200);

    let corpo: Value = serde_json::from_str(
        captura["post"]["corpo_original"]
            .as_str()
            .expect("corpo do POST"),
    )
    .expect("JSON do POST");
    let resposta: Value = serde_json::from_str(
        captura["resposta"]["corpo_original"]
            .as_str()
            .expect("corpo do aceite"),
    )
    .expect("JSON do aceite");
    let montagem = &captura["releitura"]["montagem"];
    assert!(captura["antes"]["versao"] == 4 && corpo["versao"] == 4);
    assert!(resposta["versao"] == 5 && montagem["versao"] == 5);
    assert!(
        captura["releitura"]["documento_visualizar"]["mesmo_documento"].as_bool() == Some(true)
    );

    let mut atributos = Map::new();
    for atributo in montagem["atributos"]
        .as_array()
        .expect("atributos das raízes")
    {
        let nome = atributo["nome"].as_str().expect("nome da raiz");
        let indicacoes = json!({
            "principal": atributo["principal"].as_bool().expect("raiz principal"),
            "somenteLeitura": atributo["somenteLeitura"].as_bool().expect("raiz somente leitura"),
        });
        assert!(atributos.insert(nome.into(), indicacoes).is_none());
    }
    let mut envio = Map::new();
    for secao in corpo["secoesConteudo"].as_array().expect("seções do POST") {
        let nome = secao["nome"].as_str().expect("nome da seção");
        let html = secao["html"].as_str().expect("HTML enviado");
        assert!(
            envio
                .insert(nome.into(), Value::String(html.into()))
                .is_none()
        );
    }
    assert_eq!(envio.len(), 8);
    assert_eq!(atributos.len(), envio.len());

    // O POST dá o conteúdo esperado. A captura não contém initialData pré-edição.
    let anterior = protocolo(&corpo["versao"], &Value::Object(envio), &atributos);
    let relido = protocolo(&montagem["versao"], &montagem["initialData"], &atributos);
    let principal = anterior.principal().expect("uma única raiz principal");
    let editado = anterior
        .secoes()
        .iter()
        .find(|secao| secao.nome == principal)
        .expect("seção principal enviada");
    assert_eq!(
        conferir(&anterior, &relido, 5, &editado.html),
        Conferencia::PrincipalComprovada
    );
}

#[test]
fn projeta_cassette_go_sintetica_sem_html_privado() {
    let secoes: Vec<_> = (0..8)
        .map(|i| json!({"nome": format!("raiz{i}"), "html": "<p>Mês</p>"}))
        .collect();
    let atributos: Vec<_> = (0..8)
        .map(|i| json!({"nome": format!("raiz{i}"), "principal": i == 0, "somenteLeitura": false}))
        .collect();
    let mut dados: Map<String, Value> = (0..8)
        .map(|i| (format!("raiz{i}"), json!("<p>Mês</p>")))
        .collect();
    dados.insert("raiz1".into(), json!("<p>M&ecirc;s</p>"));
    let post = json!({"versao": 4, "secoesConteudo": secoes});
    let captura = json!({
        "schema": "ies-cassette-editor-privada-v1",
        "ambiente": "GO treinamento",
        "versao_sei": "5.0.3",
        "antes": {"versao": 4},
        "post": {"acao": "editor_salvar_conteudo", "corpo_original": post.to_string()},
        "resposta": {"status": 200, "corpo_original": "{\"versao\":5}"},
        "releitura": {
            "documento_visualizar": {"mesmo_documento": true},
            "montagem": {"versao": 5, "initialData": dados, "atributos": atributos},
        },
    });
    conferir_cassette(&captura);
}
