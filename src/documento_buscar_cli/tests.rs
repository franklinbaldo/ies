//! RED/GREEN da borda de `ies documento buscar`: JSON das três respostas,
//! termo e gramática Clap. Sem rede.
use super::*;
use crate::formulario_web::tests::instalacao;
use crate::formulario_web::{Redirecionamento302, RespostaDoEnvio};
use crate::pesquisa_web::alvo::AlvoDaPesquisa;
use crate::pesquisa_web::documentos::{
    DocumentoEncontrado, EmDocumentos, ListaDeDocumentos, tests_fixtures::localizacao_de_documento,
};
use crate::pesquisa_web::resposta::FaixaDaPesquisa;
use crate::pesquisa_web::tests_fixtures::url_do_envio;
use crate::processo::NumeroProcesso;

fn busca(resposta: RespostaDeDocumentos, requisicoes: u8) -> BuscaRealizada<RespostaDeDocumentos> {
    BuscaRealizada {
        unidade: "UNIDADE TESTE".to_owned(),
        resposta,
        proxima_pagina: None,
        requisicoes,
        trabalho: None,
        contato_resolvido: None,
        contato_avancado: None,
        oferta_paginacao: None,
    }
}

fn base(resultado: &str, requisicoes: u8) -> Value {
    json!({
        "resultado": resultado,
        "termo": "0001",
        "unidade": "UNIDADE TESTE",
        "origem": "web",
        "requisicoes": requisicoes,
    })
}

fn com(mut valor: Value, extra: &Value) -> Value {
    valor
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    valor
}

#[test]
fn documento_unico_publica_so_os_ids_internos() {
    let localizacao = localizacao_de_documento("4321", "8765");
    let enviada = RespostaDoEnvio::Redirecionamento(Redirecionamento302::sintetico(
        Some(&localizacao),
        &url_do_envio(),
    ));
    let resposta = EmDocumentos::interpretar(enviada, &instalacao())
        .unwrap()
        .resposta;
    assert_eq!(
        json_da_busca("0001", &busca(resposta, 3)),
        com(
            base("documento_unico", 3),
            &json!({"documento": {"id": "8765"}, "processo": {"id": "4321"}})
        )
    );
}

#[test]
fn lista_publica_total_faixa_e_documentos_observados() {
    let lista = ListaDeDocumentos {
        documentos: vec![DocumentoEncontrado {
            numero_sei: "0001018".to_owned(),
            rotulo: "Despacho".to_owned(),
            processo: NumeroProcesso::novo("00001.000011/2026-00").unwrap(),
            unidade: "TESTE".to_owned(),
            data: DataObservada::Inclusao("12/10/2026".to_owned()),
            anexo: true,
            oferta_trabalho: Some(crate::pesquisa_web::documentos::OfertaDeTrabalhoDocumental {
                href: "controlador.php?acao=procedimento_trabalhar&infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
                id_documento: "3018".to_owned(),
            }),
        }],
        total_declarado: 16,
        faixa: FaixaDaPesquisa {
            inicio: 11,
            fim: 12,
        },
        linhas_ausentes_da_faixa: 1,
    };
    let realizada = busca(RespostaDeDocumentos::Lista(lista), 4);
    let json = json_da_busca("0001", &realizada).to_string();
    assert!(!json.contains("infra_hash"));
    assert!(!json.contains("procedimento_trabalhar"));
    // Goiás: a faixa da barra é publicada com as posições sem linha.
    assert!(humano("0001", &realizada).contains("faixa 11 a 12, 1 sem linha na tabela"));
    assert_eq!(
        json_da_busca("0001", &realizada),
        com(
            base("lista", 4),
            &json!({
                "total_declarado": 16,
                "faixa_observada": {"inicio": 11, "fim": 12},
                "linhas_ausentes_da_faixa": 1,
                "documentos": [{
                    "numero_sei": "0001018",
                    "rotulo": "Despacho",
                    "processo": "00001.000011/2026-00",
                    "unidade": "TESTE",
                    "inclusao": "12/10/2026",
                    "anexo": true
                }]
            })
        )
    );
}

#[test]
fn sem_resultado_publica_total_zero_sem_faixa() {
    assert_eq!(
        json_da_busca("0001", &busca(RespostaDeDocumentos::SemResultado, 3)),
        com(
            base("sem_resultado", 3),
            &json!({"total_declarado": 0, "documentos": []})
        )
    );
}

#[test]
fn termo_recusa_controle_antes_de_aparar_e_vazio() {
    assert_eq!(validar_termo("  0001 "), Ok("0001"));
    assert_eq!(
        validar_termo("0001\n"),
        Err(TermoDeDocumentoInvalido::Controle)
    );
    assert_eq!(validar_termo("   "), Err(TermoDeDocumentoInvalido::Vazio));
    assert_eq!(validar_termo("00.1/2"), Ok("00.1/2"));
}

fn aceita(args: &[&str]) -> bool {
    use clap::Parser;
    let mut todos = vec!["ies", "documento"];
    todos.extend_from_slice(args);
    crate::Cli::try_parse_from(todos).is_ok()
}

#[test]
fn buscar_aceita_criterios_e_exige_pagina_positiva() {
    assert!(aceita(&["buscar", "0001018"]));
    assert!(aceita(&["buscar", "00010", "--pagina", "2"]));
    // A falta de critério efetivo é recusada na borda antes da configuração.
    assert!(aceita(&["buscar"]));
    assert!(aceita(&["buscar", "--texto", "contrato"]));
    assert!(aceita(&["buscar", "--numero-documento", "007"]));
    assert!(aceita(&["buscar", "001", "--numero-documento", "12/2026"]));
    assert!(!aceita(&["buscar", "--numero-documento", "  "]));
    assert!(!aceita(&["buscar", "--numero-documento", "7\n"]));
    assert!(!aceita(&["buscar", "--texto", "  "]));
    assert!(!aceita(&["buscar", "1", "--pagina", "0"]));
    assert!(aceita(&["buscar", "--assunto", "x"]));
    assert!(!aceita(&["buscar", "1", "2"]));
}

#[test]
fn publica_contato_avancado_no_zero_documental() {
    let mut resultado = busca(RespostaDeDocumentos::SemResultado, 4);
    resultado.contato_avancado = Some(crate::pesquisa_web::fluxo::ContatoSelecionado {
        id: "007".into(),
        rotulo: "Pessoa A".into(),
        papeis: vec!["remetente", "destinatario"],
    });
    let json = json_da_busca("", &resultado);
    assert_eq!(
        json["contato"],
        json!({"id":"007","rotulo":"Pessoa A","papeis":["remetente","destinatario"]})
    );
    assert_eq!(json["resultado"], "sem_resultado");
    assert!(humano("", &resultado).contains("Pessoa A"));
    assert!(humano("", &resultado).contains("remetente, destinatario"));
    assert!(humano("0001", &resultado).contains("0001"));
}
