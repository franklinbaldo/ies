//! GO 37–40. Propriedades no mesmo SQLite pela CLI e pelo HTTP de loopback.
use super::*;

#[test]
fn cli_altera_apenas_descricao_e_rele_em_nova_invocacao() {
    for com_indice in [false, true] {
        conferir_edicao(com_indice, false);
    }
}

#[test]
fn cli_altera_descricao_com_unidade_explicita() {
    for com_indice in [false, true] {
        conferir_edicao(com_indice, true);
    }
}

fn conferir_edicao(com_indice: bool, unidade: bool) {
    let pasta = Pasta::nova();
    let anterior = "Descrição anterior";
    let nova = "Descrição alterada & conferida";
    let vizinha = "Descrição de outro documento";
    let mut cadastrar = criar(true);
    cadastrar.extend(["--descricao", anterior]);
    let mut cadastrar_vizinho = criar(true);
    cadastrar_vizinho.extend(["--descricao", vizinha]);
    let previa = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--descricao",
        nova,
    ];
    let mut previa = previa.to_vec();
    if unidade {
        previa.extend(["--unidade", "TESTE"]);
    }
    let mut confirmar = previa.clone();
    confirmar.push("--confirmar");
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        com_indice,
        |_, _| {},
        |comando, _| {
            [
                comando(&cadastrar),
                comando(&cadastrar_vizinho),
                comando(&previa),
                comando(&confirmar),
                comando(&confirmar),
            ]
        },
    );
    let documentos = estado.documentos;
    for (saida, etapa) in saidas
        .iter()
        .zip(["criar", "criar vizinho", "prévia", "gravar", "reler"])
    {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{etapa}: {} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let previa = json(&saidas[2]);
    assert_eq!(previa["estado"], "previa");
    assert_eq!(previa["requisicoes"], if com_indice { 3 } else { 5 });
    let gravacao = json(&saidas[3]);
    assert_eq!(gravacao["estado"], "confirmado");
    assert_eq!(
        gravacao["requisicoes"],
        if com_indice && unidade {
            5
        } else if com_indice {
            3
        } else {
            7
        },
        "{trilha:?}"
    );
    assert_eq!(gravacao["descricao_anterior"], anterior);
    assert_eq!(gravacao["descricao"], nova);
    assert_eq!(gravacao["id_documento"], "2");
    assert_eq!(gravacao["id_procedimento"], "10");
    let repeticao = json(&saidas[4]);
    assert_eq!(repeticao["estado"], "sem_alteracao");
    assert_eq!(
        repeticao["requisicoes"],
        if com_indice && unidade {
            3
        } else if com_indice {
            1
        } else {
            5
        },
        "{trilha:?}"
    );
    let escritas: Vec<_> = trilha
        .iter()
        .enumerate()
        .filter(|(_, pedido)| pedido.starts_with("POST documento_alterar:"))
        .collect();
    let [(posicao, escrita)] = escritas.as_slice() else {
        panic!("esperava uma única alteração: {trilha:?}");
    };
    assert!(escrita.starts_with("POST documento_alterar: 302"));
    assert!(trilha[posicao + 1].starts_with("GET documento_alterar: 200"));
    let [original, alvo, vizinho] = documentos.as_slice() else {
        panic!("os três documentos devem continuar presentes");
    };
    assert_eq!(original.numero_sei, "1000001");
    assert_eq!(original.descricao, "Anterior");
    assert_eq!(
        (
            alvo.id,
            alvo.numero_sei.as_str(),
            alvo.tipo.as_str(),
            alvo.descricao.as_str()
        ),
        (2, "1000002", "Despacho", nova)
    );
    assert_eq!(
        (
            vizinho.id,
            vizinho.numero_sei.as_str(),
            vizinho.tipo.as_str(),
            vizinho.descricao.as_str()
        ),
        (3, "1000003", "Despacho", vizinha)
    );
}

