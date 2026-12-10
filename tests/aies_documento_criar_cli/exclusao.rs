//! Confirmação e releitura da exclusão com o binário real e HTTP de bancada.
use super::{FalhaEdicao, NUP, Pasta, criar, executar_em_com_estado, executar_jornada, json};

pub(super) fn escopo_da_rota(acao: &str, rota: &str) -> String {
    if !matches!(acao, "procedimento_visualizar" | "procedimento_trabalhar") {
        return String::new();
    }
    let consulta = rota.split_once('?').map(|(_, q)| q).unwrap_or_default();
    let tem = |campo: &str| {
        consulta
            .split('&')
            .any(|par| par.split_once('=').is_some_and(|(chave, _)| chave == campo))
    };
    let processo_alvo = consulta.split('&').any(|par| par == "id_procedimento=10");
    let protocolo_alvo = consulta.split('&').any(|par| par == "id_protocolo=10");
    format!(
        " escopo[processo_alvo={processo_alvo},protocolo_alvo={protocolo_alvo},id_documento={},id_protocolo={},infra_sistema={},infra_unidade_atual={}]",
        tem("id_documento"),
        tem("id_protocolo"),
        tem("infra_sistema"),
        tem("infra_unidade_atual")
    )
}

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
    let releitura = &trilha[*indice + 1..];
    assert!(releitura[0].starts_with("GET procedimento_visualizar: 200"));
    assert_eq!(json(excluido)["requisicoes"], 7, "trilha={trilha:?}");
    assert_eq!(
        documentos
            .iter()
            .map(|doc| (doc.id, doc.descricao.as_str()))
            .collect::<Vec<_>>(),
        [(1, "Anterior"), (3, "Manter"), (4, "Depois da exclusão")]
    );
}

#[test]
fn cli_exclusao_com_unidade_explicita_rele_a_arvore_da_abertura() {
    let pasta = Pasta::nova();
    let criar = criar(true);
    let excluir = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "--unidade",
        "TESTE",
        "excluir",
        "1000002",
        "--confirmar",
    ];
    let (saidas, trilha, documentos) =
        executar_em_com_estado(&pasta, &[&criar, &excluir], false, false);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mutador = trilha
        .iter()
        .position(|linha| linha.starts_with("GET documento_excluir: 200"))
        .expect("GET mutador único");
    let posterior = &trilha[mutador + 1..];
    assert_eq!(posterior.len(), 1, "{trilha:?}");
    assert!(posterior[0].starts_with("GET procedimento_visualizar: 200"));
    assert_eq!(
        trilha
            .iter()
            .filter(|linha| linha.starts_with("GET documento_excluir:"))
            .count(),
        1
    );
    let resultado = json(&saidas[1]);
    assert_eq!(resultado["requisicoes"], 7, "{trilha:?}");
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(documentos.iter().map(|doc| doc.id).collect::<Vec<_>>(), [1]);
}

#[test]
fn cli_nao_exclui_documento_cancelado_e_preserva_a_arvore() {
    let pasta = Pasta::nova();
    let criar = criar(true);
    let cancelar = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "cancelar",
        "1000002",
        "--motivo",
        "Preservar histórico",
        "--confirmar",
    ];
    let excluir = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "excluir",
        "1000002",
        "--confirmar",
    ];
    let consultar = [
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    let (saidas, trilha, documentos) = executar_em_com_estado(
        &pasta,
        &[&criar, &cancelar, &excluir, &consultar],
        false,
        false,
    );
    for i in [0, 1, 3] {
        assert!(
            saidas[i].status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saidas[i].stderr)
        );
    }
    assert!(!saidas[2].status.success());
    assert!(saidas[2].stdout.is_empty());
    assert!(String::from_utf8_lossy(&saidas[2].stderr).contains("ExclusaoDeDocumentoNaoOferecida"));
    assert!(
        !trilha
            .iter()
            .any(|pedido| pedido.starts_with("GET documento_excluir:"))
    );
    let arvore = json(&saidas[3]);
    let nos = arvore["documentos"].as_array().unwrap();
    assert_eq!(nos.len(), 2);
    let cancelado = nos.iter().find(|no| no["numero_sei"] == "1000002").unwrap();
    assert_eq!(cancelado["id_documento"], "2");
    assert_eq!(cancelado["cancelado"], true);
    assert_eq!(cancelado["motivo_do_cancelamento"], "Preservar histórico");
    assert!(nos.iter().any(|no| no["numero_sei"] == "1000001"));
    assert_eq!(
        documentos.iter().map(|doc| doc.id).collect::<Vec<_>>(),
        [1, 2]
    );
}

