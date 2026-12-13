use super::*;
use std::io::Cursor;

#[test]
fn rejeita_interno_e_executa_reuniao_fora_da_bancada() {
    struct Mock {
        estado: &'static str,
        posts: usize,
        controle_html: String,
        lista_recebida: String,
        lista_retornada: String,
    }
    impl EnvioDoControle for Mock {
        type Corpo = Cursor<Vec<u8>>;
        fn get(
            &mut self,
            url: &str,
            _: &str,
        ) -> Result<crate::transporte::RespostaWeb<Self::Corpo>, crate::transporte::FalhaTransporte>
        {
            let html = if url.contains("acao=procedimento_controlar") {
                self.controle_html.clone()
            } else if url.contains("acao=bloco_reuniao_listar") {
                if self.estado == "Recebido" {
                    self.lista_recebida.clone()
                } else {
                    self.lista_retornada.clone()
                }
            } else if url.contains("acao=rel_bloco_protocolo_listar") {
                "<table id='tblProtocolosBlocos'><caption>Lista (1 registros):</caption>\
                 <tr><th></th><th>Processo</th><th>Documento</th><th>Anotações</th></tr>\
                 <tr><td><input type='checkbox'></td><td>00001.000001/2026-01</td><td></td><td></td></tr></table>"
                    .to_owned()
            } else {
                panic!("GET inesperado: {url}");
            };
            Ok(crate::transporte::RespostaWeb {
                status_code: 200,
                mime: "text/html; charset=utf-8".into(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(html.into_bytes()),
            })
        }
        fn post(
            &mut self,
            sub: crate::formulario_web::SubmissaoDerivada,
            _: &str,
        ) -> Result<
            crate::formulario_web::RespostaDoPost<Self::Corpo>,
            crate::transporte::FalhaTransporte,
        > {
            assert!(sub.url().contains("acao=bloco_retornar"));
            assert!(sub.url().contains("acao_origem=bloco_reuniao_listar"));
            self.posts += 1;
            self.estado = "Retornado";
            Ok(crate::formulario_web::RespostaDoPost {
                resposta: crate::transporte::RespostaWeb {
                    status_code: 302,
                    mime: "text/html; charset=utf-8".into(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(Vec::new()),
                },
                localizacao: Some(
                    sub.url()
                        .replace(
                            "acao_origem=bloco_reuniao_listar",
                            "acao_origem=bloco_retornar",
                        )
                        .replace("acao=bloco_retornar", "acao=bloco_reuniao_listar"),
                ),
            })
        }
    }

    let pasta = std::env::temp_dir().join(format!("ies-dev-reuniao-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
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
    let indice = IndiceLocal::em(pasta.join("indice.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut mock = Mock {
        estado: "Recebido",
        posts: 0,
        controle_html: format!(
            "<html><a id='lnkInfraUnidade'>RECEP</a>\
             <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
             <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
             <a href='controlador.php?acao=bloco_reuniao_listar&amp;{escopo}&amp;infra_hash={hash}'>Reunião</a></html>"
        ),
        lista_recebida: format!(
            "<html><a id='lnkInfraUnidade'>RECEP</a>\
             <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_reuniao_listar&amp;{escopo}&amp;infra_hash={hash}'>\
             <select name='selGrupoBloco'><option selected value=''>Todos</option></select>\
             <select name='selUnidadeGeradora'><option selected value=''>Todas</option></select>\
             <input type='checkbox' name='chkSinPrioridade'>\
             <input type='checkbox' name='chkSinRevisao'>\
             <input type='checkbox' name='chkSinComentario'>\
             <input type='checkbox' name='chkSinEstadoGerado' checked>\
             <input type='checkbox' name='chkSinEstadoDisponibilizado' checked>\
             <input type='checkbox' name='chkSinEstadoRecebido' checked>\
             <input type='checkbox' name='chkSinEstadoRetornado' checked>\
             <input type='checkbox' name='chkSinEstadoConcluido'>\
             <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
             <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>\
             <input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value=''>\
             <script>function acaoRetornarBloco(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_retornar&acao_origem=bloco_reuniao_listar&{escopo}&infra_hash={hash}';document.getElementById('frmBlocoLista').submit();}}</script>\
             <table id='tblBlocos'><caption>Lista de Blocos (1 registros):</caption>\
             <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>\
             <tr><td><input type='checkbox' id='chkInfraItem0' value='77'></td>\
             <td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=77&amp;{escopo}&amp;infra_hash={hash}'>77</a></td>\
             <td>Recebido</td><td>Reunião</td><td>{acao}</td></tr></table></form></html>",
            acao = "<a onclick=\"acaoRetornarBloco('77');\">Devolver</a>"
        ),
        lista_retornada: format!(
            "<html><a id='lnkInfraUnidade'>RECEP</a>\
             <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_reuniao_listar&amp;{escopo}&amp;infra_hash={hash}'>\
             <div id='divInfraAreaTabela'><label>Nenhum registro encontrado.</label></div></form></html>"
        ),
    };
    let err = executar_via(
        &sessao,
        Some("RECEP"),
        TipoBloco::Interno,
        "77",
        false,
        &colheita,
        &mut mock,
    )
    .err()
    .expect("interno deve falhar");
    assert!(format!("{err:?}").contains("TipoDeBlocoInadequado"));
    let previa = executar_via(
        &sessao,
        Some("RECEP"),
        TipoBloco::Reuniao,
        "77",
        false,
        &colheita,
        &mut mock,
    )
    .unwrap();
    assert_eq!(previa.bloco.tipo, TipoBloco::Reuniao);
    assert!(!previa.alterado);
    assert_eq!(mock.posts, 0);
    let conf = executar_via(
        &sessao,
        Some("RECEP"),
        TipoBloco::Reuniao,
        "77",
        true,
        &colheita,
        &mut mock,
    )
    .unwrap();
    assert_eq!(conf.bloco.tipo, TipoBloco::Reuniao);
    assert!(conf.alterado);
    assert_eq!(mock.posts, 1);
    std::fs::remove_dir_all(&pasta).unwrap();
}
