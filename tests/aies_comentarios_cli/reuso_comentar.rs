use super::{Modo, NUP, com_bancada, estado};
use serde_json::Value;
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
fn comentar_sem_unidade_reusa_arvore_para_previa_e_confirmacao() {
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
    assert_eq!(quente_previa.fim - quente_previa.inicio, 3);
    assert_eq!(fria_confirmacao.fim - fria_confirmacao.inicio, 7);
    assert_eq!(quente_confirmacao.fim - quente_confirmacao.inicio, 5);
}
