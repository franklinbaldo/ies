use super::{Modo, NUP, com_bancada, estado};
use std::process::Output;

#[test]
fn trabalho_guardado_reduz_a_segunda_leitura_de_comentarios_com_unidade_conferida() {
    let (primeiras, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let comando = [
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "comentarios",
                NUP,
            ];
            let sem_indice = [&comando[..], &["__sem_indice"][..]].concat();
            (chamar(&comando), chamar(&comando), chamar(&sem_indice))
        },
    );
    let json = |saida: &Output| -> serde_json::Value {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice(&saida.stdout).unwrap()
    };
    let primeira = json(&primeiras.0);
    let segunda = json(&primeiras.1);
    let sem_indice = json(&primeiras.2);
    assert_eq!(primeira["comentarios"], segunda["comentarios"]);
    assert_eq!(primeira["total"], segunda["total"]);
    assert_eq!(primeira["id_procedimento"], segunda["id_procedimento"]);
    assert_eq!(primeira["comentarios"], sem_indice["comentarios"]);
    assert_eq!(primeira["total"], sem_indice["total"]);
    assert_eq!(primeira["id_procedimento"], sem_indice["id_procedimento"]);
    assert_eq!(primeira["requisicoes"], 4);
    assert_eq!(segunda["requisicoes"], 3);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ]
    );
}

#[test]
fn oferta_direta_reduz_lista_processual_sem_unidade_explicita() {
    let (resultados, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let comando = ["--json", "processo", "comentarios", NUP];
            let sem_indice = [&comando[..], &["__sem_indice"][..]].concat();
            let inspecionar = [&comando[..], &["__inspecionar_comentarios"][..]].concat();
            let direta = [&comando[..], &["__diagnosticar_comentarios"][..]].concat();
            (chamar(&inspecionar), chamar(&direta), chamar(&sem_indice))
        },
    );
    let ler = |saida: &Output| {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&saida.stdout).unwrap()
    };
    let fria = ler(&resultados.0);
    let direta = ler(&resultados.1);
    let sem_indice = ler(&resultados.2);
    assert!(
        String::from_utf8_lossy(&resultados.0.stderr)
            .contains("__cache_comentarios=1;__processo=1"),
        "índice após primeira leitura: {}",
        String::from_utf8_lossy(&resultados.0.stderr)
    );
    assert_eq!(fria["comentarios"], direta["comentarios"]);
    assert_eq!(fria["id_procedimento"], direta["id_procedimento"]);
    assert_eq!(fria["comentarios"], sem_indice["comentarios"]);
    assert_eq!(fria["requisicoes"], 4);
    assert_eq!(
        direta["requisicoes"],
        1,
        "stderr primeira={}; segunda={}; eventos={eventos:?}",
        String::from_utf8_lossy(&resultados.0.stderr),
        String::from_utf8_lossy(&resultados.1.stderr)
    );
    assert_eq!(sem_indice["requisicoes"], 4);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_listar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ]
    );
}

#[test]
fn oferta_direta_de_lista_vazia_acrescenta_get_do_cadastro() {
    let (resultados, eventos) = com_bancada(
        Modo::LeituraVazia,
        || estado(Modo::LeituraVazia),
        |chamar| {
            let comando = ["--json", "processo", "comentarios", NUP];
            let direta = [&comando[..], &["__diagnosticar_comentarios"][..]].concat();
            (chamar(&comando), chamar(&direta))
        },
    );
    let ler = |saida: &Output| {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&saida.stdout).unwrap()
    };
    let fria = ler(&resultados.0);
    let direta = ler(&resultados.1);
    assert_eq!(fria["total"], 0);
    assert_eq!(direta["total"], 0);
    assert_eq!(fria["requisicoes"], 5);
    assert_eq!(
        direta["requisicoes"],
        2,
        "stderr={}; eventos={eventos:?}",
        String::from_utf8_lossy(&resultados.1.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
        ]
    );
}

#[test]
fn arvore_aquecida_sem_oferta_de_lista_custa_dois_gets() {
    let (resultados, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let abertura = chamar(&[
                "--json",
                "processo",
                NUP,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
            ]);
            let leitura = chamar(&["--json", "processo", "comentarios", NUP]);
            let fria = chamar(&["--json", "processo", "comentarios", NUP, "__sem_indice"]);
            (abertura, leitura, fria)
        },
    );
    for saida in [&resultados.0, &resultados.1, &resultados.2] {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let aquecida: serde_json::Value = serde_json::from_slice(&resultados.1.stdout).unwrap();
    let fria: serde_json::Value = serde_json::from_slice(&resultados.2.stdout).unwrap();
    assert_eq!(aquecida["comentarios"], fria["comentarios"]);
    assert_eq!(aquecida["requisicoes"], 2);
    assert_eq!(fria["requisicoes"], 4);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ]
    );
}

#[test]
fn cadastro_vazio_acrescenta_um_get_apos_arvore_aquecida() {
    let (resultados, eventos) = com_bancada(
        Modo::LeituraVazia,
        || estado(Modo::LeituraVazia),
        |chamar| {
            let abertura = chamar(&[
                "--json",
                "processo",
                NUP,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
                "__indice",
            ]);
            let aquecida = chamar(&["--json", "processo", "comentarios", NUP, "__indice"]);
            let fria = chamar(&["--json", "processo", "comentarios", NUP, "__sem_indice"]);
            (abertura, aquecida, fria)
        },
    );
    for saida in [&resultados.0, &resultados.1, &resultados.2] {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let aquecida: serde_json::Value = serde_json::from_slice(&resultados.1.stdout).unwrap();
    let fria: serde_json::Value = serde_json::from_slice(&resultados.2.stdout).unwrap();
    assert_eq!(aquecida["total"], 0);
    assert_eq!(fria["total"], 0);
    assert_eq!(aquecida["requisicoes"], 3);
    assert_eq!(fria["requisicoes"], 5);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
        ]
    );
}
