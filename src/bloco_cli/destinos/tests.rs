use super::*;

#[test]
fn escolha_exata_nao_aceita_unico_parcial_nem_ambiguo() {
    let itens = vec![("007".into(), "ABC - Área".into())];
    for termo in ["ABC", "área", "ABC - Área"] {
        assert_eq!(escolher(termo, &itens).unwrap().id, "007");
    }
    assert!(matches!(
        escolher("AB", &itens),
        Err(ErroDestino::DestinoNaoOferecido)
    ));
    let mut dois = itens;
    dois.push(("7".into(), "ABC - Outra".into()));
    assert!(matches!(
        escolher("ABC", &dois),
        Err(ErroDestino::DestinoAmbiguo)
    ));
}

#[test]
fn previa_preserva_rotulo_e_id_lexical() {
    let atuais = vec![UnidadeAtual {
        id: "007".into(),
        nome: "Anterior".into(),
    }];
    for (id, ja, nome) in [("007", true, "Anterior"), ("7", false, "Novo")] {
        let previa = projetar_destino(
            "10",
            TipoBloco::Assinatura,
            "ORIGEM".into(),
            atuais.clone(),
            UnidadeAtual {
                id: id.into(),
                nome: "Novo".into(),
            },
        );
        let destino = previa.destino.as_ref().unwrap();
        assert_eq!(destino.id, id);
        assert_eq!(destino.nome, nome);
        assert_eq!(previa.ja_associada, Some(ja));
        assert_eq!(previa.mudaria, !ja);
        assert!(!previa.alterado);
        assert_eq!(previa.atuais.as_ref(), Some(&atuais));
    }
}

