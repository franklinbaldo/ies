use super::*;
use std::io::Cursor;

#[test]
fn rejeita_interno_e_cancela_reuniao_fora_da_bancada() {
    struct Mock {
        estado: &'static str,
        posts: usize,
        escopo: &'static str,
        hash: String,
    }
    impl EnvioDoControle for Mock {
        type Corpo = Cursor<Vec<u8>>;
        fn get(
            &mut self,
            url: &str,
            _: &str,
        ) -> Result<crate::transporte::RespostaWeb<Self::Corpo>, crate::transporte::FalhaTransporte>
        {
            let (e, h) = (self.escopo, &self.hash);
            let html = if url.contains("acao=procedimento_controlar") {
                format!(
                    "<html><a id='lnkInfraUnidade'>GERA</a>\
                     <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
                     <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
                     <a href='controlador.php?acao=bloco_reuniao_listar&amp;{e}&amp;infra_hash={h}'>Reunião</a></html>"
                )
            } else if url.contains("acao=bloco_reuniao_listar") {
                let acao = if self.estado == "Disponibilizado" {
                    "<a onclick=\"acaoCancelarDisponibilizacao('77');\">Cancelar</a>"
                } else {
                    "<a onclick=\"acaoDisponibilizar('77');\">Disponibilizar</a>"
                };
                format!(
                    "<html><a id='lnkInfraUnidade'>GERA</a>\
                     <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_reuniao_listar&amp;{e}&amp;infra_hash={h}'>\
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
                     <script>\
                     function acaoCancelarDisponibilizacao(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_cancelar_disponibilizacao&acao_origem=bloco_reuniao_listar&{e}&infra_hash={h}';document.getElementById('frmBlocoLista').submit();}}\
                     function acaoDisponibilizar(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_disponibilizar&acao_origem=bloco_reuniao_listar&{e}&infra_hash={h}';document.getElementById('frmBlocoLista').submit();}}\
                     </script>\
                     <table id='tblBlocos'><caption>Lista (1 registros):</caption>\
                     <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>\
                     <tr><td><input type='checkbox' id='chkInfraItem0' value='77'></td>\
                     <td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=77&amp;{e}&amp;infra_hash={h}'>77</a></td>\
                     <td>{st}</td><td>Reunião</td><td>\
                     <a href='controlador.php?acao=bloco_reuniao_alterar&amp;id_bloco=77&amp;{e}&amp;infra_hash={h}'>Alterar</a> {acao}\
                     </td></tr></table></form></html>",
                    st = self.estado
                )
            } else if url.contains("acao=bloco_reuniao_alterar") {
                format!(
                    "<html><a id='lnkInfraUnidade'>GERA</a>\
                     <form id='frmBlocoCadastro' method='post' action='controlador.php?acao=bloco_reuniao_alterar&amp;{e}&amp;infra_hash={h}'>\
                     <input type='hidden' name='hdnIdBloco' value='77'>\
                     <input type='text' id='txtUnidade' name='txtUnidade'>\
                     <input type='hidden' id='hdnIdUnidade' name='hdnIdUnidade' value=''>\
                     <textarea name='txaDescricao'>\nReunião</textarea>\
                     <select name='selGrupoBloco'><option value='null' selected>Nenhum</option></select>\
                     <input type='hidden' name='hdnUnidades' value='2±DEST'>\
                     <select id='selUnidades' name='selUnidades'><option value='2'>DEST</option></select></form></html>"
                )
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
            assert!(sub.url().contains("acao=bloco_cancelar_disponibilizacao"));
            assert!(sub.url().contains("acao_origem=bloco_reuniao_listar"));
            self.posts += 1;
            self.estado = "Gerado";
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
                            "acao_origem=bloco_cancelar_disponibilizacao",
                        )
                        .replace(
                            "acao=bloco_cancelar_disponibilizacao",
                            "acao=bloco_reuniao_listar",
                        ),
                ),
            })
        }
    }

    let pasta = std::env::temp_dir().join(format!("ies-canc-reuniao-{}", std::process::id()));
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
    let indice = crate::indice_local::IndiceLocal::em(pasta.join("indice.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut mock = Mock {
        estado: "Disponibilizado",
        posts: 0,
        escopo,
        hash,
    };
    assert!(
        executar_via(
            Abertura::nova(&sessao, &colheita, &mut mock),
            Some("GERA"),
            TipoBloco::Interno,
            "77",
            false,
        )
        .is_err()
    );
    let previa = executar_via(
        Abertura::nova(&sessao, &colheita, &mut mock),
        Some("GERA"),
        TipoBloco::Reuniao,
        "77",
        false,
    )
    .unwrap();
    assert_eq!(previa.tipo, TipoBloco::Reuniao);
    assert!(!previa.cancelado);
    assert_eq!(mock.posts, 0);
    let conf = executar_via(
        Abertura::nova(&sessao, &colheita, &mut mock),
        Some("GERA"),
        TipoBloco::Reuniao,
        "77",
        true,
    )
    .unwrap();
    assert_eq!(conf.tipo, TipoBloco::Reuniao);
    assert!(conf.cancelado);
    assert_eq!(mock.posts, 1);
    std::fs::remove_dir_all(&pasta).unwrap();
}
