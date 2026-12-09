//! Jornada documental composta: CLI real e SQLite em loopback.
//! G594: corpo do teste; a composição não é replay original.
use super::*;
use iesei::documento_versoes;
use std::fs;

const CORPO_ANTIGO: &str = "<p style='text-align:justify'>&nbsp;</p>";
const CORPO_A: &str = "<p>Conteúdo A</p>";
const CORPO_B: &str = "<p>G594: conteúdo B da jornada</p>";

fn conferir(saida: Output) -> Value {
    assert!(
        saida.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&saida.stderr)
    );
    json(&saida)
}

fn exercitar_jornada(
    comando: &dyn Fn(&[&str]) -> Output,
    pasta: &Pasta,
    registro: &Mutex<Vec<String>>,
    falha_edicao: FalhaEdicao,
) -> String {
    let criado = conferir(comando(&criar(true)));
    assert_eq!(criado["confirmado"], true);
    let doc = criado["numero_sei"].as_str().unwrap();
    let antes = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
    assert_eq!(antes["numero"], doc);
    assert_eq!(antes["processo"], NUP);
    let inicial = antes["versao_atual"].as_u64().unwrap();
    let iniciais = antes["versoes"].as_array().unwrap();
    assert_eq!(iniciais.len(), 2);
    assert_eq!(antes["total"].as_u64().unwrap(), iniciais.len() as u64);
    let v = inicial.to_string();
    let proxima = inicial.checked_add(1).unwrap();
    let base_nome = format!("{doc}.v{inicial}.html");
    let editada_nome = format!("{doc}.v{proxima}.html");
    assert_eq!(criado["copia_editavel"]["arquivo"], editada_nome);
    let destino = pasta.0.to_str().unwrap();
    let a = conferir(comando(&[
        "--json",
        "documento",
        doc,
        "--versao",
        &v,
        "--saida",
        destino,
        "--sem-cache",
    ]));
    assert_eq!(a["documentos"][0]["numero"], doc);
    assert_eq!(a["documentos"][0]["versao"], inicial);
    let base = fs::read_to_string(pasta.0.join(&base_nome)).unwrap();
    assert_eq!(
        fs::read_to_string(pasta.0.join(&editada_nome)).unwrap(),
        base
    );
    let (inicio, resto) = base.split_once("<main id='corpoEditavel'>").unwrap();
    let (corpo_a, fim) = resto.split_once("</main>").unwrap();
    let corpo_b = CORPO_B;
    assert_eq!(corpo_a, CORPO_A);
    assert!(!base.contains(corpo_b));
    let editada = format!("{inicio}<main id='corpoEditavel'>{corpo_b}</main>{fim}");
    pasta.privado(&editada_nome, &editada);

    // Fotografar também as revisões anteriores à versão atual, por identidade
    // publicada pela CLI; o teste sintético não assume que a primeira seja 1.
    let fotos = pasta.0.join("jornada-antes");
    fs::create_dir(&fotos).unwrap();
    let antigas: Vec<_> = iniciais
        .iter()
        .map(|linha| linha["versao"].as_u64().unwrap())
        .filter(|&versao| versao != inicial)
        .map(|versao| {
            let html = ler_revisao(comando, doc, versao, inicial, &fotos);
            let (_, resto) = html.split_once("<main id='corpoEditavel'>").unwrap();
            assert_eq!(resto.split_once("</main>").unwrap().0, CORPO_ANTIGO);
            (versao, html)
        })
        .collect();
    assert_eq!(antigas.len() + 1, iniciais.len());

    let n = registro.lock().unwrap().len();
    let previa = conferir(comando(&[
        "--json",
        "documento",
        "salvar",
        doc,
        "--versao",
        &v,
    ]));
    assert_eq!(previa["confirmado"], false);
    assert_eq!(registro.lock().unwrap().len(), n);

    let saida = comando(&[
        "--json",
        "documento",
        "salvar",
        doc,
        "--versao",
        &v,
        "--confirmar",
    ]);
    if falha_edicao == FalhaEdicao::Nenhuma {
        let salvo = conferir(saida);
        assert_eq!(salvo["confirmado"], true);
        assert_eq!(salvo["releitura_confirmada"], true);
        assert_eq!(salvo["versao_criada"], proxima);
    } else {
        falha_cli::falha(&saida, "EdicaoNaoComprovada");
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stderr.contains("não repita --confirmar"));
        assert!(stderr.contains("ies documento listar-versoes DOC"));
        assert!(stderr.contains("ies documento DOC --sem-cache --saida DIR"));
        assert!(stderr.contains("ies documento DOC --versao N --sem-cache --saida DIR"));
        assert!(stderr.contains("N é a versão editada"));
    }
    // Consultar o estado persistido antes de decidir sobre nova escrita.
    let depois = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
    assert_eq!(depois["numero"], doc);
    assert_eq!(depois["processo"], NUP);
    assert_eq!(depois["versao_atual"], proxima);
    let posteriores = depois["versoes"].as_array().unwrap();
    assert_eq!(posteriores.len(), iniciais.len() + 1);
    assert_eq!(depois["total"].as_u64().unwrap(), posteriores.len() as u64);
    assert_eq!(
        posteriores
            .iter()
            .filter(|r| r["versao"] == proxima)
            .count(),
        1
    );
    let preservadas: Vec<_> = posteriores
        .iter()
        .filter(|r| r["versao"] != proxima)
        .collect();
    assert_eq!(preservadas, iniciais.iter().collect::<Vec<_>>());

    // Não ler as fotos locais como prova do servidor: usar diretório novo.
    let releitura = pasta.0.join("jornada-releitura");
    fs::create_dir(&releitura).unwrap();
    let destino = releitura.to_str().unwrap();
    let historica = conferir(comando(&[
        "--json",
        "documento",
        doc,
        "--versao",
        &v,
        "--saida",
        destino,
        "--sem-cache",
    ]));
    assert_eq!(historica["documentos"][0]["numero"], doc);
    assert_eq!(historica["documentos"][0]["versao"], inicial);
    assert_eq!(historica["documentos"][0]["versao_atual"], proxima);
    assert_eq!(
        fs::read_to_string(releitura.join(&base_nome)).unwrap(),
        base
    );
    for (versao, html) in antigas {
        assert_eq!(ler_revisao(comando, doc, versao, proxima, &releitura), html);
    }
    let atual = conferir(comando(&[
        "--json",
        "documento",
        doc,
        "--saida",
        destino,
        "--sem-cache",
    ]));
    assert_eq!(atual["documentos"][0]["numero"], doc);
    assert_eq!(atual["documentos"][0]["versao"], proxima);
    let publicada = fs::read_to_string(releitura.join(&editada_nome)).unwrap();
    let (_, resto) = publicada.split_once("<main id='corpoEditavel'>").unwrap();
    assert_eq!(resto.split_once("</main>").unwrap().0, corpo_b);
    assert_eq!(fs::read_to_string(pasta.0.join(&base_nome)).unwrap(), base);
    assert_eq!(
        fs::read_to_string(pasta.0.join(&editada_nome)).unwrap(),
        editada
    );
    if falha_edicao == FalhaEdicao::Nenhuma {
        // Após a releitura independente de B, simular um operador com uma
        // edição diferente C ainda baseada na revisão antiga A (não um retry).
        let corpo_c = "<p>Proposta C sobre base antiga</p>";
        let obsoleta = format!("{inicio}<main id='corpoEditavel'>{corpo_c}</main>{fim}");
        pasta.privado(&editada_nome, &obsoleta);
        let inicio_recusa = registro.lock().unwrap().len();
        let recusada = comando(&[
            "--json",
            "documento",
            "salvar",
            doc,
            "--versao",
            &v,
            "--confirmar",
        ]);
        falha_cli::falha(&recusada, "VersaoAlterada");
        {
            let trilha = registro.lock().unwrap();
            let janela = &trilha[inicio_recusa..];
            assert!(janela.iter().any(|p| p.starts_with("GET ")));
            assert!(!janela.iter().any(|p| p.starts_with("POST editor_salvar:")));
            assert!(!janela.iter().any(|p| p.starts_with("GET editor_montar:")));
        }
        assert_eq!(fs::read_to_string(pasta.0.join(&base_nome)).unwrap(), base);
        assert_eq!(
            fs::read_to_string(pasta.0.join(&editada_nome)).unwrap(),
            obsoleta
        );
    }
    let trilha = registro.lock().unwrap();
    for acao in ["POST documento_gerar:", "POST editor_salvar:"] {
        assert_eq!(trilha.iter().filter(|p| p.starts_with(acao)).count(), 1);
    }
    doc.to_owned()
}

