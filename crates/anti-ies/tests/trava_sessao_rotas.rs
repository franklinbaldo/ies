//! Contrato estrutural e comportamental da trava de sessão no `anti-ies`.
#[path = "trava_sessao_rotas/extrator.rs"]
mod extrator;
#[path = "trava_sessao_rotas/fonte.rs"]
mod fonte;

use anti_ies::atender_http;
use iesei::acesso_sessao;
use iesei::banco_cassettes::{ControleResumido, guardar as guardar_controle, iniciar};
use iesei::documento_versoes::{DocumentoSimulado, Revisao, guardar as guardar_documento};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{ProcessoSimulado, guardar as guardar_processo};
use rusqlite::{Connection, params};
use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::num::NonZeroU32;

const CENARIO: &str = "trava-sessao-http";
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn origem() -> Instalacao {
    Instalacao::interpretar("https://sei.test/sei").unwrap()
}

fn banco_preparado(bloquear: bool) -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    iniciar(&db).unwrap();
    let instalacao = origem();
    guardar_controle(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    guardar_processo(
        &mut db,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    guardar_documento(
        &mut db,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "21".into(),
            id_procedimento: "10".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: "0000101".into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Teste".into(),
                unidade: "TESTE".into(),
                modificacao: "26/11/2026".into(),
                html_corpo: "<p>Corpo</p>".into(),
            }],
        },
    )
    .unwrap();
    db.execute(
        "INSERT INTO processo_excluido (origem, cenario, id_procedimento, nup, unidade)
         VALUES (?1, ?2, '10', '00001.000001/2026-01', 'TESTE')",
        params![instalacao.url_base(), CENARIO],
    )
    .unwrap();
    if bloquear {
        acesso_sessao::bloquear(&db, &instalacao, CENARIO).unwrap();
    }
    db
}

fn executar_lote_http(db: Connection, pedidos: &[(&str, String, &[u8])]) -> (Vec<String>, u64) {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco: SocketAddr = escuta.local_addr().unwrap();
    let total = pedidos.len();
    let servidor = std::thread::spawn(move || {
        let instalacao = origem();
        for _ in 0..total {
            let (mut fluxo, _) = escuta.accept().unwrap();
            atender_http(&mut fluxo, Some((&db, &instalacao, CENARIO))).unwrap();
        }
        db.total_changes()
    });
    let mut respostas = Vec::with_capacity(total);
    for (metodo, alvo, corpo) in pedidos {
        let mut cliente = TcpStream::connect(endereco).unwrap();
        write!(
            cliente,
            "{metodo} {alvo} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n",
            corpo.len()
        )
        .unwrap();
        cliente.write_all(corpo).unwrap();
        cliente.shutdown(Shutdown::Write).unwrap();
        let mut bruta = String::new();
        cliente.read_to_string(&mut bruta).unwrap();
        respostas.push(bruta);
    }
    let mudancas = servidor.join().unwrap();
    (respostas, mudancas)
}

