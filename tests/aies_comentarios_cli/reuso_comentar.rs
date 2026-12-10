use super::{Modo, NUP, com_bancada, estado};
use serde_json::Value;
use std::ops::Range;
use std::process::Output;

struct Resultado {
    comentario: Value,
    releitura: Value,
    eventos: Vec<String>,
    inicio: usize,
    fim: usize,
}

fn json(saida: &Output) -> Value {
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

fn ensaiar(preaquecer: bool, confirmar: bool) -> Resultado {
    let (resultado, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let inicio = if preaquecer {
                let arvore = json(&chamar(&[
                    "--json",
                    "processo",
                    NUP,
                    "--sem-documentos",
                    "--sem-andamentos",
                    "--sem-propriedades",
                    "--sem-marcadores",
                ]));
                arvore["id_procedimento"].as_str().unwrap();
                usize::try_from(arvore["requisicoes"].as_u64().unwrap()).unwrap()
            } else {
                0
            };
            let mut argumentos = vec![
                "--json",
                "processo",
                "comentar",
                NUP,
                "--texto",
                " Comentário novo ",
            ];
            if confirmar {
                argumentos.push("--confirmar");
            }
            let comentario = json(&chamar(&argumentos));
            let requisicoes = usize::try_from(comentario["requisicoes"].as_u64().unwrap()).unwrap();
            let releitura = json(&chamar(&["--json", "processo", "comentarios", NUP]));
            (comentario, releitura, inicio, requisicoes)
        },
    );
    Resultado {
        comentario: resultado.0,
        releitura: resultado.1,
        eventos,
        inicio: resultado.2,
        fim: resultado.2 + resultado.3,
    }
}

fn conferir(preaquecer: bool, confirmar: bool) -> Resultado {
    let r = ensaiar(preaquecer, confirmar);
    assert_eq!(r.comentario["confirmado"], confirmar);
    assert_eq!(r.comentario["alterado"], confirmar);
    assert_eq!(r.comentario["texto"], " Comentário novo ");
    let trecho = &r.eventos[r.inicio..r.fim];
    assert_eq!(
        trecho
            .iter()
            .filter(|evento| evento.as_str() == "POST comentario_cadastrar")
            .count(),
        usize::from(confirmar),
        "a confirmação usa um POST único: {trecho:?}"
    );
    assert_eq!(
        trecho
            .iter()
            .filter(|evento| evento.as_str() == "GET comentario_listar")
            .count(),
        1 + usize::from(confirmar),
        "a confirmação relê a lista após o POST: {trecho:?}"
    );
    if confirmar {
        assert_eq!(r.releitura["total"], 2);
        assert_eq!(r.releitura["comentarios"][1]["texto"], " Comentário novo ");
    } else {
        assert_eq!(r.releitura["total"], 1);
        assert_eq!(
            r.releitura["comentarios"][0]["texto"],
            "Comentário sintético & conferido"
        );
    }
    r
}

#[test]
fn comentar_sem_unidade_reusa_oferta_publicada_ao_abrir_processo() {
    let fria_previa = conferir(false, false);
    let quente_previa = conferir(true, false);
    let fria_confirmacao = conferir(false, true);
    let quente_confirmacao = conferir(true, true);

    assert_eq!(
        fria_previa.comentario["id_procedimento"],
        quente_previa.comentario["id_procedimento"]
    );
    assert_eq!(
        fria_confirmacao.comentario["id_procedimento"],
        quente_confirmacao.comentario["id_procedimento"]
    );
    assert_eq!(fria_previa.fim - fria_previa.inicio, 5);
    assert_eq!(
        quente_previa.fim - quente_previa.inicio,
        2,
        "a abertura já publicou a oferta direta: {:?}",
        &quente_previa.eventos[quente_previa.inicio..quente_previa.fim]
    );
    assert_eq!(fria_confirmacao.fim - fria_confirmacao.inicio, 7);
    assert_eq!(
        quente_confirmacao.fim - quente_confirmacao.inicio,
        4,
        "a confirmação mantém POST único e releitura fresca: {:?}",
        &quente_confirmacao.eventos[quente_confirmacao.inicio..quente_confirmacao.fim]
    );
    eprintln!(
        "Jornada abrir processo → comentar: prévia fria=5/quente=2, confirmação fria=7/quente=4; abertura já necessária=3 GETs; HTTP prévia quente={:?}, confirmação quente={:?}",
        &quente_previa.eventos[quente_previa.inicio..quente_previa.fim],
        &quente_confirmacao.eventos[quente_confirmacao.inicio..quente_confirmacao.fim]
    );
}

