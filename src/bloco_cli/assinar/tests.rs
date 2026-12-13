use super::super::*;
use super::executar_via;
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::sessao_login::Credenciais;
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::collections::VecDeque;
use std::fs;
use std::io::Cursor;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ORIGEM_TREINO: &str = "https://sei.treinamento.unb.br/sei";
const UNIDADE: &str = "TESTE";
const ASSINANTE: &str = "Usuário Teste";
const CARGO: &str = "Presidente";
const BLOCO: &str = "83";

struct SessaoTeste {
    pasta: PathBuf,
    sessao: ReferenciasDaSessao,
    credenciais: Credenciais,
}

impl SessaoTeste {
    fn nova() -> Self {
        let pasta = std::env::temp_dir().join(format!(
            "ies-bloco-assinar-{}-{}",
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
        let cred_p = escrever("cred", "usuario=teste\nsenha=segredo\norgao=ORGAO\n");
        let sessao = ReferenciasDaSessao::ler(&u, &o, &c).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM_TREINO).unwrap();
        let credenciais = Credenciais::ler(&cred_p, &instalacao).unwrap();
        Self {
            pasta,
            sessao,
            credenciais,
        }
    }
}

impl Drop for SessaoTeste {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.pasta);
    }
}

struct TransporteMock {
    gets: VecDeque<(String, String)>,
    posts: VecDeque<(String, String, Vec<String>)>,
}

impl EnvioDoControle for TransporteMock {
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
        let (esperada, html, substrings) = self.posts.pop_front().expect("POST inesperado");
        assert_eq!(submissao.url(), esperada);
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        for s in substrings {
            assert!(corpo.contains(&s), "corpo sem '{s}': {corpo}");
        }
        Ok(RespostaDoPost {
            localizacao: None,
            resposta: RespostaWeb {
                status_code: 200,
                mime: "text/html; charset=utf-8".into(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(html.into_bytes()),
            },
        })
    }
}

fn html_controle() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a><input id='hdnTipoVisualizacao' value='R'>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         <a href='controlador.php?acao=bloco_assinatura_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>Blocos de Assinatura</a>\
         </body></html>"
    )
}

fn html_lista() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a>\
         <form id='frmBlocoLista' method='post' action='controlador.php?acao=bloco_assinatura_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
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
         <tr><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
         <tr><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={BLOCO}&amp;infra_hash={HASH}'>{BLOCO}</a></td><td>Gerado</td><td>Teste</td></tr>\
         </table></form></body></html>"
    )
}

fn html_detalhe(sigs: &[&[&str]]) -> String {
    let mut rows = String::new();
    let mut arr = String::new();
    let mut itens = Vec::new();
    for (i, doc_sigs) in sigs.iter().enumerate() {
        let id_doc = format!("{}", 1001 + i);
        let num_doc = format!("001253{}", 1 + i);
        itens.push(format!("{id_doc}-{BLOCO}"));
        let sig_divs: String = doc_sigs
            .iter()
            .map(|s| {
                format!(
                    "<div class='divItemCelula'><div class='divRotuloItemCelula'>{s}</div></div>"
                )
            })
            .collect();
        rows.push_str(&format!(
            "<tr><td><input type='checkbox' name='chkInfraItem{i}' value='{id_doc}-{BLOCO}'></td>\
             <td>{num_doc}</td>\
             <td><a href='controlador.php?acao=procedimento_trabalhar&amp;id_procedimento=500&amp;id_documento={id_doc}'>043628/2026-47</a></td>\
             <td>{sig_divs}</td><td></td><td>Despacho</td></tr>"
        ));
        arr.push_str(&format!(
            "arrLinkAssinatura[{i}]=\"controlador.php?acao=documento_assinar&acao_origem=bloco_navegar&acao_retorno=bloco_navegar&id_procedimento=500&id_documento={id_doc}&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}\";\n"
        ));
    }
    let hdn_itens = itens.join(",");
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE}</a>\
         <form id='frmRelBlocoProtocoloLista' method='post' action='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={BLOCO}&amp;infra_hash={HASH}'>\
         <button type='button' id='btnAssinar' onclick=\"acaoAssinaturaMultipla();\">Assinar</button>\
         <input type='text' name='txtPalavrasPesquisaRelBlocoProtocolo' value=''>\
         <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
         <input type='hidden' name='hdnInfraNroItens' value='{}'>\
         <input type='hidden' name='hdnInfraItemId' value=''>\
         <input type='hidden' name='hdnInfraItens' value='{hdn_itens}'>\
         <input type='hidden' name='hdnInfraItensHash' value='{HASH}'>\
         <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
         <input type='hidden' name='hdnInfraSelecoes' value='Infra'>\
         <input type='hidden' name='hdnInfraPaginaAtual' value='0'>\
         <input type='hidden' name='hdnInfraHashCriterios' value='c'>\
         <table id='tblProtocolosBlocos'><caption>Lista de Processos/Documentos ({} registros):</caption>\
         <tr><th></th><th>Documento</th><th>Processo</th><th>Assinaturas</th><th>Anotações</th><th>Tipo</th></tr>\
         {rows}</table></form>\
         <script>\n{arr}\
         function acaoAssinar(id){{\n\
           document.getElementById('frmRelBlocoProtocoloLista').action='controlador.php?acao=documento_assinar&acao_origem=rel_bloco_protocolo_listar&acao_retorno=rel_bloco_protocolo_listar&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}';\n\
         }}\n\
         function acaoAssinaturaMultipla(){{\n\
           document.getElementById('frmRelBlocoProtocoloLista').action='controlador.php?acao=documento_assinar&acao_origem=rel_bloco_protocolo_listar&acao_retorno=rel_bloco_protocolo_listar&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}';\n\
         }}\n\
         </script></body></html>",
        sigs.len(),
        sigs.len(),
    )
}