#[test]
fn estrutura_responder_valida_sessao_antes_de_qualquer_consulta_ou_despacho() {
    let rotas_bruto = fonte::ler_fonte("src/rotas.rs");
    assert!(
        rotas_bruto.len() <= 20_000,
        "crates/anti-ies/src/rotas.rs excedeu 20.000 bytes: {}",
        rotas_bruto.len()
    );
    let rotas = fonte::remover_comentarios_e_testes(&rotas_bruto);
    let corpo = fonte::corpo_funcao(&rotas, "pub(crate) fn responder(");

    let pos_identificar = corpo
        .find("RotaAjax::identificar(alvo)")
        .expect("RotaAjax::identificar ausente em responder");
    let pos_recusa = corpo
        .find("ajax.recusa_sessao(alvo, banco, instalacao, cenario)")
        .expect("ajax.recusa_sessao ausente em responder");
    assert!(
        pos_identificar < pos_recusa,
        "identificacao AJAX deve preceder recusa_sessao"
    );

    let trecho_pos_recusa = &corpo[pos_recusa..];
    let retorno_rel = trecho_pos_recusa
        .find("return recusa;")
        .expect("recusa_sessao deve retornar imediatamente quando recusar");
    let fim_guarda = pos_recusa + retorno_rel + "return recusa;".len();
    let prefixo = &corpo[..fim_guarda];

    for proibido in [
        "banco.",
        "iesei::",
        "processo_excluido",
        "parametro_unico",
        "eh_controlador_sei",
        "from_utf8",
        "pdf_externo",
        "grupo_email",
        "catalogos",
        "documentais",
        "pesquisa_documento",
        "processo_acessos_externos",
        "controlar(",
        "retorno_programado",
        "rotear(",
        "atender(",
        "autocompletar(",
        "consultar(",
        "match ",
    ] {
        assert!(
            !prefixo.contains(proibido),
            "prefixo antes de return recusa em responder contem consulta/despacho '{proibido}'"
        );
    }

    for ponto_seguinte in [
        "iesei::processo_excluido::confirma_id",
        "pdf_externo::atender",
        "std::str::from_utf8",
        "crate::grupo_email::rotear",
        "pesquisa_documento::avancada::autocompletar",
        "pesquisa_documento::contato::autocompletar",
        "catalogos::rotear",
        "crate::processo_acessos_externos::liberacao::consultar",
        "documentais::rotear",
        "match parametro_unico(alvo, \"acao\")",
        "controlar(",
    ] {
        let pos = corpo
            .find(ponto_seguinte)
            .unwrap_or_else(|| panic!("despacho esperado ausente em rotas.rs: {ponto_seguinte}"));
        assert!(
            fim_guarda < pos,
            "'{ponto_seguinte}' nao pode aparecer antes do retorno de recusa_sessao"
        );
    }
}

#[test]
fn estrutura_sem_atalhos_fora_de_responder_e_sessao() {
    let lib = fonte::remover_comentarios_e_testes(&fonte::ler_fonte("src/lib.rs"));
    assert!(
        lib.contains("mod rotas;") && !lib.contains("pub mod rotas;"),
        "src/rotas.rs deve permanecer privado ao crate"
    );
    let atender = fonte::corpo_funcao(&lib, "pub fn atender_http(");
    assert!(
        atender.contains("rotas::responder("),
        "atender_http deve despachar via rotas::responder"
    );
    for direto in [
        "processo_excluido",
        "catalogos::",
        "documentais::",
        "pdf_externo::",
        "grupo_email::",
    ] {
        assert!(
            !atender.contains(direto),
            "atender_http nao deve chamar '{direto}' fora de rotas::responder"
        );
    }

    let dir_rotas = fonte::raiz_anti_ies().join("src/rotas");
    let encontrados: BTreeSet<String> = fs::read_dir(&dir_rotas)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "rs"))
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let esperados: BTreeSet<String> = [
        "catalogos.rs",
        "documentais.rs",
        "navegacao.rs",
        "sessao.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(
        encontrados, esperados,
        "submodulos inesperados em src/rotas/; audite a trava de sessao antes de registrar"
    );

    for sub in &esperados {
        let codigo =
            fonte::remover_comentarios_e_testes(&fonte::ler_fonte(&format!("src/rotas/{sub}")));
        assert!(
            !codigo.contains("pub fn ") && !codigo.contains("pub(crate) fn "),
            "src/rotas/{sub} nao deve expor handlers fora de rotas"
        );
        assert!(
            !codigo.contains("atender_http") && !codigo.contains("TcpListener"),
            "src/rotas/{sub} nao deve abrir transporte proprio"
        );
        if sub != "sessao.rs" {
            assert!(
                !codigo.contains("acesso_sessao::consultar"),
                "consulta de sessao deve ficar centralizada em src/rotas/sessao.rs"
            );
        }
    }

    let sessao = fonte::remover_comentarios_e_testes(&fonte::ler_fonte("src/rotas/sessao.rs"));
    let recusa = fonte::corpo_funcao(&sessao, "pub(super) fn recusa_sessao(");
    for trecho in [
        "controlador.php",
        "controlador_ajax.php",
        "editor/editor_processar.php",
        "acao_ajax",
        "editor_salvar",
        "Ok(AcessoSessao::Permitido) => None",
        "Ok(AcessoSessao::Recusado) => Some(Resposta::nova(Estado::AcessoNegado))",
        "Err(_) => Some(Resposta::nova(Estado::DadosInsuficientes))",
    ] {
        assert!(
            recusa.contains(trecho),
            "recusa_sessao deve preservar '{trecho}'"
        );
    }
}