struct Cadeia {
    leitura: Value,
    comentario: Value,
    eventos: Vec<String>,
    trecho_leitura: Range<usize>,
    trecho_comentario: Range<usize>,
}

fn cadeia_apos_listar(remover_oferta: bool, confirmar: bool, unidade: bool) -> Cadeia {
    let (resultado, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let mut prefixo = vec!["--json"];
            if unidade {
                prefixo.extend(["--unidade", "TESTE"]);
            }
            prefixo.push("processo");
            let leitura = json(&chamar(
                &[prefixo.as_slice(), &["comentarios", NUP]].concat(),
            ));
            let fim_leitura = usize::try_from(leitura["requisicoes"].as_u64().unwrap()).unwrap();
            if remover_oferta {
                let saida = chamar(&["__remover_link_comentarios"]);
                assert_eq!(saida.status.code(), Some(0));
            }
            let mut argumentos = [
                prefixo.as_slice(),
                &["comentar", NUP, "--texto", " Comentário encadeado "],
            ]
            .concat();
            if confirmar {
                argumentos.push("--confirmar");
            }
            let comentario = json(&chamar(&argumentos));
            (leitura, comentario, fim_leitura)
        },
    );
    let (leitura, comentario, fim_leitura) = resultado;
    let inicio_comentario = fim_leitura;
    let fim_comentario = eventos.len();
    Cadeia {
        leitura,
        comentario,
        eventos,
        trecho_leitura: 0..fim_leitura,
        trecho_comentario: inicio_comentario..fim_comentario,
    }
}

#[test]
fn processo_comentarios_publica_lista_para_comentar_com_indice_inicialmente_vazio() {
    let baseline_previa = cadeia_apos_listar(true, false, false);
    let reutilizada_previa = cadeia_apos_listar(false, false, false);
    let baseline_confirmada = cadeia_apos_listar(true, true, false);
    let reutilizada_confirmada = cadeia_apos_listar(false, true, false);

    for cadeia in [
        &baseline_previa,
        &reutilizada_previa,
        &baseline_confirmada,
        &reutilizada_confirmada,
    ] {
        assert_eq!(cadeia.leitura["lista_completa"], true);
        assert_eq!(cadeia.leitura["total"], 1);
        assert_eq!(cadeia.comentario["id_procedimento"], "10");
        assert_eq!(cadeia.comentario["texto"], " Comentário encadeado ");
    }
    assert_eq!(baseline_previa.comentario["confirmado"], false);
    assert_eq!(reutilizada_previa.comentario["confirmado"], false);
    assert_eq!(baseline_confirmada.comentario["confirmado"], true);
    assert_eq!(reutilizada_confirmada.comentario["confirmado"], true);

    let (baseline_lista, baseline_comentario) = (
        &baseline_previa.eventos[baseline_previa.trecho_leitura.clone()],
        &baseline_previa.eventos[baseline_previa.trecho_comentario.clone()],
    );
    let (reutilizada_lista, reutilizada_comentario) = (
        &reutilizada_previa.eventos[reutilizada_previa.trecho_leitura.clone()],
        &reutilizada_previa.eventos[reutilizada_previa.trecho_comentario.clone()],
    );
    assert_eq!(
        baseline_lista.len(),
        4,
        "etapa de leitura: {baseline_lista:?}"
    );
    assert_eq!(
        reutilizada_lista.len(),
        4,
        "etapa de leitura: {reutilizada_lista:?}"
    );
    assert_eq!(
        baseline_comentario.len(),
        3,
        "sem oferta: {baseline_comentario:?}"
    );
    assert_eq!(
        reutilizada_comentario.len(),
        2,
        "com oferta: {reutilizada_comentario:?}"
    );
    assert_eq!(baseline_previa.eventos.len(), 7);
    assert_eq!(reutilizada_previa.eventos.len(), 6);

    for cadeia in [&baseline_confirmada, &reutilizada_confirmada] {
        let trecho = &cadeia.eventos[cadeia.trecho_comentario.clone()];
        assert_eq!(
            trecho
                .iter()
                .filter(|e| e.as_str() == "POST comentario_cadastrar")
                .count(),
            1,
            "um POST único: {trecho:?}"
        );
        assert_eq!(
            trecho
                .iter()
                .filter(|e| e.as_str() == "GET comentario_listar")
                .count(),
            2,
            "lista antes e releitura independente após POST: {trecho:?}"
        );
    }
    assert_eq!(baseline_confirmada.trecho_comentario.len(), 5);
    assert_eq!(reutilizada_confirmada.trecho_comentario.len(), 4);
    assert_eq!(baseline_confirmada.eventos.len(), 9);
    assert_eq!(reutilizada_confirmada.eventos.len(), 8);
}

