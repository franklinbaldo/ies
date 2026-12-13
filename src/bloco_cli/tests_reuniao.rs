use super::abertura::Abertura;
use super::*;
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::indice_local::IndiceLocal;
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::collections::VecDeque;
use std::fs;
use std::io::Cursor;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ORIGEM_TREINO: &str = "https://sei.treinamento.unb.br/sei";
const UNIDADE: &str = "TESTE";
const BLOCO: &str = "85";

struct SessaoTreino {
    pasta: PathBuf,
    sessao: ReferenciasDaSessao,
}

impl SessaoTreino {
    fn nova() -> Self {
        let pasta = std::env::temp_dir().join(format!(
            "ies-bloco-reuniao-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&pasta).unwrap();
        fs::set_permissions(&pasta, fs::Permissions::from_mode(0o700)).unwrap();
        let escrever = |nome: &str, txt: &str| {
            let p = pasta.join(nome);
            fs::write(&p, txt).unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
            p
        };
        let u = escrever(
            "url",
            &format!(
                "{ORIGEM_TREINO}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
            ),
        );
        let o = escrever("origem", ORIGEM_TREINO);
        let c = escrever("cookie", "PHPSESSID=SINTETICO");
        Self {
            pasta,
            sessao: ReferenciasDaSessao::ler(&u, &o, &c).unwrap(),
        }
    }
}

impl Drop for SessaoTreino {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.pasta);
    }
}

struct MockReuniao {
    gets: VecDeque<(String, String)>,
    posts: VecDeque<(String, String, String)>,
}

impl EnvioDoControle for MockReuniao {
    type Corpo = Cursor<Vec<u8>>;

    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        let (esperada, html) = self.gets.pop_front().expect("GET inesperado");
        assert_eq!(url, esperada);
        Ok(RespostaWeb {
            status_code: 200,
            mime: "text/html; charset=utf-8".into(),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(html.into_bytes()),
        })
    }

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        let (esperada, loc, corpo_esperado) = self.posts.pop_front().expect("POST inesperado");
        assert_eq!(submissao.url(), esperada);
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        assert!(
            corpo.contains(&corpo_esperado),
            "corpo sem '{corpo_esperado}': {corpo}"
        );
        Ok(RespostaDoPost {
            localizacao: Some(loc),
            resposta: RespostaWeb {
                status_code: 302,
                mime: "text/html; charset=utf-8".into(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(Vec::new()),
            },
        })
    }
}

fn html_controle() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a><input id='hdnTipoVisualizacao' value='R'>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         <a href='controlador.php?acao=bloco_reuniao_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>Blocos de Reunião</a>\
         </body></html>"
    )
}

fn html_lista(estado: &str, acoes: &str) -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a>\
         <script>function acaoDisponibilizar(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_disponibilizar&acao_origem=bloco_reuniao_listar&infra_hash={HASH}';document.getElementById('frmBlocoLista').submit();}}\
         function acaoCancelarDisponibilizacao(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_cancelar_disponibilizacao&acao_origem=bloco_reuniao_listar&infra_hash={HASH}';document.getElementById('frmBlocoLista').submit();}}\
         function acaoRetornarBloco(id){{document.getElementById('hdnInfraItemId').value=id;document.getElementById('frmBlocoLista').action='controlador.php?acao=bloco_retornar&acao_origem=bloco_reuniao_listar&infra_hash={HASH}';document.getElementById('frmBlocoLista').submit();}}</script>\
         <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_reuniao_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnInfraItemId' value=''>\
         <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
         <select name='selGrupoBloco'><option value='' selected>Todos</option></select>\
         <select name='selUnidadeGeradora'><option value='' selected>Todas</option></select>\
         <input type='text' name='txtPalavrasPesquisaBloco' value=''>\
         <input type='hidden' name='hdnMeusBlocos' value='T'>\
         <input type='checkbox' name='chkSinPrioridade'>\
         <input type='checkbox' name='chkSinRevisao'>\
         <input type='checkbox' name='chkSinComentario'>\
         <input type='checkbox' name='chkSinEstadoGerado' checked>\
         <input type='checkbox' name='chkSinEstadoDisponibilizado' checked>\
         <input type='checkbox' name='chkSinEstadoRecebido' checked>\
         <input type='checkbox' name='chkSinEstadoRetornado' checked>\
         <input type='checkbox' name='chkSinEstadoConcluido'>\
         <table id='tblBlocos'><caption>Lista de Blocos (1 registro):</caption>\
         <tr><th>Número</th><th>Estado</th><th>Descrição</th><th>Ações</th></tr>\
         <tr><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={BLOCO}&amp;infra_hash={HASH}'>{BLOCO}</a></td>\
         <td>{estado}</td><td>Reunião</td><td>{acoes}</td></tr>\
         </table></form></body></html>"
    )
}

