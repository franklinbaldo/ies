//! Composição sintética da consulta de grupo com o anti-IES de tramitação.
//! O catálogo de grupo é servido pelo proxy; processo e autocomplete vêm do SQLite.
use super::*;

fn grupo(ensaio: EnsaioRemocao) -> bool {
    matches!(
        ensaio,
        EnsaioRemocao::GrupoValido
            | EnsaioRemocao::GrupoIdDivergente
            | EnsaioRemocao::GrupoPlural
            | EnsaioRemocao::GrupoPluralComEscopo
            | EnsaioRemocao::GrupoSegundoIdDivergente
            | EnsaioRemocao::GrupoVazio
            | EnsaioRemocao::GrupoSemSigla
            | EnsaioRemocao::GrupoOutraUnidade
    )
}

pub(super) fn resposta(ensaio: EnsaioRemocao, metodo: &str, acao: &str) -> Option<Vec<u8>> {
    if !grupo(ensaio) || metodo != "GET" {
        return None;
    }
    let hash = "a".repeat(64);
    let id = if ensaio == EnsaioRemocao::GrupoIdDivergente {
        "002"
    } else {
        "2"
    };
    let segundo_id = match ensaio {
        EnsaioRemocao::GrupoPlural | EnsaioRemocao::GrupoPluralComEscopo => Some("3"),
        EnsaioRemocao::GrupoSegundoIdDivergente => Some("003"),
        _ => None,
    };
    let segundo = segundo_id.map_or_else(String::new, |id| {
        format!("<option value='{id}'>ARQUIVO - Unidade de teste</option>")
    });
    let primeiro = match ensaio {
        EnsaioRemocao::GrupoVazio => String::new(),
        EnsaioRemocao::GrupoSemSigla => format!("<option value='{id}'>Sem sigla</option>"),
        _ => format!("<option value='{id}'>DESTINO - Unidade de teste</option>"),
    };
    let barra = if ensaio == EnsaioRemocao::GrupoOutraUnidade {
        "<a id='lnkInfraUnidade' href='#'>OUTRA</a>"
    } else {
        ""
    };
    let (unidade, action) = if ensaio == EnsaioRemocao::GrupoPluralComEscopo {
        (
            "<a id='lnkInfraUnidade'>ORIGEM</a>",
            format!(" action='{}'", url_lista(ensaio, &hash)),
        )
    } else {
        ("", String::new())
    };
    let escopo = escopo_do_catalogo(ensaio);
    let consulta = format!(
        "controlador.php?acao=grupo_unidade_consultar&amp;id_grupo_unidade=004{escopo}&amp;infra_hash={hash}"
    );
    let action_detalhe = if ensaio == EnsaioRemocao::GrupoPluralComEscopo {
        format!(" action='{consulta}'")
    } else {
        String::new()
    };
    let html = match acao {
        "grupo_unidade_listar" => format!(
            "{unidade}<form id='frmGrupoUnidadeLista'{action}><table><caption>Grupos de Envio (1 registro):</caption>\
             <tr><th></th><th>Nome</th><th>Ações</th></tr>\
             <tr><td><input type='checkbox' value='004'></td><td>Grupo</td>\
             <td><a href='{consulta}'>Consultar</a></td></tr>\
             </table></form>"
        ),
        "grupo_unidade_consultar" => format!(
            "{barra}{unidade}<form id='frmGrupoCadastro'{action_detalhe}><input name='hdnIdGrupoUnidade' value='004'>\
             <input name='txtNome' value='Grupo'><textarea name='txaDescricao'>Teste</textarea>\
             <input name='hdnUnidades' value=''><select name='selUnidades'>\
             {primeiro}{segundo}</select></form>"
        ),
        _ => return None,
    };
    Some(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
            html.len()
        )
        .into_bytes(),
    )
}

fn escopo_do_catalogo(ensaio: EnsaioRemocao) -> &'static str {
    if ensaio == EnsaioRemocao::GrupoPluralComEscopo {
        "&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001"
    } else {
        ""
    }
}

fn url_lista(ensaio: EnsaioRemocao, hash: &str) -> String {
    let escopo = escopo_do_catalogo(ensaio);
    format!("controlador.php?acao=grupo_unidade_listar{escopo}&amp;infra_hash={hash}")
}

