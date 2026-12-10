use super::*;

fn guardar_oferta(amb: &Ambiente, processo: &str) -> String {
    let url = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisar&id_procedimento={processo}&id_documento={ID_DOC}&{CONTEXTO_SINTETICO}&infra_hash={}",
        hash('e')
    );
    amb.indice.guardar_link(
        &instalacao(),
        chave(
            &geracao(),
            AcaoDoSei::ProcedimentoTrabalhar,
            &format!("documento-numero:{DOC}"),
        ),
        &url,
    );
    url
}

#[test]
fn oferta_da_busca_documental_dispensa_pesquisa_rapida_e_confere_a_arvore() {
    let amb = ambiente();
    let url = guardar_oferta(&amb, ID);
    let (resultado, trilha) = rodar_doc(
        &amb,
        DOC,
        None,
        vec![
            ok(tela_do_documento(ID_DOC)),
            ok(arvore_dos_dois()),
            ok(conteudo(DOC)),
        ],
    );
    let lido = resultado.unwrap();
    assert_eq!(lido.requisicoes, 3);
    assert_eq!(lido.id_documento, ID_DOC);
    assert_eq!(lido.processo.nup, NUP);
    assert_eq!(
        trilha,
        [
            get(&url),
            get(&absoluta(&src_da_arvore_do_documento(ID, ID_DOC))),
            get(&url_conteudo(ID_DOC)),
        ]
    );
    assert!(
        amb.indice
            .link(
                &instalacao(),
                chave(&geracao(), AcaoDoSei::ProcedimentoTrabalhar, ID),
            )
            .is_none()
    );
}

#[test]
fn oferta_da_busca_documental_sem_tela_conferivel_cai_na_pesquisa_rapida() {
    for (processo, tela) in [
        ("99", tela_do_documento(ID_DOC)),
        (ID, tela_do_processo(UNIDADE, &[])),
        (ID, "<html><body>Tela indisponível</body></html>".into()),
    ] {
        let amb = ambiente();
        let url = guardar_oferta(&amb, processo);
        let (resultado, trilha) = rodar_doc(
            &amb,
            DOC,
            None,
            vec![
                ok(tela),
                ok(controle(&[(ID, "OUTRO-1")])),
                r302(&trabalhar_rapida_documento(ID_DOC)),
                ok(tela_do_documento(ID_DOC)),
                ok(arvore_dos_dois()),
                ok(conteudo(DOC)),
            ],
        );
        let lido = resultado.unwrap();
        assert_eq!(lido.requisicoes, 6);
        assert_eq!(lido.processo.id, ID);
        assert_eq!(trilha[0], get(&url));
        assert_eq!(trilha[1], get(&url_controle()));
        assert!(
            amb.indice
                .link(
                    &instalacao(),
                    chave(
                        &geracao(),
                        AcaoDoSei::ProcedimentoTrabalhar,
                        &format!("documento-numero:{DOC}"),
                    ),
                )
                .is_none()
        );
    }
}

#[test]
fn oferta_da_busca_documental_reabre_documento_ausente_do_processo_anterior() {
    let amb = ambiente();
    let inst = instalacao();
    let id_anterior = "99";
    let nup_anterior = "00001.000099/2026-01";
    let url_anterior = url_arvore(id_anterior);
    amb.indice
        .registrar_processo(&inst, nup_anterior, id_anterior);
    amb.indice
        .registrar_documentos(&inst, id_anterior, &[(DOC, ID_DOC)]);
    amb.indice.guardar_link(
        &inst,
        chave(&geracao(), AcaoDoSei::ProcedimentoVisualizar, id_anterior),
        &url_anterior,
    );
    let oferta = guardar_oferta(&amb, ID);
    let (resultado, trilha) = rodar_doc(
        &amb,
        DOC,
        None,
        vec![
            ok(arvore(&[no_processo(0, id_anterior, nup_anterior)])),
            ok(tela_do_documento(ID_DOC)),
            ok(arvore_dos_dois()),
            ok(conteudo(DOC)),
        ],
    );
    let documento = resultado.unwrap();
    assert_eq!(documento.requisicoes, 4);
    assert_eq!(documento.processo.nup, NUP);
    assert_eq!(documento.id_documento, ID_DOC);
    assert_eq!(
        trilha,
        [
            get(&url_anterior),
            get(&oferta),
            get(&absoluta(&src_da_arvore_do_documento(ID, ID_DOC))),
            get(&url_conteudo(ID_DOC)),
        ]
    );
    assert!(amb.indice.documentos().contains(&linha(DOC, ID, ID_DOC)));
}

#[test]
fn arvore_documental_desmentida_ignora_o_trabalho_do_processo_anterior() {
    let amb = ambiente();
    let inst = instalacao();
    let id_anterior = "99";
    let nup_anterior = "00001.000099/2026-01";
    let geracao = geracao();
    let alvo = crate::documento_mover::alvo_documental(id_anterior, ID_DOC);
    let chave_documental = chave(&geracao, AcaoDoSei::ProcedimentoVisualizar, &alvo);
    let url_anterior = absoluta(&src_da_arvore_do_documento(id_anterior, ID_DOC));
    amb.indice
        .registrar_processo(&inst, nup_anterior, id_anterior);
    amb.indice
        .registrar_documentos(&inst, id_anterior, &[(DOC, ID_DOC)]);
    assert!(
        amb.indice
            .guardar_link(&inst, chave_documental, &url_anterior)
    );
    assert!(amb.indice.guardar_link(
        &inst,
        chave(&geracao, AcaoDoSei::ProcedimentoTrabalhar, id_anterior),
        &absoluta(&trabalhar_controle(id_anterior)),
    ));
    let oferta = guardar_oferta(&amb, ID);
    let (resultado, trilha) = rodar_doc(
        &amb,
        DOC,
        None,
        vec![
            ok(arvore(&[no_processo(0, id_anterior, nup_anterior)])),
            ok(tela_do_documento(ID_DOC)),
            ok(arvore_dos_dois()),
            ok(conteudo(DOC)),
        ],
    );

    let documento = resultado.unwrap();
    assert_eq!(documento.requisicoes, 4);
    assert_eq!(documento.processo.nup, NUP);
    assert_eq!(documento.id_documento, ID_DOC);
    assert_eq!(
        trilha,
        [
            get(&url_anterior),
            get(&oferta),
            get(&absoluta(&src_da_arvore_do_documento(ID, ID_DOC))),
            get(&url_conteudo(ID_DOC)),
        ]
    );
    assert!(amb.indice.link(&inst, chave_documental).is_none());
    assert!(amb.indice.documentos().contains(&linha(DOC, ID, ID_DOC)));
}
