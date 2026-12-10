use super::execucao::{ReleituraArvoreAposPost, executar_com_oferta_desmentida};
use super::*;

#[test]
fn oferta_desmentida_usa_arvore_fresca_para_confirmar_a_escrita() {
    let (requisicoes, _, eventos, resultado) = executar_com_oferta_desmentida(
        Caso::AtribuirConfirmado,
        ReleituraArvoreAposPost::UrlRenovada,
    );
    let fim = usize::try_from(requisicoes).unwrap();
    let jornada = &eventos[..fim];
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(
        jornada
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_cadastrar")
            .count(),
        1,
        "a confirmação mantém um único POST: {jornada:?}"
    );
    let post = jornada
        .iter()
        .position(|evento| evento == "POST andamento_marcador_cadastrar")
        .unwrap();
    let apos_post: Vec<_> = jornada[post + 1..].iter().map(String::as_str).collect();
    match apos_post.as_slice() {
        [
            "GET andamento_marcador_gerenciar",
            "GET procedimento_visualizar",
            "GET andamento_marcador_gerenciar",
        ] => {
            assert_eq!(
                requisicoes, 9,
                "a árvore validada economiza dois GETs sobre a baseline 11"
            );
        }
        _ => panic!("sequência de confirmação inesperada: {apos_post:?}"),
    }
    eprintln!("Oferta de marcador desmentida: {requisicoes} GET/POST; trilha={jornada:?}");
}

#[test]
fn oferta_nova_rejeitada_preserva_fallback_completo_e_recibo() {
    let (requisicoes, _, eventos, resultado) = executar_com_oferta_desmentida(
        Caso::AtribuirConfirmado,
        ReleituraArvoreAposPost::LinkDeOutroProcesso,
    );
    let fim = usize::try_from(requisicoes).unwrap();
    let jornada = &eventos[..fim];
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(
        requisicoes, 12,
        "uma oferta renovada rejeitada mantém o fallback completo"
    );
    assert_eq!(
        jornada
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_cadastrar")
            .count(),
        1
    );
    assert!(
        jornada
            .iter()
            .filter(|evento| evento.as_str() == "GET procedimento_controlar")
            .count()
            >= 2,
        "oferta renovada de outro processo deve disparar a descoberta completa: {jornada:?}"
    );
    assert!(
        jornada
            .iter()
            .any(|evento| evento == "GET andamento_marcador_gerenciar"),
        "a leitura independente da lista continua obrigatória"
    );
    let post = jornada
        .iter()
        .position(|evento| evento == "POST andamento_marcador_cadastrar")
        .unwrap();
    assert_eq!(
        &jornada[post + 1..],
        [
            "GET andamento_marcador_gerenciar",
            "GET procedimento_visualizar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_marcador_gerenciar"
        ],
        "URL de outro processo deve disparar a redescoberta integral sem retry do POST"
    );
}