pub(super) fn ajustar_controle(
    resposta: Vec<u8>,
    ensaio: EnsaioRemocao,
    metodo: &str,
    acao: &str,
) -> Vec<u8> {
    if !grupo(ensaio) || metodo != "GET" || acao != "procedimento_controlar" {
        return resposta;
    }
    let texto = String::from_utf8(resposta).unwrap();
    let (cabecalho, corpo) = texto.split_once("\r\n\r\n").unwrap();
    let url = url_lista(ensaio, &"a".repeat(64));
    assert!(corpo.contains("</body>"));
    let corpo = corpo.replacen("</body>", &format!("<a href='{url}'>Grupos</a></body>"), 1);
    let cabecalho = cabecalho
        .split("\r\n")
        .map(|linha| {
            if linha.to_ascii_lowercase().starts_with("content-length:") {
                format!("Content-Length: {}", corpo.len())
            } else {
                linha.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n");
    format!("{cabecalho}\r\n\r\n{corpo}").into_bytes()
}

fn leitura_da_previa(pedido: &str) -> bool {
    matches!(
        pedido,
        "GET procedimento_controlar"
            | "GET grupo_unidade_listar"
            | "GET grupo_unidade_consultar"
            | "GET procedimento_trabalhar"
            | "GET procedimento_visualizar"
            | "GET arvore_visualizar"
            | "GET procedimento_enviar"
            | "GET anotacao_registrar"
            | "POST protocolo_pesquisa_rapida"
            | "POST unidade_auto_completar_envio_processo"
    )
}

// Oráculo do simulador: abertura no SEI real pode registrar recebimento.
fn sem_envio_ou_limpeza(pedidos: &[String], depois: &ProcessoSimulado) {
    let inesperados = pedidos.iter().filter(|p| !leitura_da_previa(p)).count();
    eprintln!(
        "CASTOR_EFEITOS inesperados={inesperados} aberto_em={:?} anotacao_preservada={} trilha={pedidos:?}",
        depois.aberto_em,
        depois.anotacao_origem.as_deref() == Some("Nota da origem")
    );
    assert_eq!(inesperados, 0, "{pedidos:?}");
    assert_eq!(depois.aberto_em, ["ORIGEM"]);
    assert_eq!(depois.anotacao_origem.as_deref(), Some("Nota da origem"));
}

#[test]
fn oraculo_sintetico_recusa_mutacoes_e_rotas_inesperadas() {
    assert!(leitura_da_previa("GET procedimento_trabalhar"));
    for pedido in [
        "POST procedimento_enviar",
        "POST anotacao_registrar",
        "POST procedimento_trabalhar",
        "GET procedimento_ciencia",
        "GET procedimento_trabalhar_extra",
    ] {
        assert!(!leitura_da_previa(pedido), "{pedido}");
    }
}

#[test]
fn grupo_preserva_saida_unitaria_e_uniao_deduplicada_sem_escrever() {
    let grupo = ["--json", "processo", "enviar", NUP, "--grupo", "004"];
    let mut uniao = grupo.to_vec();
    uniao.extend(["--para", "DESTINO", "--para", "ARQUIVO", "--manter-aberto"]);
    let (saidas, pedidos, depois) = executar_com_ensaio_local(
        &[&grupo, &uniao],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoValido,
    );
    sem_envio_ou_limpeza(&pedidos, &depois);
    for saida in &saidas {
        assert_eq!(saida.status.code(), Some(0), "{saida:?}; {pedidos:?}");
        let valor = json(saida);
        assert_eq!(valor["grupo_id"], "004");
        assert_eq!(valor["confirmado"], false);
        assert_eq!(valor["alterado"], false);
        assert_eq!(valor["aberto_em"], serde_json::json!(["ORIGEM"]));
    }
    let singular = json(&saidas[0]);
    assert_eq!(singular["destino"]["id_unidade"], "2");
    assert!(singular.get("destinos").is_none());
    let plural = json(&saidas[1]);
    let ids: Vec<_> = plural["destinos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id_unidade"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["2", "3"]);
    assert_eq!(
        plural["depois_esperado"],
        serde_json::json!(["ORIGEM", "DESTINO", "ARQUIVO"])
    );
    assert!(pedidos.iter().any(|p| p == "GET grupo_unidade_consultar"));
    assert!(
        pedidos
            .iter()
            .any(|p| p == "POST unidade_auto_completar_envio_processo")
    );
}

#[test]
fn grupo_recusa_id_lexical_divergente_e_grupo_ausente_sem_escrever() {
    let divergente = ["--json", "processo", "enviar", NUP, "--grupo", "004"];
    let ausente = ["--json", "processo", "enviar", NUP, "--grupo", "4"];
    let (saidas, pedidos, depois) = executar_com_ensaio_local(
        &[&divergente, &ausente],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoIdDivergente,
    );
    sem_envio_ou_limpeza(&pedidos, &depois);
    falha(&saidas[0], "IdentidadeDoMembroDivergente");
    falha(&saidas[1], "GrupoNaoEncontradoNaPagina");
    assert!(
        pedidos
            .iter()
            .any(|p| p == "POST unidade_auto_completar_envio_processo")
    );
}

#[test]
fn grupo_plural_resolve_todos_os_membros_e_deduplica_explicitos() {
    let grupo = ["--json", "processo", "enviar", NUP, "--grupo", "004"];
    let mut uniao = grupo.to_vec();
    uniao.extend(["--para", "ARQUIVO", "--para", "DESTINO"]);
    let (saidas, pedidos, depois) = executar_com_ensaio_local(
        &[&grupo, &uniao],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoPlural,
    );
    sem_envio_ou_limpeza(&pedidos, &depois);
    for saida in &saidas {
        assert_eq!(saida.status.code(), Some(0), "{saida:?}; {pedidos:?}");
        let valor = json(saida);
        assert_eq!(valor["grupo_id"], "004");
        assert_eq!(valor["confirmado"], false);
        assert_eq!(valor["alterado"], false);
        assert_eq!(valor["aberto_em"], serde_json::json!(["ORIGEM"]));
        assert!(valor.get("destino").is_none());
        let pares: Vec<_> = valor["destinos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                (
                    d["id_unidade"].as_str().unwrap(),
                    d["sigla"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(pares, [("2", "DESTINO"), ("3", "ARQUIVO")]);
        assert_eq!(
            valor["depois_esperado"],
            serde_json::json!(["DESTINO", "ARQUIVO"])
        );
    }
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| *p == "POST unidade_auto_completar_envio_processo")
            .count(),
        4,
        "dois destinos consultados uma vez em cada prévia: {pedidos:?}"
    );
}

#[test]
fn grupo_plural_recusa_divergencia_apenas_do_segundo_mesmo_com_explicito() {
    let grupo = ["--json", "processo", "enviar", NUP, "--grupo", "004"];
    let mut uniao = grupo.to_vec();
    uniao.extend(["--para", "ARQUIVO"]);
    let (saidas, pedidos, depois) = executar_com_ensaio_local(
        &[&grupo, &uniao],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoSegundoIdDivergente,
    );
    sem_envio_ou_limpeza(&pedidos, &depois);
    for saida in &saidas {
        falha(saida, "IdentidadeDoMembroDivergente");
        assert!(String::from_utf8_lossy(&saida.stderr).contains("003"));
    }
}

// A recusa do grupo antecede a abertura do processo, mesmo com --para.
#[test]
fn grupo_invalido_interrompe_antes_de_consultar_processo() {
    let comando = [
        "--json", "processo", "enviar", NUP, "--grupo", "004", "--para", "DESTINO",
    ];
    for (ensaio, erro) in [
        (EnsaioRemocao::GrupoVazio, "GrupoSemMembros"),
        (EnsaioRemocao::GrupoSemSigla, "MembroSemSigla"),
        (EnsaioRemocao::GrupoOutraUnidade, "UnidadeInesperada"),
    ] {
        let (saidas, pedidos, depois) =
            executar_com_ensaio_local(&[&comando], false, Some("Nota da origem"), false, ensaio);
        sem_envio_ou_limpeza(&pedidos, &depois);
        falha(&saidas[0], erro);
        let permitidos = [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_consultar",
        ];
        assert!(
            permitidos
                .iter()
                .all(|a| pedidos.iter().any(|p| p.as_str() == *a))
        );
        assert!(pedidos.iter().all(|p| permitidos.contains(&p.as_str())));
    }
}

#[test]
fn grupo_plural_contabiliza_leituras_e_planeja_remocao_sem_escrever() {
    for sem_indice in [false, true] {
        conferir_previa_plural_com_anotacao(sem_indice);
    }
}

fn conferir_previa_plural_com_anotacao(sem_indice: bool) {
    let comando = [
        "--json",
        "processo",
        "enviar",
        NUP,
        "--grupo",
        "004",
        "--remover-anotacoes",
    ];
    let (saidas, pedidos, depois) = executar_com_troca_de_unidade(
        &[&comando],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoPlural,
        None,
        sem_indice,
    );
    eprintln!("índice desligado: {sem_indice}");
    sem_envio_ou_limpeza(&pedidos, &depois);
    assert_eq!(saidas[0].status.code(), Some(0), "{saidas:?}; {pedidos:?}");
    let valor = json(&saidas[0]);
    assert_eq!(valor["grupo_id"], "004");
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert_eq!(valor["remover_anotacoes"], true);
    assert_eq!(valor["anotacao_antes"], true);
    assert_eq!(valor["metodo_remocao"], "checkbox_no_envio");
    assert!(valor.get("anotacao_depois").is_none());
    assert!(valor.get("depois").is_none());
    assert_eq!(
        valor["depois_esperado"],
        serde_json::json!(["DESTINO", "ARQUIVO"])
    );
    // A trilha da única CLI é um oráculo independente do contador aninhado.
    assert_eq!(valor["requisicoes"].as_u64(), Some(pedidos.len() as u64));
    assert_eq!(pedidos.len(), 10, "{pedidos:?}");
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "GET procedimento_controlar")
            .count(),
        1,
        "{pedidos:?}"
    );
    for acao in [
        "GET grupo_unidade_listar",
        "GET grupo_unidade_consultar",
        "GET anotacao_registrar",
        "POST unidade_auto_completar_envio_processo",
    ] {
        assert!(pedidos.iter().any(|p| p == acao), "{pedidos:?}");
    }
}

#[test]
fn grupo_plural_mede_previa_apos_listar_catalogo() {
    conferir_previa_apos_listar_catalogo(&[]);
}

#[test]
fn grupo_plural_mede_previa_apos_listar_catalogo_com_siglas_repetidas() {
    conferir_previa_apos_listar_catalogo(&["--para", "DESTINO", "--para", "ARQUIVO"]);
}

fn conferir_previa_apos_listar_catalogo(destinos_explicitos: &[&str]) {
    let listar = ["--json", "grupo-envio", "listar"];
    let mut previa = vec![
        "--json",
        "processo",
        "enviar",
        NUP,
        "--grupo",
        "004",
        "--remover-anotacoes",
    ];
    previa.extend_from_slice(destinos_explicitos);
    let (saidas, pedidos, depois) = executar_com_ensaio_local(
        &[&listar, &previa],
        false,
        Some("Nota da origem"),
        false,
        EnsaioRemocao::GrupoPluralComEscopo,
    );
    sem_envio_ou_limpeza(&pedidos, &depois);
    for saida in &saidas {
        assert!(saida.status.success(), "{saida:?}; {pedidos:?}");
    }
    let lista = json(&saidas[0]);
    assert_eq!(lista["itens"][0]["id"], "004");
    let recibo = json(&saidas[1]);
    assert_eq!(recibo["grupo_id"], "004");
    assert_eq!(recibo["alterado"], false);
    assert_eq!(recibo["anotacao_antes"], true);
    assert_eq!(
        recibo["depois_esperado"],
        serde_json::json!(["DESTINO", "ARQUIVO"])
    );
    assert!(pedidos.starts_with(&[
        "GET procedimento_controlar".to_owned(),
        "GET grupo_unidade_listar".to_owned(),
    ]));
    assert_eq!(lista["requisicoes"], 2);
    assert_eq!(pedidos.len(), 10, "{pedidos:?}");
    assert_eq!(pedidos[2], "GET grupo_unidade_consultar", "{pedidos:?}");
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "GET grupo_unidade_listar")
            .count(),
        1,
        "{pedidos:?}"
    );
    assert_eq!(
        recibo["requisicoes"].as_u64(),
        Some((pedidos.len() - 2) as u64),
        "{pedidos:?}"
    );
}