fn ler_revisao(
    comando: &dyn Fn(&[&str]) -> Output,
    doc: &str,
    versao: u64,
    atual: u64,
    pasta: &std::path::Path,
) -> String {
    let resultado = conferir(comando(&[
        "--json",
        "documento",
        doc,
        "--versao",
        &versao.to_string(),
        "--saida",
        pasta.to_str().unwrap(),
        "--sem-cache",
    ]));
    assert_eq!(resultado["documentos"][0]["numero"], doc);
    assert_eq!(resultado["documentos"][0]["versao"], versao);
    assert_eq!(resultado["documentos"][0]["versao_atual"], atual);
    fs::read_to_string(pasta.join(format!("{doc}.v{versao}.html"))).unwrap()
}

// Fixture local da jornada: a criação normal já insere v1 no harness.
// A variante observada nas listas Todos tem duas revisões iniciais. O
// conteúdo de v2 e a oferta de editor abaixo são hipóteses sintéticas.
fn preparar_jornada(banco: &Connection, _: &Instalacao) {
    banco
        .execute_batch(
            "CREATE TEMP TRIGGER jornada_revisao_e_editor AFTER INSERT ON documento_simulado
             BEGIN
                INSERT INTO documento_revisao
                    (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
                VALUES (new.origem, new.cenario, new.id_documento, 2, 'TESTE', 'TESTE',
                        '17/11/2026 10:00:01', '<p>Conteúdo A</p>');
                INSERT INTO documento_editor
                    (origem, cenario, id_documento, editavel, assinaturas)
                VALUES (new.origem, new.cenario, new.id_documento, 1, 0);
             END;",
        )
        .unwrap();
}

#[test]
fn cli_cria_edita_lista_e_rele_versao_anterior_na_mesma_jornada() {
    conferir_jornada(FalhaEdicao::Nenhuma);
}

#[test]
fn cli_rele_edicao_apos_recibo_incerto_sem_repetir_post() {
    conferir_jornada(FalhaEdicao::Recibo);
}

#[test]
fn cli_nao_confirma_edicao_com_editor_atrasado_apos_post() {
    conferir_jornada(FalhaEdicao::EditorAtrasado);
}

fn conferir_jornada(falha_edicao: FalhaEdicao) {
    let pasta = Pasta::nova();
    let (doc, trilha, estado) = executar_jornada(
        &pasta,
        false,
        falha_edicao,
        false,
        false,
        preparar_jornada,
        |comando, registro| exercitar_jornada(comando, &pasta, registro, falha_edicao),
    );
    let documentos = &estado.documentos;
    assert_eq!(documentos.len(), 2, "original e exatamente uma criação");
    assert_eq!(documentos.iter().filter(|d| d.numero_sei == doc).count(), 1);
    let vizinho = documentos.iter().find(|d| d.numero_sei != doc).unwrap();
    assert_eq!(vizinho.descricao, "Anterior");
    let vizinho_id = vizinho.id.to_string();
    let preservado =
        documento_versoes::ler(&estado.banco, &estado.instalacao, CENARIO, &vizinho_id)
            .unwrap()
            .unwrap();
    assert_eq!(preservado.id_documento, vizinho_id);
    assert_eq!(preservado.numero, vizinho.numero_sei);
    assert_eq!(preservado.numero_processo, NUP);
    assert_eq!(preservado.id_procedimento, "10");
    assert_eq!(preservado.revisoes.len(), 1);
    let revisao = &preservado.revisoes[0];
    assert_eq!(revisao.versao.get(), 1);
    assert_eq!(revisao.html_corpo, CORPO_ANTIGO);
    assert_eq!(revisao.usuario, "TESTE");
    assert_eq!(revisao.unidade, "TESTE");
    assert_eq!(revisao.modificacao, "17/11/2026 10:00:00");
    conferir_persistencia(&estado, &doc);
    assert_eq!(
        trilha
            .iter()
            .filter(|p| p.starts_with("POST editor_salvar:"))
            .count(),
        1
    );
}

fn conferir_persistencia(estado: &EstadoJornada, doc: &str) {
    let ids =
        documento_versoes::ids_por_numero(&estado.banco, &estado.instalacao, CENARIO, doc).unwrap();
    assert_eq!(ids.len(), 1);
    let persistido = documento_versoes::ler(&estado.banco, &estado.instalacao, CENARIO, &ids[0])
        .unwrap()
        .unwrap();
    let cadastro = estado
        .documentos
        .iter()
        .find(|d| d.numero_sei == doc)
        .unwrap();
    assert_eq!(persistido.id_documento, cadastro.id.to_string());
    assert_eq!(persistido.numero, doc);
    assert_eq!(persistido.numero_processo, NUP);
    assert_eq!(persistido.id_procedimento, "10");
    assert_eq!(
        persistido
            .revisoes
            .iter()
            .map(|r| r.versao.get())
            .collect::<Vec<_>>(),
        vec![1, 2, 3],
        "três revisões na fixture sintética, nenhuma duplicação"
    );
    assert_eq!(persistido.revisoes[0].html_corpo, CORPO_ANTIGO);
    let anterior = &persistido.revisoes[1];
    assert_eq!(anterior.html_corpo, CORPO_A);
    assert_eq!(anterior.usuario, "TESTE");
    assert_eq!(anterior.unidade, "TESTE");
    assert_eq!(anterior.modificacao, "17/11/2026 10:00:01");
    assert_eq!(persistido.revisoes[2].html_corpo, CORPO_B);
    let oferta: (i64, i64) = estado
        .banco
        .query_row(
            "SELECT editavel, assinaturas FROM documento_editor
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
            rusqlite::params![estado.instalacao.url_base(), CENARIO, ids[0]],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(oferta, (1, 0));
}

#[path = "jornada_falhas.rs"]
mod jornada_falhas;

#[path = "jornada_corrida.rs"]
mod jornada_corrida;