fn html_lista_vazia() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a>\
         <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_reuniao_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnInfraItemId' value=''>\
         <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
         <select name='selGrupoBloco'><option value='' selected>Todos</option></select>\
         <select name='selUnidadeGeradora'><option value='' selected>Todas</option></select>\
         <input type='text' name='txtPalavrasPesquisaBloco' value=''>\
         <input type='hidden' name='hdnMeusBlocos' value='T'>\
         <input type='checkbox' name='chkSinPrioridade'>\
         <input type='checkbox' name='chkSinRevisao'>\
         <input type='checkbox' name='chkSinComentario'>\
         <input type='checkbox' name='chkSinEstadoGerado' checked>\
         <input type='checkbox' name='chkSinEstadoDisponibilizado' checked>\
         <input type='checkbox' name='chkSinEstadoRecebido' checked>\
         <input type='checkbox' name='chkSinEstadoRetornado' checked>\
         <input type='checkbox' name='chkSinEstadoConcluido'>\
         <div id='divInfraAreaTabela'><label>Nenhum registro encontrado.</label></div></form></body></html>"
    )
}

fn html_cadastro() -> String {
    format!(
        "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao=bloco_reuniao_alterar&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnIdBloco' value='{BLOCO}'>\
         <textarea name='txaDescricao'>Reunião</textarea>\
         <select name='selGrupoBloco'><option value='null' selected>Nenhum</option></select>\
         <input type='text' id='txtUnidade' name='txtUnidade'>\
         <input type='hidden' id='hdnIdUnidade' name='hdnIdUnidade'>\
         <select name='selUnidades'><option value='110000002'>DESTINO</option></select>\
         </form></body></html>"
    )
}

fn html_detalhe() -> String {
    "<html><body><table id='tblProtocolosBlocos'><caption>Lista de Processos/Documentos (1 registro):</caption>\
     <tr><th></th><th>Processo</th><th>Anotações</th></tr>\
     <tr><td><input type='checkbox'></td><td>043628/2026-47</td><td></td></tr>\
     </table></body></html>"
        .into()
}

