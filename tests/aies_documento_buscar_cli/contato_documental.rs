use super::*;
use iesei::pesquisa_documento::contato::{Criterios, registrar_pagina, registrar_sem_resultado};

const ROTULO: &str = "Contato documental";

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    banco
        .execute(
            "INSERT INTO pesquisa_contato_consulta VALUES (?1,?2,'TESTE',?3)",
            rusqlite::params![instalacao.url_base(), CENARIO, ROTULO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO pesquisa_contato_item VALUES (?1,?2,'TESTE',?3,0,'007',?3)",
            rusqlite::params![instalacao.url_base(), CENARIO, ROTULO],
        )
        .unwrap();
    let criterios = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "",
        observacao: "",
        id_contato: "007",
        papel: "interessado,destinatario",
    };
    for pagina in 1..=2 {
        let id = pagina.to_string();
        documento_versoes::guardar(
            banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: id.clone(),
                id_procedimento: pagina.to_string(),
                numero_processo: format!("00002.{pagina:06}/2026-00"),
                numero: format!("{pagina:07}"),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Pessoa de teste".into(),
                    unidade: "TESTE".into(),
                    modificacao: "01/11/2026".into(),
                    html_corpo: "<p>Registro sintético</p>".into(),
                }],
            },
        )
        .unwrap();
        registrar_pagina(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            criterios,
            &PaginaObservada {
                pagina,
                inicio: u64::from(pagina),
                fim: u64::from(pagina),
                total_declarado: 2,
                linhas: vec![LinhaPaginada {
                    id_documento: id,
                    rotulo: "Despacho".into(),
                    unidade: Some("TESTE".into()),
                    inclusao: Some("01/11/2026".into()),
                    id_anexo: None,
                }],
            },
        )
        .unwrap();
    }
    registrar_sem_resultado(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios {
            papel: "remetente",
            ..criterios
        },
    )
    .unwrap();
}

#[test]
fn cli_documento_contato_preserva_papeis_paginacao_e_zero() {
    for (extra, requisicoes, resultado, papeis) in [
        (
            &[
                "--papel-contato",
                "destinatario",
                "--papel-contato",
                "interessado",
                "--pagina",
                "2",
            ][..],
            5,
            "lista",
            &["interessado", "destinatario"][..],
        ),
        (
            &["--papel-contato", "remetente"][..],
            4,
            "sem_resultado",
            &["remetente"][..],
        ),
    ] {
        let pasta = Pasta::nova();
        let mut args = vec!["--json", "documento", "buscar", "--contato", ROTULO];
        args.extend_from_slice(extra);
        let saida =
            executar_com_estado(&pasta, &args, EstadoDeBusca::ContatoDocumental(requisicoes));
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(
            json["contato"],
            serde_json::json!({"id":"007","rotulo":ROTULO,"papeis":papeis})
        );
        assert_eq!(json["resultado"], resultado);
        assert_eq!(json["requisicoes"], requisicoes);
        if resultado == "lista" {
            assert_eq!(json["total_declarado"], 2);
            assert_eq!(
                json["faixa_observada"],
                serde_json::json!({"inicio": 2, "fim": 2})
            );
            let documentos = json["documentos"].as_array().unwrap();
            assert_eq!(documentos.len(), 1);
            assert_eq!(documentos[0]["numero_sei"], "0000002");
        }
    }
}