#[test]
fn cli_nao_oferece_exclusao_de_documento_com_ciencia_registrada() {
    let pasta = Pasta::nova();
    let criar = criar(true);
    let ciente = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "ciente",
        "1000002",
        "--confirmar",
    ];
    let excluir = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "excluir",
        "1000002",
        "--confirmar",
    ];
    let (saidas, trilha, documentos) =
        executar_em_com_estado(&pasta, &[&criar, &ciente, &excluir], false, false);
    for saida in &saidas[..2] {
        assert!(
            saida.status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert_eq!(json(&saidas[1])["verificado"], true);
    assert!(!saidas[2].status.success());
    assert!(saidas[2].stdout.is_empty());
    assert!(String::from_utf8_lossy(&saidas[2].stderr).contains("ExclusaoDeDocumentoNaoOferecida"));
    assert!(
        !trilha
            .iter()
            .any(|pedido| pedido.starts_with("GET documento_excluir:"))
    );
    assert_eq!(
        documentos.iter().map(|doc| doc.id).collect::<Vec<_>>(),
        [1, 2]
    );
}

#[test]
fn cli_rele_exclusao_com_busca_rapida_e_link_guardado() {
    let mut contagens_ab = Vec::new();
    let mut trilhas_ab = Vec::new();
    for com_indice in [false, true] {
        let pasta = Pasta::nova();
        let excluir = ["--json", "documento", "excluir", "1000002", "--confirmar"];
        let previa = ["--json", "documento", "excluir", "1000002"];
        let (saidas, trilha, estado) = executar_jornada(
            &pasta,
            false,
            FalhaEdicao::Nenhuma,
            false,
            com_indice,
            |_, _| {},
            |comando, _| [comando(&criar(true)), comando(&previa), comando(&excluir)],
        );
        for saida in &saidas {
            assert!(
                saida.status.success(),
                "{}; trilha={trilha:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        contagens_ab.push([
            json(&saidas[1])["requisicoes"].as_u64().unwrap(),
            json(&saidas[2])["requisicoes"].as_u64().unwrap(),
        ]);
        trilhas_ab.push((com_indice, trilha.clone()));
        assert_eq!(json(&saidas[1])["confirmado"], false);
        assert_eq!(json(&saidas[2])["confirmado"], true);
        let escritas: Vec<_> = trilha
            .iter()
            .enumerate()
            .filter(|(_, linha)| linha.starts_with("GET documento_excluir: 200 "))
            .collect();
        let [(escrita, _)] = escritas.as_slice() else {
            panic!("esperava uma única exclusão; trilha={trilha:?}");
        };
        let releitura: Vec<_> = trilha[escrita + 1..]
            .iter()
            .map(|linha| linha.split(" [").next().unwrap())
            .collect();
        if com_indice {
            assert_eq!(
                releitura,
                [
                    "GET procedimento_trabalhar: 200",
                    "GET procedimento_visualizar: 200"
                ]
            );
        } else {
            assert!(releitura.len() > 2, "releitura={releitura:?}");
            assert_eq!(releitura[0], "GET procedimento_controlar: 200");
            assert_eq!(releitura.last(), Some(&"GET procedimento_visualizar: 200"));
        }
        assert_eq!(
            estado
                .documentos
                .iter()
                .map(|doc| doc.id)
                .collect::<Vec<_>>(),
            [1]
        );
    }
    assert_eq!(
        contagens_ab,
        [[4, 10], [1, 5]],
        "contagens CLI A/B [prévia, confirmação] divergentes; trilhas completas={trilhas_ab:?}"
    );
}