#[test]
fn recusa_destino_para_bloco_interno_e_descricao_invalida() {
    use std::io::Cursor;

    struct SemRede;
    impl EnvioDoControle for SemRede {
        type Corpo = Cursor<Vec<u8>>;
        fn get(
            &mut self,
            _: &str,
            _: &str,
        ) -> Result<crate::transporte::RespostaWeb<Self::Corpo>, FalhaTransporte> {
            panic!("não deve consultar rede em erro de entrada");
        }
        fn post(
            &mut self,
            _: crate::formulario_web::SubmissaoDerivada,
            _: &str,
        ) -> Result<crate::formulario_web::RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            panic!("não deve enviar POST em erro de entrada");
        }
    }
    let pasta = std::env::temp_dir().join(format!("ies-dest-err-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let hash = "a".repeat(64);
    let origem = "https://sei.exemplo.gov.br/sei";
    for (n, c) in [
        ("origem", origem.to_owned()),
        ("cookie", "PHPSESSID=X".into()),
        (
            "ctrl",
            format!("{origem}/controlador.php?acao=procedimento_controlar&infra_hash={hash}"),
        ),
    ] {
        let p = pasta.join(n);
        std::fs::write(&p, c).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
    let sessao = ReferenciasDaSessao::ler(
        &pasta.join("ctrl"),
        &pasta.join("origem"),
        &pasta.join("cookie"),
    )
    .unwrap();
    let indice = IndiceLocal::em(pasta.join("indice.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let err = executar_via(
        Abertura::nova(&sessao, &colheita, &mut SemRede),
        None,
        TipoBloco::Interno,
        "62",
        Some("GAB"),
        None,
        false,
    );
    assert!(matches!(
        err,
        Err(ErroDestino::DestinoNaoSuportadoParaInterno)
    ));
    for ruim in ["", "   \n ", "a\0b", &"x".repeat(4001)] {
        let err = executar_via(
            Abertura::nova(&sessao, &colheita, &mut SemRede),
            None,
            TipoBloco::Interno,
            "62",
            None,
            Some(ruim),
            false,
        );
        assert!(matches!(err, Err(ErroDestino::DescricaoInvalida)));
    }
    std::fs::remove_dir_all(&pasta).unwrap();
}

#[test]
fn fluxo_real_altera_descricao_interno_sem_ajax_e_reuniao_com_destino() {
    use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
    use crate::transporte::RespostaWeb;
    use std::collections::VecDeque;
    use std::io::Cursor;

    enum Passo {
        Get(&'static str, String),
        Post(&'static str, i32, Option<String>),
    }
    struct Mock {
        passos: VecDeque<Passo>,
    }
    impl EnvioDoControle for Mock {
        type Corpo = Cursor<Vec<u8>>;
        fn get(&mut self, url: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
            let Some(Passo::Get(esperado, body)) = self.passos.pop_front() else {
                panic!("GET inesperado: {url}");
            };
            assert!(url.contains(esperado), "esperado {esperado} em {url}");
            Ok(RespostaWeb {
                status_code: 200,
                mime: "text/html; charset=utf-8".into(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(body.into_bytes()),
            })
        }
        fn post(
            &mut self,
            sub: SubmissaoDerivada,
            _: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            let Some(Passo::Post(esperado, status_code, loc)) = self.passos.pop_front() else {
                panic!("POST inesperado: {}", sub.url());
            };
            assert!(
                sub.url().contains(esperado),
                "esperado {esperado} em {}",
                sub.url()
            );
            Ok(RespostaDoPost {
                resposta: RespostaWeb {
                    status_code,
                    mime: "text/html; charset=utf-8".into(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(Vec::new()),
                },
                localizacao: loc,
            })
        }
    }

    let pasta = std::env::temp_dir().join(format!("ies-dest-ok-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pasta, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let hash = "a".repeat(64);
    let escopo = "infra_sistema=100000100&infra_unidade_atual=110000001";
    let origem = "https://sei.exemplo.gov.br/sei";
    for (n, c) in [
        ("origem", origem.to_owned()),
        ("cookie", "PHPSESSID=X".into()),
        (
            "ctrl",
            format!(
                "{origem}/controlador.php?acao=procedimento_controlar&{escopo}&infra_hash={hash}"
            ),
        ),
    ] {
        let p = pasta.join(n);
        std::fs::write(&p, c).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
    let sessao = ReferenciasDaSessao::ler(
        &pasta.join("ctrl"),
        &pasta.join("origem"),
        &pasta.join("cookie"),
    )
    .unwrap();
    let indice = IndiceLocal::em(pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &sessao);

    let controle_html = format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         <a href='controlador.php?acao=bloco_interno_listar&amp;{escopo}&amp;infra_hash={hash}'>Internos</a></body></html>"
    );
    let lista_html = format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>\
         <form id='frmBlocoLista' action='controlador.php?acao=bloco_interno_listar&amp;{escopo}&amp;infra_hash={hash}'><table id='tblBlocos'><caption>Lista de Blocos (1 registros - 1 a 1):</caption>\
         <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
         <tr><td><a href='controlador.php?acao=bloco_interno_alterar&amp;id_bloco=62&amp;{escopo}&amp;infra_hash={hash}'>Alterar</a></td>\
         <td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=62&amp;{escopo}&amp;infra_hash={hash}'>62</a></td><td>Gerado</td><td>Antiga</td></tr>\
         </table></form></body></html>"
    );
    let form_html = |desc: &str| {
        format!(
            "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao=bloco_interno_alterar&amp;acao_origem=bloco_interno_alterar&amp;{escopo}&amp;infra_hash={hash}'>\
             <input type='hidden' name='hdnIdBloco' value='62'>\
             <input type='text' id='txtUnidade' name='txtUnidade'>\
             <input type='hidden' id='hdnIdUnidade' name='hdnIdUnidade' value=''>\
             <textarea name='txaDescricao'>\n{desc}</textarea>\
             <select name='selGrupoBloco'><option value='null' selected>Nenhum</option></select>\
             <input type='hidden' name='hdnUnidades' value=''>\
             <select id='selUnidades' name='selUnidades'></select>\
             <button type='submit' name='sbmAlterarBloco' value='Salvar'>Salvar</button></form></body></html>"
        )
    };
    let det_html = "<html><body><div id='divInfraAreaTabela'><label>Nenhum registro encontrado.</label></div></body></html>".to_owned();
    let mut mock = Mock {
        passos: VecDeque::from([
            Passo::Get("acao=procedimento_controlar", controle_html),
            Passo::Get("acao=bloco_interno_listar", lista_html.clone()),
            Passo::Get("acao=bloco_interno_alterar", form_html("Antiga")),
            Passo::Get("acao=rel_bloco_protocolo_listar", det_html.clone()),
            Passo::Post(
                "acao=bloco_interno_alterar",
                302,
                Some(format!(
                    "controlador.php?acao=bloco_interno_listar&acao_origem=bloco_interno_alterar&{escopo}&infra_hash={hash}"
                )),
            ),
            Passo::Get("acao=bloco_interno_listar", lista_html),
            Passo::Get("acao=bloco_interno_alterar", form_html("Nova pauta")),
            Passo::Get("acao=rel_bloco_protocolo_listar", det_html),
        ]),
    };
    let saida = executar_via(
        Abertura::nova(&sessao, &colheita, &mut mock),
        Some("TESTE"),
        TipoBloco::Interno,
        "62",
        None,
        Some("Nova pauta"),
        true,
    )
    .unwrap();
    assert!(saida.alterado);
    assert!(saida.mudaria);
    assert_eq!(saida.descricao_anterior.as_deref(), Some("Antiga"));
    assert_eq!(saida.descricao.as_deref(), Some("Nova pauta"));
    assert!(mock.passos.is_empty());
    std::fs::remove_dir_all(&pasta).unwrap();
}