#[test]
fn extracao_autoritativa_das_rotas_sem_falsos_positivos() {
    let extraidas = extrator::extrair_rotas_autoritativas();
    assert!(
        extraidas.acoes_controlador.len() >= 65,
        "conjunto reduzido suspeito: {:?}",
        extraidas.acoes_controlador
    );
    assert!(
        extraidas.acoes_ajax.len() >= 13,
        "conjunto ajax reduzido suspeito: {:?}",
        extraidas.acoes_ajax
    );
    for item in extraidas
        .acoes_controlador
        .iter()
        .chain(std::iter::once(&extraidas.acao_editor))
        .chain(extraidas.acoes_ajax.iter())
    {
        assert!(
            !item.is_empty()
                && item.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && (item.contains('_') || item.contains("RI")),
            "item invalido ou falso positivo na extracao: '{item}'"
        );
    }
    for obrigatoria in [
        "procedimento_controlar",
        "procedimento_trabalhar",
        "procedimento_visualizar",
        "arvore_visualizar",
        "documento_receber",
        "documento_upload_anexo",
        "assinatura_externa_gerenciar",
        "assinatura_externa_liberar",
        "assinatura_externa_cancelar",
        "publicacao_listar",
        "publicacao_agendar",
        "publicacao_cancelar_agendamento",
        "publicacao_gerar_relacionada",
        "grupo_email_listar",
        "marcador_listar",
        "texto_padrao_interno_listar",
        "acesso_externo_gerenciar",
        "acesso_externo_disponibilizar",
        "acesso_externo_cancelar",
        "retorno_programado_listar",
    ] {
        assert!(
            extraidas.acoes_controlador.contains(obrigatoria),
            "acao obrigatoria ausente da extracao: {obrigatoria}"
        );
    }
    assert_eq!(extraidas.acao_editor, "editor_salvar");
    for ajax in [
        "unidade_auto_completar_envio_processo",
        "contato_auto_completar_pesquisa",
        "unidade_auto_completar_outras",
        "contato_auto_completar_contexto_RI1225",
        "assunto_auto_completar_RI1223",
        "unidade_auto_completar_todas",
        "hipotese_legal_select_nome_base_legal",
        "texto_padrao_auto_completar",
        "procedimento_anexacao_verificar",
        "protocolo_RI1023",
        "documento_verificar_assinatura",
        "usuario_externo_auto_completar",
        "contato_auto_completar_acesso_externo",
        "acesso_externo_dados_destinatario",
    ] {
        assert!(
            extraidas.acoes_ajax.contains(ajax),
            "acao_ajax obrigatoria ausente da extracao: {ajax}"
        );
    }
}

