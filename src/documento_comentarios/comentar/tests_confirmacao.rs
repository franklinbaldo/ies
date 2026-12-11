use super::*;
use crate::processo_comentarios::{ComentarioLido, VisaoDosComentarios};
use crate::transporte::FalhaTransporte;
use std::cell::Cell;

fn comentario(id: &str, texto: &str) -> ComentarioLido {
    ComentarioLido {
        id: id.to_owned(),
        data_hora: "10/12/2026 12:00:00".to_owned(),
        unidade: "TESTE".to_owned(),
        usuario: "operador".to_owned(),
        texto: texto.to_owned(),
        protocolo: None,
        tipo: None,
    }
}

fn lista(itens: Vec<ComentarioLido>) -> ComentariosLidos {
    ComentariosLidos {
        visao: VisaoDosComentarios::Protocolo,
        total_declarado: itens.len(),
        itens,
    }
}

#[test]
fn erro_pre_post_preserva_a_causa_e_nao_dispara_releitura() {
    let leituras = Cell::new(0);
    let erro = confirmar_com_releitura(
        SituacaoDoPost::AntesDoTransporte(anyhow::anyhow!("CookieDaSessaoIlegivel")),
        &lista(Vec::new()),
        "texto pedido",
        || {
            leituras.set(leituras.get() + 1);
            Ok(lista(Vec::new()))
        },
    )
    .unwrap_err();

    assert!(format!("{erro:#}").contains("CookieDaSessaoIlegivel"));
    assert!(!format!("{erro:#}").contains("ComentarioDocumentalNaoConfirmado"));
    assert_eq!(leituras.get(), 0);
}

#[test]
fn timeout_e_lista_nova_reportam_observacao_sem_atribuir_a_tentativa() {
    let antes = lista(vec![comentario("1", "antigo")]);
    let depois = lista(vec![comentario("2", "novo"), comentario("1", "antigo")]);
    let leituras = Cell::new(0);
    let erro = confirmar_com_releitura(
        SituacaoDoPost::SemAceite(FalhaTransporte::Rede.into()),
        &antes,
        "novo",
        || {
            leituras.set(leituras.get() + 1);
            Ok(depois)
        },
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(
        texto.contains("ComentarioDocumentalObservadoSemAceite"),
        "{texto}"
    );
    assert!(texto.contains("id 2"), "{texto}");
    assert!(texto.contains("Rede"), "{texto}");
    assert!(!texto.contains("Comentario 2 confirmado"), "{texto}");
    assert_eq!(leituras.get(), 1);
}

#[test]
fn sem_302_um_comentario_relido_nunca_vira_recibo() {
    let erro = confirmar_com_releitura(
        SituacaoDoPost::SemAceite(anyhow::anyhow!("Resposta sem aceite 302")),
        &lista(Vec::new()),
        "novo",
        || Ok(lista(vec![comentario("2", "novo")])),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(
        texto.contains("ComentarioDocumentalObservadoSemAceite"),
        "{texto}"
    );
    assert!(texto.contains("Resposta sem aceite 302"), "{texto}");
}

#[test]
fn aceite_302_e_lista_relida_mantem_o_recibo() {
    let id = confirmar_com_releitura(
        SituacaoDoPost::Aceito("2".to_owned()),
        &lista(Vec::new()),
        "novo",
        || Ok(lista(vec![comentario("2", "novo")])),
    )
    .unwrap();

    assert_eq!(id, "2");
}

#[test]
fn timeout_sem_novo_comentario_preserva_causa_e_instrucao() {
    let antes = lista(vec![comentario("1", "antigo")]);
    let erro = confirmar_com_releitura(
        SituacaoDoPost::SemAceite(FalhaTransporte::Rede.into()),
        &antes,
        "novo",
        || Ok(antes.clone()),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(
        texto.contains("ComentarioDocumentalNaoConfirmado"),
        "{texto}"
    );
    assert!(texto.contains("Rede"), "{texto}");
    assert!(
        texto.contains("consulte a lista antes de repetir"),
        "{texto}"
    );
}
