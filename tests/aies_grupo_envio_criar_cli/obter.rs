use super::{args_criar, bancada};
use serde_json::Value;

fn requisicoes(eventos: &[String]) -> usize {
    eventos
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .count()
}

#[test]
fn cli_obter_por_id_reusa_link_da_lista_e_preserva_fallback_sem_indice() {
    let ((criado, lista, frio, quente, contagens), eventos, estado) =
        bancada::executar_com(None, None, |cli, trilha| {
            let criado = cli.executar_lupa(&args_criar(true));
            let antes_lista = requisicoes(&trilha.lock().unwrap());
            let lista = cli.executar_lupa(&["--json", "grupo-envio", "listar"]);
            let depois_lista = requisicoes(&trilha.lock().unwrap());
            let antes = requisicoes(&trilha.lock().unwrap());

            let frio = cli.executar(&["--json", "grupo-envio", "obter", "1"]);
            let meio = requisicoes(&trilha.lock().unwrap());
            let quente = cli.executar_lupa(&["--json", "grupo-envio", "obter", "1"]);
            let fim = requisicoes(&trilha.lock().unwrap());
            (
                criado,
                lista,
                frio,
                quente,
                (depois_lista - antes_lista, meio - antes, fim - meio),
            )
        });

    assert!(criado.status.success(), "{criado:?} {eventos:?}");
    assert!(lista.status.success(), "{lista:?} {eventos:?}");
    assert!(frio.status.success(), "{frio:?} {eventos:?}");
    assert!(quente.status.success(), "{quente:?} {eventos:?}");
    assert_eq!(
        contagens,
        (1, 3, 1),
        "{eventos:?}; sem índice: {}; com índice: {}",
        String::from_utf8_lossy(&frio.stderr),
        String::from_utf8_lossy(&quente.stderr)
    );
    let dados: Value = serde_json::from_slice(&quente.stdout).unwrap();
    assert_eq!(dados["grupo"]["id"], "1");
    assert_eq!(dados["grupo"]["nome"], "Grupo teste");
    let eventos_http: Vec<_> = eventos
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .collect();
    assert_eq!(
        eventos_http.last().map(|evento| evento.as_str()),
        Some("GET grupo_unidade_consultar")
    );
    assert_eq!(estado.catalogo.0.len(), 1);
}

#[test]
fn grupo_criado_e_consultado_com_membro_repetido() {
    let ((criado, obtido, corte), eventos, estado) =
        bancada::executar_com(None, None, |cli, trilha| {
            let mut args = args_criar(true);
            args.extend(["--membro", "X"]);
            let criado = cli.executar_lupa(&args);
            let corte = requisicoes(&trilha.lock().unwrap());
            let obtido = cli.executar_lupa(&["--json", "grupo-envio", "obter", "1"]);
            (criado, obtido, corte)
        });
    assert!(criado.status.success(), "{criado:?}; {eventos:?}");
    assert!(obtido.status.success(), "{obtido:?}; {eventos:?}");
    let criado: Value = serde_json::from_slice(&criado.stdout).unwrap();
    let obtido: Value = serde_json::from_slice(&obtido.stdout).unwrap();
    assert_eq!(criado["estado"], "criado");
    assert_eq!(criado["grupo"]["id"], "1");
    assert_eq!(obtido["grupo"], criado["grupo"]);
    assert_eq!(estado.catalogo.0.len(), 1);
    let http: Vec<_> = eventos
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .map(String::as_str)
        .collect();
    let (criacao, consulta) = http.split_at(corte);
    assert_eq!(criacao.len(), 8, "{http:?}");
    assert_eq!(consulta, ["GET grupo_unidade_consultar"], "{http:?}");
    assert_eq!(super::post_mutador(&eventos), 1, "{http:?}");
    assert_eq!(obtido["requisicoes"], consulta.len());
    assert!(
        consulta.iter().all(|acao| acao.starts_with("GET ")),
        "{consulta:?}"
    );
    eprintln!(
        "criação={}; consulta={}; trilha={http:?}",
        criacao.len(),
        consulta.len()
    );
}
