//! Jornada documental composta: CLI real e SQLite em loopback.
//! G594: corpo do teste; a composição não é replay original.
use super::*;
use std::fs;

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
    let nova_v = proxima.to_string();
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
    assert_eq!(fs::read_to_string(pasta.0.join(&editada_nome)).unwrap(), base);
    let (inicio, resto) = base.split_once("<main id='corpoEditavel'>").unwrap();
    let (corpo_a, fim) = resto.split_once("</main>").unwrap();
    let corpo_b = "<p>G594: conteúdo B da jornada</p>";
    assert_ne!(corpo_a, corpo_b);
    assert!(!base.contains(corpo_b));
    let editada = format!("{inicio}<main id='corpoEditavel'>{corpo_b}</main>{fim}");
    pasta.privado(&editada_nome, &editada);

    let n = registro.lock().unwrap().len();
    let previa = conferir(comando(&["--json", "documento", "salvar", doc, "--versao", &v]));
    assert_eq!(previa["confirmado"], false);
    assert_eq!(registro.lock().unwrap().len(), n);

    let salvo = conferir(comando(&[
        "--json",
        "documento",
        "salvar",
        doc,
        "--versao",
        &v,
        "--confirmar",
    ]));
    assert_eq!(salvo["confirmado"], true);
    assert_eq!(salvo["releitura_confirmada"], true);
    assert_eq!(salvo["versao_criada"], proxima);
    let depois = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
    assert_eq!(depois["numero"], doc);
    assert_eq!(depois["processo"], NUP);
    assert_eq!(depois["versao_atual"], proxima);
    let posteriores = depois["versoes"].as_array().unwrap();
    assert_eq!(posteriores.len(), iniciais.len() + 1);
    assert_eq!(depois["total"].as_u64().unwrap(), posteriores.len() as u64);
    assert_eq!(
        posteriores.iter().filter(|r| r["versao"] == proxima).count(),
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
    assert_eq!(fs::read_to_string(releitura.join(&base_nome)).unwrap(), base);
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
    let trilha = registro.lock().unwrap();
    for acao in ["POST documento_gerar:", "POST editor_salvar:"] {
        assert_eq!(trilha.iter().filter(|p| p.starts_with(acao)).count(), 1);
    }
    doc.to_owned()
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
    let pasta = Pasta::nova();
    let (doc, trilha, documentos) = executar_jornada(
        &pasta,
        false,
        false,
        preparar_jornada,
        |comando, registro| exercitar_jornada(comando, &pasta, registro),
    );
    assert_eq!(documentos.len(), 2, "original e exatamente uma criação");
    assert_eq!(
        documentos.iter().filter(|d| d.numero_sei == doc).count(),
        1
    );
    assert_eq!(documentos[0].descricao, "Anterior");
    assert_eq!(
        trilha.iter().filter(|p| p.starts_with("POST editor_salvar:")).count(),
        1
    );
}
