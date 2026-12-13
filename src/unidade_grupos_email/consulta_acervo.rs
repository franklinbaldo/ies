//! Três GETs de cada gravação, com seleção lexical e conferência do grupo.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIPs públicos PEN1 e UFRJ conferidos em IES_ACERVO_CACHE"]
fn replay_original_grupo_email_obter() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, revisao, enderecos) in [("pen1", "1cac91db77f7", 2), ("ufrj", "b0f54cadb77d", 1)] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/grupo-email-obter-{sigla}--{revisao}.md"
        ));
        let zip =
            ZipDoAcervo::ler(&cache.join(format!("todos-sei-cassettes-{sigla}.zip"))).unwrap();
        let verificada = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(verificada.instalacao, sigla);
        let instalacao = gravacao::instalacao(&verificada.json).unwrap();
        let respostas = gravacao::respostas(&verificada.json);
        let original = respostas.iter().find(|r| r.passo == 3).unwrap();
        let id = id_decimal(
            original.interacao["response"]["url"].as_str().unwrap(),
            CHAVE,
        )
        .unwrap();
        let html = HtmlServido::do_corpo(
            &gravacao::corpo(original.interacao),
            &gravacao::mime(original.interacao),
        )
        .unwrap();
        let dom = arvore(&html);
        let form = crate::formulario_web::localizar_formulario(&dom, "frmGrupoCadastro").unwrap();
        let url = original.interacao["response"]["url"].as_str().unwrap();
        assert!(
            form.atributo("action")
                .is_some_and(|action| mesmo_escopo(action, url))
        );
        assert!(
            crate::controle_contexto::unidade_html(&dom)
                .unwrap()
                .is_some()
        );
        let nome = campo(form, "input", "txtNome", Some("text"))
            .unwrap()
            .atributo("value")
            .unwrap();
        let pedido = if sigla == "pen1" {
            nome.to_uppercase()
        } else {
            id.to_owned()
        };
        let controle = respostas.iter().find(|r| r.passo == 0).unwrap();
        let url = format!(
            "{}?acao=procedimento_controlar&infra_hash={}",
            gravacao::url_sem_consulta(&verificada.json, controle.interacao),
            "a".repeat(64)
        );
        let mut roteiro = [
            (0, "procedimento_controlar"),
            (1, "grupo_email_listar"),
            (3, "grupo_email_consultar"),
        ]
        .into_iter();
        let detalhes = obter_via(
            &url,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            &pedido,
            &crate::colheita_do_controle::Colheita::nenhuma(),
            |alvo, _| {
                let (indice, acao) = roteiro.next().expect("três GETs");
                let passo = respostas.iter().find(|r| r.passo == indice).unwrap();
                assert_eq!(
                    (passo.operacao, passo.metodo, passo.status),
                    (acao, "GET", 200)
                );
                let (caminho, query) = alvo.split_once('?').unwrap();
                assert_eq!(
                    caminho,
                    gravacao::url_sem_consulta(&verificada.json, passo.interacao)
                );
                assert_eq!(
                    ConsultaDoControlador::ler(query).unwrap().acao().unwrap(),
                    acao
                );
                if indice == 3 {
                    assert_eq!(id_decimal(alvo, CHAVE).unwrap(), id);
                }
                Ok(RespostaWeb {
                    status_code: i32::try_from(passo.status).unwrap(),
                    mime: gravacao::mime(passo.interacao),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(gravacao::corpo(passo.interacao)),
                })
            },
        )
        .unwrap();
        assert!(roteiro.next().is_none());
        assert_eq!(detalhes.id, id);
        assert_eq!(detalhes.nome, limpo(nome));
        assert_eq!(detalhes.emails.len(), enderecos);
    }
}

#[test]
fn id_tem_precedencia_e_nome_inteiro_ambiguo_exige_id() {
    let lista = Lista {
        unidade: "U".into(),
        requisicoes: 0,
        total_declarado: 3,
        faixa_observada: None,
        paginada: false,
        pagina_atual: None,
        itens: [("007", "Jurídico"), ("008", "JURÍDICO"), ("009", "007")]
            .map(|(id, nome)| Grupo {
                id: id.into(),
                nome: nome.into(),
                descricao: String::new(),
                links_de_consulta: Vec::new(),
                links_de_alteracao: Vec::new(),
                exclusoes: Vec::new(),
            })
            .into(),
    };
    assert_eq!(escolher(&lista, "007").unwrap().id, "007");
    assert!(escolher(&lista, " Jurídico ").is_err());
    assert!(escolher(&lista, "Jur").is_err());
}

#[test]
fn consulta_recusa_identidade_divergente_antes_dos_enderecos() {
    let grupo = Grupo {
        id: "007".into(),
        nome: "Jurídico".into(),
        descricao: String::new(),
        links_de_consulta: Vec::new(),
        links_de_alteracao: Vec::new(),
        exclusoes: Vec::new(),
    };
    let html = HtmlServido::de_teste(
        r#"
        <div id="divInfraBarraLocalizacao">Consultar Grupo de E-mail</div>
        <form id="frmGrupoCadastro">
          <input type="hidden" name="hdnIdGrupoEmail" value="008">
        </form>"#,
    );
    let erro = ler_detalhes(&html, "U", &grupo).err().unwrap();
    assert_eq!(erro.to_string(), "Grupo de e-mail diferente do escolhido");
}