#[test]
fn comentar_reusa_lista_de_processo_com_unidade_conferida() {
    for confirmar in [false, true] {
        let baseline = cadeia_apos_listar(true, confirmar, true);
        let reutilizado = cadeia_apos_listar(false, confirmar, true);
        assert_eq!(baseline.leitura, reutilizado.leitura);
        for campo in ["numero", "id_procedimento", "texto", "confirmado"] {
            assert_eq!(baseline.comentario[campo], reutilizado.comentario[campo]);
        }
        assert_eq!(reutilizado.comentario["confirmado"], confirmar);
        let trilha = &reutilizado.eventos[reutilizado.trecho_comentario.clone()];
        let esperada = if confirmar {
            &[
                "GET comentario_listar",
                "GET comentario_cadastrar",
                "POST comentario_cadastrar",
                "GET comentario_listar",
            ][..]
        } else {
            &["GET comentario_listar", "GET comentario_cadastrar"][..]
        };
        assert_eq!(trilha, esperada);
        let antes = &baseline.eventos[baseline.trecho_comentario.clone()];
        assert_eq!(antes.len(), esperada.len() + 2, "{antes:?}");
        assert_eq!(
            &antes[..2],
            ["GET procedimento_trabalhar", "GET procedimento_visualizar"]
        );
        assert_eq!(&antes[2..], trilha);
    }
}

#[test]
fn comentar_reusa_lista_vazia_por_302_e_rele_confirmacao_com_indice_vazio() {
    let (resultado, eventos) = com_bancada(
        Modo::ConfirmarVazia,
        || estado(Modo::ConfirmarVazia),
        |chamar| {
            let leitura = json(&chamar(&[
                "--json",
                "processo",
                "comentarios",
                NUP,
                "__indice",
            ]));
            let comentar = json(&chamar(&[
                "--json",
                "processo",
                "comentar",
                NUP,
                "--texto",
                " Comentário encadeado vazio ",
                "--confirmar",
                "__indice",
            ]));
            (leitura, comentar)
        },
    );
    let (leitura, comentar) = resultado;
    assert_eq!(leitura["lista_completa"], true);
    assert_eq!(leitura["total"], 0);
    assert_eq!(comentar["id_procedimento"], "10");
    assert_eq!(comentar["confirmado"], true);
    assert_eq!(comentar["alterado"], true);
    assert_eq!(comentar["texto"], " Comentário encadeado vazio ");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "POST comentario_cadastrar")
            .count(),
        1,
        "um POST único: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "GET comentario_listar")
            .count(),
        3,
        "uma listagem 302 inicial, a lista 302 reutilizada e a releitura após POST: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "GET comentario_cadastrar")
            .count(),
        2,
        "cadastros vazios antes e depois da consulta inicial: {eventos:?}"
    );
    assert_eq!(eventos.len(), 9, "trilha completa: {eventos:?}");
}
