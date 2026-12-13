use super::*;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;

const CSS: &str = "<p style='text-align:justify'>&nbsp;</p>";
const ORIENTACAO: &str = "Edite o arquivo e, de preferência, siga os estilos que ele já contém.";

// Hipótese de minuta mínima para a transição no anti-IES. A revisão só surge
// com a inserção do novo documento, e a leitura posterior usa o mesmo SQLite.
pub(super) fn semear_revisao_na_criacao(banco: &Connection) {
    banco
        .execute_batch(&format!(
            "CREATE TEMP TRIGGER revisao_inicial AFTER INSERT ON documento_simulado
             BEGIN
                INSERT INTO documento_revisao
                    (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
                VALUES (new.origem, new.cenario, new.id_documento, 1, 'TESTE', 'TESTE',
                        '17/11/2026 10:00:00', '{}');
             END;",
            CSS.replace('\'', "''")
        ))
        .unwrap();
}

#[test]
fn cria_base_e_copia_editavel_e_publica_orientacao_nas_duas_saidas() {
    for modo_json in [true, false] {
        let pasta = Pasta::nova();
        let mut args = criar(true);
        if !modo_json {
            args.remove(0);
        }
        let (saidas, trilha, quantidade) = executar_em(&pasta, &[&args], false, false);
        let saida = &saidas[0];
        assert!(
            saida.status.success(),
            "{}: {trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(quantidade, 2);
        let escrita = trilha
            .iter()
            .position(|pedido| pedido.starts_with("POST documento_gerar:"))
            .unwrap();
        assert_eq!(escrita, 7, "{trilha:?}");
        let depois: Vec<_> = trilha
            .iter()
            .skip(escrita + 1)
            .map(|pedido| pedido.split_once(':').unwrap().0)
            .collect();
        assert_eq!(
            depois,
            [
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET documento_visualizar",
            ],
        );
        assert_eq!(trilha.len(), 13, "{trilha:?}");
        let nome = "1000002.v2.html";
        if modo_json {
            let resultado = json(saida);
            assert_eq!(resultado["copia_editavel"]["arquivo"], nome);
            assert_eq!(resultado["copia_editavel"]["orientacao"], ORIENTACAO);
            assert_eq!(resultado["requisicoes"], trilha.len());
        } else {
            let texto = String::from_utf8_lossy(&saida.stdout);
            assert!(texto.contains(&format!("Cópia editável: {nome}\n{ORIENTACAO}")));
        }
        let base = pasta.0.join("1000002.v1.html");
        let edicao = pasta.0.join(nome);
        let original = fs::read_to_string(&base).unwrap();
        assert!(original.contains(CSS));
        assert_eq!(fs::read_to_string(&edicao).unwrap(), original);
        assert_eq!(
            fs::metadata(&edicao).unwrap().permissions().mode() & 0o777,
            0o600
        );
        fs::write(&edicao, "texto independente").unwrap();
        assert_eq!(fs::read_to_string(&base).unwrap(), original);
    }
}

#[test]
fn copia_editavel_confirmada_compara_indice_desligado_e_ligado() {
    for com_indice in [false, true] {
        let pasta = Pasta::nova();
        let (saidas, trilha, estado) = executar_jornada(
            &pasta,
            false,
            FalhaEdicao::Nenhuma,
            false,
            com_indice,
            |_, _| {},
            |comando, _| [comando(&criar(true))],
        );
        let saida = &saidas[0];
        assert!(
            saida.status.success(),
            "índice={com_indice}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let resultado = json(saida);
        assert_eq!(resultado["confirmado"], true);
        assert_eq!(resultado["numero_sei"], "1000002");
        assert_eq!(resultado["copia_editavel"]["arquivo"], "1000002.v2.html");
        assert_eq!(resultado["requisicoes"].as_u64(), Some(trilha.len() as u64));
        assert_eq!(
            trilha.len(),
            if com_indice { 10 } else { 13 },
            "confirmação, índice ligado={com_indice}: {trilha:?}"
        );
        assert_eq!(
            estado.documentos.len(),
            2,
            "original preservado e uma criação"
        );
        assert_eq!(
            trilha
                .iter()
                .filter(|pedido| pedido.starts_with("POST documento_gerar:"))
                .count(),
            1,
            "índice={com_indice}: {trilha:?}"
        );
        let post = trilha
            .iter()
            .position(|pedido| pedido.starts_with("POST documento_gerar:"))
            .expect("POST único");
        let pos_post = post + 1;
        assert!(trilha[pos_post].starts_with(if com_indice {
            "GET procedimento_visualizar: 200"
        } else {
            "GET procedimento_controlar: 200"
        }));
        let ultimas: Vec<_> = trilha[pos_post..]
            .iter()
            .rev()
            .take(2)
            .map(|pedido| pedido.split_once(':').unwrap().0)
            .collect();
        assert_eq!(
            ultimas,
            ["GET documento_visualizar", "GET procedimento_visualizar"],
            "a cópia usa a árvore recém-conferida: {trilha:?}",
        );
        let copia = fs::read_to_string(pasta.0.join("1000002.v2.html")).unwrap();
        assert!(copia.contains(CSS));
        assert_eq!(
            fs::metadata(pasta.0.join("1000002.v2.html"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}

#[test]
fn previa_e_confirmacao_com_copia_editavel_medem_jornada() {
    for com_indice in [false, true] {
        let pasta = Pasta::nova();
        let ((previa, confirmacao, fim_da_previa, total), trilha, estado) = executar_jornada(
            &pasta,
            false,
            FalhaEdicao::Nenhuma,
            false,
            com_indice,
            |_, _| {},
            |comando, requisicoes| {
                let previa = comando(&criar(false));
                let fim_da_previa = requisicoes.lock().unwrap().len();
                let confirmacao = comando(&criar(true));
                let total = requisicoes.lock().unwrap().len();
                (previa, confirmacao, fim_da_previa, total)
            },
        );

        assert!(
            previa.status.success(),
            "prévia, índice={com_indice}: {}",
            String::from_utf8_lossy(&previa.stderr)
        );
        assert!(
            confirmacao.status.success(),
            "confirmação, índice={com_indice}: {}",
            String::from_utf8_lossy(&confirmacao.stderr)
        );
        let previa_json = json(&previa);
        assert_eq!(previa_json["confirmado"], false);
        assert!(previa_json.get("copia_editavel").is_none());
        let confirmacao_json = json(&confirmacao);
        assert_eq!(confirmacao_json["confirmado"], true);
        assert_eq!(confirmacao_json["numero_sei"], "1000002");
        assert_eq!(
            confirmacao_json["copia_editavel"]["arquivo"],
            "1000002.v2.html"
        );
        assert_eq!(
            previa_json["requisicoes"].as_u64(),
            Some(fim_da_previa as u64)
        );
        assert_eq!(
            confirmacao_json["requisicoes"].as_u64(),
            Some((total - fim_da_previa) as u64)
        );
        assert_eq!(fim_da_previa, 7, "prévia CLI: {trilha:?}");
        assert_eq!(
            total - fim_da_previa,
            if com_indice { 8 } else { 13 },
            "confirmação CLI: {trilha:?}"
        );
        assert_eq!(total, trilha.len());
        assert_eq!(estado.documentos.len(), 2);
        let processo = processos::ler(&estado.banco, &estado.instalacao, CENARIO, "10")
            .unwrap()
            .unwrap();
        assert_eq!(processo.aberto_em, ["TESTE"]);

        let pedidos_da_previa = &trilha[..fim_da_previa];
        let pedidos_da_confirmacao = &trilha[fim_da_previa..];
        assert_eq!(
            pedidos_da_previa
                .iter()
                .filter(|pedido| pedido.starts_with("POST documento_gerar:"))
                .count(),
            0,
            "prévia não pode enviar escrita: {pedidos_da_previa:?}"
        );
        assert_eq!(
            pedidos_da_confirmacao
                .iter()
                .filter(|pedido| pedido.starts_with("POST documento_gerar:"))
                .count(),
            1,
            "confirmação deve enviar um POST: {pedidos_da_confirmacao:?}"
        );
        assert!(
            pedidos_da_confirmacao
                .iter()
                .any(|pedido| { pedido.starts_with("GET procedimento_trabalhar: 200") })
        );
        assert!(
            pedidos_da_confirmacao
                .iter()
                .any(|pedido| { pedido.starts_with("GET documento_gerar: 200") })
        );
        assert!(
            pedidos_da_confirmacao
                .last()
                .is_some_and(|pedido| pedido.starts_with("GET documento_visualizar: 200"))
        );

        let copia = fs::read_to_string(pasta.0.join("1000002.v2.html")).unwrap();
        assert!(copia.contains(CSS));
        assert_eq!(
            fs::metadata(pasta.0.join("1000002.v2.html"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        eprintln!(
            "documento criar: índice={com_indice}, prévia={fim_da_previa}, confirmação={}, total={total}",
            total - fim_da_previa
        );
    }
}

#[test]
fn conflito_local_preserva_o_arquivo_e_o_numero_da_criacao_confirmada() {
    let pasta = Pasta::nova();
    let arquivo = pasta.privado("1000002.v2.html", "edição preexistente");
    let (saidas, trilha, quantidade) = executar_em(&pasta, &[&criar(true)], false, false);
    let saida = &saidas[0];
    assert_eq!(saida.status.code(), Some(1));
    let resultado = json(saida);
    assert_eq!(resultado["numero_sei"], "1000002");
    assert_eq!(resultado["confirmado"], true);
    assert!(resultado.get("copia_editavel").is_none());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("A cópia editável falhou"));
    assert_eq!(fs::read_to_string(arquivo).unwrap(), "edição preexistente");
    assert!(!pasta.0.join("1000002.v1.html").exists());
    assert_eq!(quantidade, 2);
    assert_eq!(
        trilha
            .iter()
            .filter(|p| p.starts_with("POST documento_gerar:"))
            .count(),
        1
    );
}

#[test]
fn copia_editavel_em_pasta_escolhida_grava_fora_do_cwd() {
    let pasta = Pasta::nova();
    let destino = pasta.0.join("saida_escolhida");
    fs::create_dir(&destino).unwrap();
    fs::set_permissions(&destino, fs::Permissions::from_mode(0o700)).unwrap();
    let destino_texto = destino.to_string_lossy().into_owned();
    let mut args = criar(true);
    args.push("--copia-editavel");
    args.push(&destino_texto);
    let (saidas, trilha, quantidade) = executar_em(&pasta, &[&args], false, false);
    let saida = &saidas[0];
    assert!(
        saida.status.success(),
        "{}: {trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(quantidade, 2);
    let resultado = json(saida);
    let nome = "1000002.v2.html";
    assert_eq!(resultado["copia_editavel"]["arquivo"], nome);
    assert!(destino.join("1000002.v1.html").is_file());
    assert!(destino.join(nome).is_file());
    assert!(!pasta.0.join("1000002.v1.html").exists());
    assert!(!pasta.0.join(nome).exists());
}