fn html_frm_assinaturas(ids: &str) -> String {
    format!(
        "<html><body><form id='frmAssinaturas' method='post' action='controlador.php?acao=documento_assinar&amp;acao_origem=documento_assinar&amp;id_bloco={BLOCO}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnInfraTipoPagina' value='2'>\
         <input type='hidden' name='hdnIdUsuario' value='9'>\
         <input type='hidden' name='hdnFormaAutenticacao' value=''>\
         <input type='hidden' name='hdnLinkRetorno' value=''>\
         <input type='hidden' name='hdnFlagAssinatura' value='1'>\
         <input type='hidden' name='hdnIdDocumentos' value='{ids}'>\
         <input type='hidden' name='hdnIdBlocos' value='{BLOCO}'>\
         <select name='selOrgao'><option value='0' selected>ORG</option></select>\
         <input type='text' name='txtUsuario' value='{ASSINANTE}'>\
         <select name='selCargoFuncao'><option value='null'>&nbsp;</option><option value='{CARGO}' selected>{CARGO}</option><option value='Assessor'>Assessor</option></select>\
         <input type='password' name='pwdSenha' value=''>\
         <button type='button' name='btnAssinar' onclick='assinarSenha();'>Assinar</button>\
         </form></body></html>"
    )
}

const RESP_FINALIZADA: &str = "<html><script>function inicializar(){\n//se realizou assinatura\nfinalizar();\n}</script></html>";