#[test]
fn comportamento_http_sessao_recusada_bloqueia_todas_as_rotas_e_prevalece_sobre_processo_excluido()
{
    // Controle com sessão ativa: `processo_excluido` devolve 404 e Controle devolve 200.
    let (controle_respostas, _) = executar_lote_http(
        banco_preparado(false),
        &[
            (
                "GET",
                "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10".into(),
                b"",
            ),
            (
                "GET",
                "/sei/controlador.php?acao=procedimento_controlar".into(),
                b"",
            ),
        ],
    );
    assert!(
        controle_respostas[0].starts_with("HTTP/1.1 404 Not Found\r\n"),
        "esperado 404 com sessao permitida e processo excluido: {}",
        controle_respostas[0]
    );
    assert!(
        controle_respostas[1].starts_with("HTTP/1.1 200 OK\r\n"),
        "esperado 200 no Controle com sessao permitida: {}",
        controle_respostas[1]
    );

    let extraidas = extrator::extrair_rotas_autoritativas();
    let mut pedidos: Vec<(&str, String, &[u8])> = Vec::new();
    let corpo_rapida: &[u8] = b"txtPesquisaRapida=00001.000001%2F2026-01";
    let corpo_binario: &[u8] = b"\xff\xfe%PDF-1.4\x00";

    for acao in &extraidas.acoes_controlador {
        let corpo = match acao.as_str() {
            "protocolo_pesquisa_rapida" => corpo_rapida,
            "documento_upload_anexo" | "documento_receber" => corpo_binario,
            _ => b"",
        };
        let url_sei = format!(
            "/sei/controlador.php?acao={acao}&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
        );
        pedidos.push(("GET", url_sei.clone(), b""));
        pedidos.push(("POST", url_sei, corpo));
        let url_raiz = format!("/controlador.php?acao={acao}&id_procedimento=10&id_documento=21");
        pedidos.push(("GET", url_raiz, b""));
    }

    for acao_ajax in &extraidas.acoes_ajax {
        let url_ajax = format!(
            "/sei/controlador_ajax.php?acao_ajax={acao_ajax}&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
        );
        pedidos.push(("GET", url_ajax.clone(), b""));
        pedidos.push(("POST", url_ajax, b"palavras_pesquisa=teste"));
    }
    for origem_grupo in ["grupo_unidade_cadastrar", "grupo_unidade_alterar"] {
        pedidos.push((
            "POST",
            format!(
                "/sei/controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo&acao_origem={origem_grupo}&infra_hash={HASH}"
            ),
            b"palavras_pesquisa=teste",
        ));
    }

    let editor = &extraidas.acao_editor;
    for url in [
        format!(
            "/sei/editor/editor_processar.php?acao={editor}&id_procedimento=10&id_documento=21"
        ),
        format!("/editor/editor_processar.php?acao={editor}&id_documento=21"),
        "/sei/editor/editor_processar.php".into(),
        "/editor/editor_processar.php".into(),
        "/sei/controlador_ajax.php".into(),
        "/controlador_ajax.php".into(),
        "/sei/controlador.php".into(),
        "/controlador.php".into(),
    ] {
        pedidos.push(("GET", url.clone(), b""));
        pedidos.push(("POST", url, corpo_binario));
    }

    let db_bloqueado = banco_preparado(true);
    let mudancas_iniciais = db_bloqueado.total_changes();
    let (respostas, mudancas_finais) = executar_lote_http(db_bloqueado, &pedidos);
    assert_eq!(
        mudancas_finais, mudancas_iniciais,
        "nenhuma rota protegida pode gravar no banco quando a sessao esta bloqueada"
    );
    for ((metodo, alvo, _), resp) in pedidos.iter().zip(respostas.iter()) {
        assert!(
            resp.starts_with("HTTP/1.1 403 Forbidden\r\n"),
            "rota protegida nao recusou sessao bloqueada ({metodo} {alvo}): {resp}"
        );
        assert!(
            resp.contains(r#"{"erro":"acesso_recusado"}"#),
            "corpo inesperado ({metodo} {alvo}): {resp}"
        );
        assert!(
            !resp.contains("rota_nao_encontrada"),
            "nao pode responder 404 de processo_excluido ({metodo} {alvo})"
        );
    }

    let (publicas, _) = executar_lote_http(
        banco_preparado(true),
        &[
            ("GET", "/__anti_ies/health".into(), b""),
            ("GET", "/sei/controlador.php.incorreto".into(), b""),
            ("GET", "/dados/privados".into(), b""),
        ],
    );
    assert!(publicas[0].starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(publicas[1].starts_with("HTTP/1.1 404 Not Found\r\n"));
    assert!(publicas[2].starts_with("HTTP/1.1 404 Not Found\r\n"));
}

#[test]
fn comportamento_http_sessao_ausente_falha_fechado_em_rotas_protegidas() {
    let banco_vazio = Connection::open_in_memory().unwrap();
    let pedidos = vec![
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10".into(),
            b"".as_slice(),
        ),
        (
            "GET",
            "/sei/controlador.php?acao=procedimento_controlar".into(),
            b"".as_slice(),
        ),
        (
            "POST",
            "/sei/controlador_ajax.php?acao_ajax=procedimento_anexacao_verificar".into(),
            b"".as_slice(),
        ),
        (
            "POST",
            "/sei/editor/editor_processar.php?acao=editor_salvar&id_documento=21".into(),
            b"".as_slice(),
        ),
        ("GET", "/__anti_ies/health".into(), b"".as_slice()),
    ];
    let (respostas, _) = executar_lote_http(banco_vazio, &pedidos);
    for (idx, resp) in respostas[..4].iter().enumerate() {
        assert!(
            resp.starts_with("HTTP/1.1 503 Service Unavailable\r\n"),
            "esperado 503 fail-closed em {}: {resp}",
            pedidos[idx].1
        );
        assert!(resp.contains(r#"{"erro":"observacao_insuficiente"}"#));
    }
    assert!(respostas[4].starts_with("HTTP/1.1 200 OK\r\n"));
}
