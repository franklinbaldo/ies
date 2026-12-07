//! GO 37–40. Propriedades no mesmo SQLite pela CLI e pelo HTTP de loopback.
use super::*;

#[test]
fn cli_altera_apenas_descricao_e_rele_em_nova_invocacao() {
    let pasta = Pasta::nova();
    let anterior = "Descrição anterior";
    let nova = "Descrição alterada & conferida";
    let vizinha = "Descrição de outro documento";
    let mut cadastrar = criar(true);
    cadastrar.extend(["--descricao", anterior]);
    let mut cadastrar_vizinho = criar(true);
    cadastrar_vizinho.extend(["--descricao", vizinha]);
    let previa = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--descricao",
        nova,
    ];
    let mut confirmar = previa.to_vec();
    confirmar.push("--confirmar");
    let (saidas, trilha, documentos) = executar_em_com_estado(
        &pasta,
        &[
            &cadastrar,
            &cadastrar_vizinho,
            &previa,
            &confirmar,
            &confirmar,
        ],
        false,
        false,
    );
    for (saida, etapa) in saidas
        .iter()
        .zip(["criar", "criar vizinho", "prévia", "gravar", "reler"])
    {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{etapa}: {} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert_eq!(json(&saidas[2])["estado"], "previa");
    let gravacao = json(&saidas[3]);
    assert_eq!(gravacao["estado"], "confirmado");
    assert_eq!(gravacao["descricao_anterior"], anterior);
    assert_eq!(gravacao["descricao"], nova);
    assert_eq!(gravacao["id_documento"], "2");
    assert_eq!(gravacao["id_procedimento"], "10");
    assert_eq!(json(&saidas[4])["estado"], "sem_alteracao");
    let escritas: Vec<_> = trilha
        .iter()
        .filter(|p| p.starts_with("POST documento_alterar:"))
        .collect();
    assert_eq!(escritas.len(), 1, "{trilha:?}");
    assert!(escritas[0].starts_with("POST documento_alterar: 302"));
    let [original, alvo, vizinho] = documentos.as_slice() else {
        panic!("os três documentos devem continuar presentes");
    };
    assert_eq!(original.numero_sei, "1000001");
    assert_eq!(original.descricao, "Anterior");
    assert_eq!(
        (
            alvo.id,
            alvo.numero_sei.as_str(),
            alvo.tipo.as_str(),
            alvo.descricao.as_str()
        ),
        (2, "1000002", "Despacho", nova)
    );
    assert_eq!(
        (
            vizinho.id,
            vizinho.numero_sei.as_str(),
            vizinho.tipo.as_str(),
            vizinho.descricao.as_str()
        ),
        (3, "1000003", "Despacho", vizinha)
    );
}