#[test]
fn cli_altera_descricao_recusando_oferta_de_outro_documento_no_indice() {
    let pasta = Pasta::nova();
    let indice_file = pasta.0.join("indice/jornada.sqlite3");
    let previa = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--descricao",
        "Alvo conferido pelo cadastro",
    ];
    let confirmar = [previa.as_slice(), &["--confirmar"]].concat();
    let ((confirmada, explicita), trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |_, _| {},
        |comando, _| {
            let criado = comando(&criar(true));
            assert!(
                criado.status.success(),
                "{}",
                String::from_utf8_lossy(&criado.stderr)
            );
            let entrada = comando(&previa);
            assert!(
                entrada.status.success(),
                "{}",
                String::from_utf8_lossy(&entrada.stderr)
            );
            let indice = Connection::open(&indice_file).unwrap();
            assert_eq!(
                indice.execute(
                    "UPDATE link_assinado SET url=replace(url, 'id_documento=2&', 'id_documento=1&')
                     WHERE acao='documento_alterar' AND objeto='2' AND instr(url, 'id_documento=2&') > 0",
                    [],
                ).unwrap(),
                1
            );
            let confirmada = comando(&confirmar);
            let explicita = [&["--unidade", "TESTE"][..], confirmar.as_slice()].concat();
            (confirmada, comando(&explicita))
        },
    );
    for saida in [&confirmada, &explicita] {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let confirmada = json(&confirmada);
    assert_eq!(confirmada["estado"], "confirmado");
    assert_eq!(confirmada["requisicoes"], 5);
    assert_eq!(confirmada["id_documento"], "2");
    let explicita = json(&explicita);
    assert_eq!(explicita["estado"], "sem_alteracao");
    assert_eq!(explicita["requisicoes"], 3);
    assert_eq!(
        trilha
            .iter()
            .filter(|pedido| pedido.starts_with("POST documento_alterar:"))
            .count(),
        1
    );
    let [original, alvo] = estado.documentos.as_slice() else {
        panic!("dois documentos na fixture");
    };
    assert_eq!(original.descricao, "Anterior");
    assert_eq!(alvo.descricao, "Alvo conferido pelo cadastro");
}

#[test]
fn cadastro_lido_por_documento_obter_antecipa_previa_de_edicao() {
    for com_propriedades in [false, true] {
        conferir_leitura_e_previa(com_propriedades);
    }
}

fn conferir_leitura_e_previa(com_propriedades: bool) {
    let pasta = Pasta::nova();
    let mut criar_documento = criar(true);
    criar_documento.extend(["--descricao", "Descrição existente"]);
    let mut leitura = vec!["--json", "documento", "--processo", NUP, "1000002"];
    if com_propriedades {
        leitura.push("--com-propriedades");
    }
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |_, _| {},
        |comando, _| {
            [
                comando(&criar_documento),
                comando(&leitura),
                comando(&[
                    "--json",
                    "documento",
                    "--processo",
                    NUP,
                    "alterar",
                    "1000002",
                    "--descricao",
                    "Descrição proposta",
                ]),
            ]
        },
    );
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{} (trilha: {trilha:?})",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let leitura = json(&saidas[1]);
    let propriedades = &leitura["documentos"][0]["propriedades"];
    if com_propriedades {
        assert_eq!(propriedades["descricao"], "Descrição existente");
    } else {
        assert!(propriedades.is_null());
    }
    let previa = json(&saidas[2]);
    assert_eq!(previa["descricao_anterior"], "Descrição existente");
    assert_eq!(previa["id_documento"], "2");
    assert_eq!(previa["estado"], "previa");
    assert_eq!(previa["requisicoes"], 1, "{trilha:?}");
    assert!(
        trilha
            .last()
            .unwrap()
            .starts_with("GET documento_alterar: 200")
    );
    assert!(
        trilha
            .iter()
            .all(|pedido| !pedido.starts_with("POST documento_alterar:"))
    );
    assert_eq!(estado.documentos[1].descricao, "Descrição existente");
    assert_eq!(
        leitura["requisicoes"],
        2 + u64::from(com_propriedades),
        "{trilha:?}"
    );
}