#[test]
fn disponibilizar_cancelar_e_devolver_aceitam_reuniao_e_recusam_interno() {
    let st = SessaoTreino::nova();
    let indice = IndiceLocal::em(st.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &st.sessao);

    let url_lista = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=bloco_reuniao_listar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let url_alterar = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=bloco_reuniao_alterar&id_bloco={BLOCO}&infra_hash={HASH}"
    );
    let url_detalhe = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=rel_bloco_protocolo_listar&id_bloco={BLOCO}&infra_hash={HASH}"
    );
    let link_alt = format!(
        "<a href='controlador.php?acao=bloco_reuniao_alterar&amp;id_bloco={BLOCO}&amp;infra_hash={HASH}'>Alterar</a>"
    );
    let link_disp = format!(
        "<a onclick=\"acaoDisponibilizar('{BLOCO}');\" href='controlador.php?acao=bloco_disponibilizar&amp;acao_origem=bloco_reuniao_listar&amp;infra_hash={HASH}'>Disponibilizar</a>"
    );
    let link_canc = format!(
        "<a onclick=\"acaoCancelarDisponibilizacao('{BLOCO}');\" href='controlador.php?acao=bloco_cancelar_disponibilizacao&amp;acao_origem=bloco_reuniao_listar&amp;infra_hash={HASH}'>Cancelar</a>"
    );
    let link_dev = format!("<a onclick=\"acaoRetornarBloco('{BLOCO}');\" href='#'>Devolver</a>");

    // 1. Rejeita TipoBloco::Interno em todas as três operações
    let mut mock_vazio = MockReuniao {
        gets: VecDeque::new(),
        posts: VecDeque::new(),
    };
    assert!(
        disponibilizar::executar_via(
            &st.sessao,
            &colheita,
            Some(UNIDADE),
            TipoBloco::Interno,
            85,
            false,
            &mut mock_vazio
        )
        .is_err()
    );
    assert!(
        cancelar_disponibilizacao::executar_via(
            Abertura::nova(&st.sessao, &colheita, &mut mock_vazio),
            Some(UNIDADE),
            TipoBloco::Interno,
            BLOCO,
            false
        )
        .is_err()
    );
    assert!(
        devolver::executar_via(
            &st.sessao,
            Some(UNIDADE),
            TipoBloco::Interno,
            BLOCO,
            false,
            &colheita,
            &mut mock_vazio
        )
        .is_err()
    );

    // 2. Disponibilizar reunião (prévia + confirmação)
    let mut mock_disp = MockReuniao {
        gets: VecDeque::from([
            (st.sessao.url_do_controle().to_owned(), html_controle()),
            (
                url_lista.clone(),
                html_lista("Gerado", &format!("{link_alt}{link_disp}")),
            ),
            (url_alterar.clone(), html_cadastro()),
            (url_detalhe.clone(), html_detalhe()),
            (url_lista.clone(), html_lista("Disponibilizado", &link_canc)),
            (url_detalhe.clone(), html_detalhe()),
        ]),
        posts: VecDeque::from([(
            format!(
                "{ORIGEM_TREINO}/controlador.php?acao=bloco_disponibilizar&acao_origem=bloco_reuniao_listar&infra_hash={HASH}"
            ),
            format!(
                "controlador.php?acao=bloco_reuniao_listar&acao_origem=bloco_disponibilizar&infra_hash={HASH}"
            ),
            format!("hdnInfraItemId={BLOCO}"),
        )]),
    };
    disponibilizar::executar_via(
        &st.sessao,
        &colheita,
        Some(UNIDADE),
        TipoBloco::Reuniao,
        85,
        true,
        &mut mock_disp,
    )
    .unwrap();
    assert!(mock_disp.gets.is_empty() && mock_disp.posts.is_empty());

    // 3. Cancelar disponibilização reunião (confirmação)
    let mut mock_canc = MockReuniao {
        gets: VecDeque::from([
            (url_lista.clone(), html_lista("Disponibilizado", &link_canc)),
            (url_detalhe.clone(), html_detalhe()),
            (
                url_lista.clone(),
                html_lista("Gerado", &format!("{link_alt}{link_disp}")),
            ),
            (url_alterar, html_cadastro()),
            (url_detalhe.clone(), html_detalhe()),
        ]),
        posts: VecDeque::from([(
            format!(
                "{ORIGEM_TREINO}/controlador.php?acao=bloco_cancelar_disponibilizacao&acao_origem=bloco_reuniao_listar&infra_hash={HASH}"
            ),
            format!(
                "controlador.php?acao=bloco_reuniao_listar&acao_origem=bloco_cancelar_disponibilizacao&infra_hash={HASH}"
            ),
            format!("hdnInfraItemId={BLOCO}"),
        )]),
    };
    cancelar_disponibilizacao::executar_via(
        Abertura::nova(&st.sessao, &colheita, &mut mock_canc),
        Some(UNIDADE),
        TipoBloco::Reuniao,
        BLOCO,
        true,
    )
    .unwrap();
    assert!(mock_canc.gets.is_empty() && mock_canc.posts.is_empty());

    // 4. Devolver reunião (confirmação)
    let mut mock_dev = MockReuniao {
        gets: VecDeque::from([
            (url_lista.clone(), html_lista("Recebido", &link_dev)),
            (url_detalhe, html_detalhe()),
            (url_lista, html_lista_vazia()),
        ]),
        posts: VecDeque::from([(
            format!(
                "{ORIGEM_TREINO}/controlador.php?acao=bloco_retornar&acao_origem=bloco_reuniao_listar&infra_hash={HASH}"
            ),
            format!(
                "controlador.php?acao=bloco_reuniao_listar&acao_origem=bloco_retornar&infra_hash={HASH}"
            ),
            format!("hdnInfraItemId={BLOCO}"),
        )]),
    };
    devolver::executar_via(
        &st.sessao,
        Some(UNIDADE),
        TipoBloco::Reuniao,
        BLOCO,
        true,
        &colheita,
        &mut mock_dev,
    )
    .unwrap();
    assert!(mock_dev.gets.is_empty() && mock_dev.posts.is_empty());
}