#[test]
fn previa_sem_post_e_assinatura_multipla_com_releitura() {
    let st = SessaoTeste::nova();
    let indice = IndiceLocal::em(st.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &st.sessao);

    let url_lista = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=bloco_assinatura_listar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let url_detalhe = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=rel_bloco_protocolo_listar&id_bloco={BLOCO}&infra_hash={HASH}"
    );
    let url_get_doc1 = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=documento_assinar&acao_origem=bloco_navegar&acao_retorno=bloco_navegar&id_procedimento=500&id_documento=1001&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let url_modal_post = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=documento_assinar&acao_origem=rel_bloco_protocolo_listar&acao_retorno=rel_bloco_protocolo_listar&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let url_assinar_post = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=documento_assinar&acao_origem=documento_assinar&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );

    // 1. Prévia: 0 POSTs, identifica 2 pendentes + 1 já assinado pela sessão
    let mut mock_previa = TransporteMock {
        gets: VecDeque::from([
            (st.sessao.url_do_controle().to_owned(), html_controle()),
            (url_lista.clone(), html_lista()),
            (
                url_detalhe.clone(),
                html_detalhe(&[&[], &[], &[&format!("{ASSINANTE} / Assessor")]]),
            ),
            (url_get_doc1.clone(), html_frm_assinaturas("1001")),
        ]),
        posts: VecDeque::new(),
    };
    let previa = executar_via(
        &st.sessao,
        &colheita,
        Some(UNIDADE),
        BLOCO,
        &[],
        Some(CARGO),
        false,
        None,
        &mut mock_previa,
    )
    .unwrap();
    assert!(!previa.confirmado && !previa.alterado && !previa.ja_assinado_pela_sessao);
    assert_eq!(previa.pendentes.len(), 2);
    assert_eq!(previa.ja_assinados.len(), 1);
    assert!(mock_previa.gets.is_empty());

    // 2. Confirmação múltipla (índice aquecido): abre modal multi, faz 1 POST mutador, relê detalhe
    let mut mock_conf = TransporteMock {
        gets: VecDeque::from([
            (url_lista.clone(), html_lista()),
            (
                url_detalhe.clone(),
                html_detalhe(&[&[], &[], &[&format!("{ASSINANTE} / Assessor")]]),
            ),
            (url_get_doc1, html_frm_assinaturas("1001")),
            (url_lista, html_lista()),
            (
                url_detalhe,
                html_detalhe(&[
                    &[&format!("{ASSINANTE} / {CARGO}")],
                    &[&format!("{ASSINANTE} / {CARGO}")],
                    &[&format!("{ASSINANTE} / Assessor")],
                ]),
            ),
        ]),
        posts: VecDeque::from([
            (
                url_modal_post,
                html_frm_assinaturas("1001,1002"),
                vec![format!(
                    "hdnInfraItensSelecionados=1001-{BLOCO}%2C1002-{BLOCO}"
                )],
            ),
            (
                url_assinar_post,
                RESP_FINALIZADA.into(),
                vec![
                    "hdnFormaAutenticacao=S".into(),
                    "hdnIdDocumentos=1001%2C1002".into(),
                    "pwdSenha=segredo".into(),
                ],
            ),
        ]),
    };
    let assinado = executar_via(
        &st.sessao,
        &colheita,
        Some(UNIDADE),
        BLOCO,
        &[],
        Some(CARGO),
        true,
        Some(&st.credenciais),
        &mut mock_conf,
    )
    .unwrap();
    assert!(assinado.confirmado && assinado.alterado);
    assert_eq!(assinado.assinaturas_depois.unwrap().len(), 2);
    assert!(mock_conf.gets.is_empty() && mock_conf.posts.is_empty());
}

#[test]
fn idempotente_quando_documento_ja_assinado_e_recusa_cargo_ausente() {
    let st = SessaoTeste::nova();
    let indice = IndiceLocal::em(st.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &st.sessao);
    let url_lista = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=bloco_assinatura_listar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );
    let url_detalhe = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=rel_bloco_protocolo_listar&id_bloco={BLOCO}&infra_hash={HASH}"
    );
    let url_get_doc1 = format!(
        "{ORIGEM_TREINO}/controlador.php?acao=documento_assinar&acao_origem=bloco_navegar&acao_retorno=bloco_navegar&id_procedimento=500&id_documento=1001&id_bloco={BLOCO}&id_bloco={BLOCO}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
    );

    let mut mock_idem = TransporteMock {
        gets: VecDeque::from([
            (st.sessao.url_do_controle().to_owned(), html_controle()),
            (url_lista.clone(), html_lista()),
            (
                url_detalhe.clone(),
                html_detalhe(&[&[&format!("{ASSINANTE} / {CARGO}")]]),
            ),
            (url_get_doc1.clone(), html_frm_assinaturas("1001")),
        ]),
        posts: VecDeque::new(),
    };
    let doc = crate::documento::NumeroDocumento::novo("0012531").unwrap();
    let r = executar_via(
        &st.sessao,
        &colheita,
        Some(UNIDADE),
        BLOCO,
        std::slice::from_ref(&doc),
        Some(CARGO),
        true,
        Some(&st.credenciais),
        &mut mock_idem,
    )
    .unwrap();
    assert!(r.ja_assinado_pela_sessao && !r.alterado);

    let mut mock_cargo = TransporteMock {
        gets: VecDeque::from([
            (url_lista, html_lista()),
            (url_detalhe, html_detalhe(&[&[]])),
            (url_get_doc1, html_frm_assinaturas("1001")),
        ]),
        posts: VecDeque::new(),
    };
    let err = executar_via(
        &st.sessao,
        &colheita,
        Some(UNIDADE),
        BLOCO,
        &[doc],
        Some("Cargo Inexistente"),
        false,
        None,
        &mut mock_cargo,
    )
    .unwrap_err();
    assert!(err.to_string().contains("CargoNaoOferecidoPelaTela"));
}
