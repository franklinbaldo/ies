//! Confirmação e releitura da exclusão com o binário real e HTTP de bancada.
use super::{NUP, Pasta, criar, executar_em_com_estado, json};

#[test]
fn cli_exclui_so_o_documento_ofertado_e_rele_uma_arvore_nova() {
    let pasta = Pasta::nova();
    let mut alvo = criar(true);
    alvo.extend(["--descricao", "Remover"]);
    let mut vizinho = criar(true);
    vizinho.extend(["--descricao", "Manter"]);
    let previa = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "excluir",
        "1000002",
    ];
    let mut confirmar = previa.to_vec();
    confirmar.push("--confirmar");
    let mut novo = criar(true);
    novo.extend(["--descricao", "Depois da exclusão"]);
    let (saidas, trilha, documentos) = executar_em_com_estado(
        &pasta,
        &[&alvo, &vizinho, &previa, &confirmar, &confirmar, &novo],
        false,
        false,
    );
    let [alvo, vizinho, previa, excluido, repeticao, novo] = saidas.as_slice() else {
        panic!("a bancada precisa executar as seis etapas");
    };
    for saida in [alvo, vizinho, previa, excluido, novo] {
        assert!(
            saida.status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert!(!repeticao.status.success());
    assert!(repeticao.stdout.is_empty());
    assert_eq!(json(previa)["confirmado"], false);
    let comprovante = json(excluido);
    assert_eq!(comprovante["confirmado"], true);
    assert_eq!(comprovante["id_documento"], "2");
    assert_eq!(comprovante["id_procedimento"], "10");
    let escritas: Vec<_> = trilha
        .iter()
        .enumerate()
        .filter(|(_, pedido)| pedido.starts_with("GET documento_excluir:"))
        .collect();
    let [(indice, registro)] = escritas.as_slice() else {
        panic!("esperava uma única tentativa de exclusão; trilha={trilha:?}");
    };
    assert!(registro.starts_with("GET documento_excluir: 200"));
    assert!(trilha[*indice - 1].starts_with("GET arvore_visualizar: 200"));
    assert!(trilha[*indice + 1].starts_with("GET procedimento_controlar: 200"));
    assert!(
        trilha[*indice + 2..]
            .iter()
            .any(|pedido| pedido.starts_with("GET procedimento_visualizar: 200"))
    );
    assert_eq!(
        documentos
            .iter()
            .map(|doc| (doc.id, doc.descricao.as_str()))
            .collect::<Vec<_>>(),
        [(1, "Anterior"), (3, "Manter"), (4, "Depois da exclusão")]
    );
}
