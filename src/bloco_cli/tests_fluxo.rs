use super::*;
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::transporte::RespostaWeb;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "tests_paginacao.rs"]
mod tests_paginacao;
#[path = "tests_reuso.rs"]
mod tests_reuso;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ORIGEM: &str = "https://sei.exemplo.gov.br/sei";
struct Arquivos {
    pasta: PathBuf,
    sessao: ReferenciasDaSessao,
}
impl Arquivos {
    fn criar() -> Self {
        Self::criar_com_escopo("")
    }

    fn criar_com_escopo(escopo: &str) -> Self {
        static SEQUENCIA: AtomicU64 = AtomicU64::new(0);
        let pasta = std::env::temp_dir().join(format!(
            "ies-bloco-teste-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            SEQUENCIA.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&pasta).unwrap();
        let arquivos = [
            (
                "controle",
                format!(
                    "{ORIGEM}/controlador.php?acao=procedimento_controlar{escopo}&infra_hash={HASH}"
                ),
            ),
            ("origem", ORIGEM.to_owned()),
            ("cookie", "PHPSESSID=SINTETICO".to_owned()),
        ];
        for (nome, texto) in arquivos {
            let caminho = pasta.join(nome);
            std::fs::write(&caminho, texto).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o600)).unwrap();
            }
        }
        let sessao = ReferenciasDaSessao::ler(
            &pasta.join("controle"),
            &pasta.join("origem"),
            &pasta.join("cookie"),
        )
        .unwrap();
        Self { pasta, sessao }
    }
}
impl Drop for Arquivos {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.pasta).unwrap();
    }
}
struct EnvioFalso {
    telas: VecDeque<(String, String)>,
    urls: Vec<String>,
    aceite: Option<(i32, Option<String>)>,
    posts: usize,
}
impl EnvioDoControle for EnvioFalso {
    type Corpo = Cursor<Vec<u8>>;
    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let (status_code, localizacao) = self.aceite.take().expect("POST não previsto ou repetido");
        let com_controle = self.urls[0].contains("acao=procedimento_controlar");
        assert_eq!(
            self.urls.len(),
            2 + usize::from(com_controle),
            "POST antes da prévia completa"
        );
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        assert_eq!(
            submissao.url(),
            format!("{ORIGEM}/controlador.php?acao=bloco_assinatura_cadastrar&infra_hash={HASH}")
        );
        assert_eq!(
            submissao.corpo(),
            b"txtDescricao=Treinamento&selGrupoBloco=null&sbmCadastrarBloco=Salvar"
        );
        self.posts += 1;
        Ok(RespostaDoPost {
            resposta: RespostaWeb {
                status_code,
                mime: "text/html; charset=utf-8".to_owned(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(Vec::new()),
            },
            localizacao,
        })
    }
    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        let (esperada, html) = self.telas.pop_front().expect("GET não previsto");
        assert_eq!(url, esperada);
        self.urls.push(url.to_owned());
        Ok(RespostaWeb {
            status_code: 200,
            mime: "text/html; charset=utf-8".to_owned(),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(html.into_bytes()),
        })
    }
}
fn envio(detalhe: bool) -> EnvioFalso {
    let controle = format!(
        "<html><a id='lnkInfraUnidade'>PPI</a><input id='hdnTipoVisualizacao' value='R'>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
         <a href='controlador.php?acao=bloco_assinatura_listar&amp;infra_hash={HASH}'>Blocos</a></html>"
    );
    let lista = format!(
        "<form id='frmBlocoLista'>\
        <select name='selGrupoBloco'><option selected value=''>Todos</option></select>\
        <select name='selUnidadeGeradora'><option selected value=''>Todas</option></select>\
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
        <table id='tblBlocos'><caption>Lista (1 registros):</caption>\
         <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
         <tr><td><input type='checkbox'></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=2195&amp;infra_hash={HASH}'>2195</a></td>\
         <td>Gerado</td><td>Treinamento</td></tr></table></form>"
    );
    let mut telas = VecDeque::from([
        (
            format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
            controle,
        ),
        (
            format!("{ORIGEM}/controlador.php?acao=bloco_assinatura_listar&infra_hash={HASH}"),
            lista,
        ),
    ]);
    if detalhe {
        let html = "<table id='tblProtocolosBlocos'><caption>Lista (1 registros):</caption>\
            <tr><th></th><th>Processo</th><th>Documento</th><th>Anotações</th></tr>\
            <tr><td><input type='checkbox'></td><td>NUP</td><td>001</td><td></td></tr></table>";
        telas.push_back((
            format!("{ORIGEM}/controlador.php?acao=rel_bloco_protocolo_listar&id_bloco=2195&infra_hash={HASH}"),
            html.to_owned(),
        ));
    }
    EnvioFalso {
        telas,
        urls: Vec::new(),
        aceite: None,
        posts: 0,
    }
}
#[test]
fn lista_sao_exatamente_dois_get_sem_post() {
    // Caso de Todos tests/paginas_reais/menu_blocos.html @323eb01.
    let arquivos = Arquivos::criar();
    let mut envio = envio(false);
    let valor = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &Colheita::nenhuma(), &mut envio),
        Some("PPI"),
        TipoBloco::Assinatura,
        None,
        None,
    )
    .unwrap();
    assert_eq!(envio.urls.len(), 2);
    assert!(envio.telas.is_empty());
    assert_eq!(valor["requisicoes"], 2);
    assert!(valor["lista"]["itens"][0].get("quantidade_itens").is_none());
    assert!(!valor.to_string().contains(HASH));
    assert!(!valor.to_string().contains("PHPSESSID"));
}
#[test]
fn detalhe_sao_tres_get_sem_post_e_so_numero_da_linha() {
    // Caso de Todos tests/paginas_reais/bloco_com_documentos.html @323eb01.
    let arquivos = Arquivos::criar();
    let mut envio = envio(true);
    let valor = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &Colheita::nenhuma(), &mut envio),
        Some("PPI"),
        TipoBloco::Assinatura,
        Some("2195"),
        None,
    )
    .unwrap();
    assert_eq!(envio.urls.len(), 3);
    assert!(envio.telas.is_empty());
    assert_eq!(valor["requisicoes"], 3);
    assert_eq!(valor["bloco"]["itens"][0]["documento"], "001");
}
#[test]
fn cadastro_post_unico_e_releitura_independente() {
    let arquivos = Arquivos::criar();
    let casos = [
        (302, Some("2196"), true, false, false, None),
        (302, Some("2195"), false, false, false, None),
        (302, Some("9999"), false, false, false, None),
        (302, None, false, false, false, None),
        (500, None, false, false, false, None),
        (302, Some("2196"), false, true, false, None),
        // Mesmo ID/descrição do positivo, mas já podia existir fora da página.
        (302, Some("2196"), false, false, true, None),
        // Filtro anterior exclui ID antigo; não enviar POST.
        (302, Some("2196"), false, false, false, Some("antes")),
        // Filtro mudou após POST, mesmo com presença de ID e descrição.
        (302, Some("2196"), false, false, false, Some("depois")),
    ];
    for (status, id, confirmado, mudou_unidade, parcial, filtro) in casos {
        let mut envio = envio(false);
        let controle = envio.telas.front().unwrap().clone();
        let lista = envio.telas.back_mut().unwrap();
        let mut depois = (
            lista.0.clone(),
            lista
                .1
                .replace("1 registros", "2 registros")
                .replace(
                    "</table>",
                    &format!(
                        "<tr><td><input type='checkbox'></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=2196&amp;infra_hash={HASH}'>2196</a></td><td>Gerado</td><td>Treinamento</td></tr></table>"
                    ),
                ),
        );
        if parcial {
            lista.1 = lista.1.replace("1 registros", "2 registros - 1 a 1");
            depois.1 = lista.1.replace("2195", "2196");
        }
        if filtro == Some("antes") {
            lista.1 = lista.1.replace("selected value=''", "selected value='41'");
        }
        if filtro == Some("depois") {
            depois.1 = depois.1.replace("selected value=''", "selected value='42'");
        }
        let recusado_antes = parcial || filtro == Some("antes");
        let cadastro = format!("controlador.php?acao=bloco_assinatura_cadastrar&infra_hash={HASH}");
        write!(
            lista.1,
            "<button id='btnNovo' onclick=\"location.href='{cadastro}'\">Novo</button>"
        )
        .unwrap();
        envio.telas.push_back((
            format!("{ORIGEM}/{cadastro}"),
            format!(
                "<form id='frmBlocoCadastro' method='post' action='{cadastro}'>\
                 <textarea name='txtDescricao'></textarea>\
                 <select name='selGrupoBloco'><option value='null'>Nenhum</option></select>\
                 <button type='submit' name='sbmCadastrarBloco' value='Salvar'>Salvar</button></form>"
            ),
        ));
        if status == 302 && !recusado_antes {
            if mudou_unidade {
                envio
                    .telas
                    .push_back((controle.0, controle.1.replace(">PPI<", ">OUTRA<")));
            } else {
                envio.telas.push_back(controle);
                envio.telas.push_back(depois);
            }
        }
        envio.aceite = Some((
            status,
            id.map(|id| format!("controlador.php?acao=bloco_assinatura_listar&id_bloco={id}")),
        ));
        let resultado = criar::criar_via(
            &arquivos.sessao,
            Some("PPI"),
            "Treinamento",
            true,
            &Colheita::nenhuma(),
            &mut envio,
        );
        assert_eq!(envio.posts, usize::from(!recusado_antes));
        assert!(envio.telas.is_empty());
        let gets_esperados = match (status, mudou_unidade, recusado_antes) {
            (302, true, false) => 4,
            (302, false, false) => 5,
            _ => 3,
        };
        assert_eq!(envio.urls.len(), gets_esperados);
        if confirmado {
            let bloco = resultado.unwrap().bloco.unwrap();
            assert_eq!(bloco.numero, "2196");
        } else {
            assert!(matches!(resultado, Err(FalhaLeitura::NaoConfirmado)));
        }
    }
}

#[test]
fn unidade_diferente_interrompe_antes_do_link_de_bloco() {
    let arquivos = Arquivos::criar();
    let mut envio = envio(false);
    let erro = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &Colheita::nenhuma(), &mut envio),
        Some("ERRADA"),
        TipoBloco::Assinatura,
        None,
        None,
    )
    .err()
    .unwrap();
    assert!(matches!(erro, FalhaLeitura::UnidadeInesperada));
    assert_eq!(envio.urls.len(), 1);
}
