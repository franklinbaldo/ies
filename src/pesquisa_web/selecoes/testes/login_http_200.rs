use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{CodificacaoDaTela, RespostaDoPost, SubmissaoDerivada};
use crate::indice_local::{IndiceLocal, OfertaDeAutocomplete};
use crate::instalacao::Instalacao;
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::fluxo::{CatalogoDaPesquisa, SessaoDaBusca, buscar_sugestoes};
use crate::pesquisa_web::tests_fixtures::{
    CONTEXTO, ORIGEM, UNIDADE, hash, url_controle, url_da_tela,
};
use crate::transporte::{FalhaTransporte, RespostaWeb, sessao::CookieDaSessao, testes_http};
use crate::visao_do_controle::EnvioDoControle;
use std::io::Cursor;

const LOGIN: &str =
    "<html><body><form id='frmLogin'><input name='txtUsuario'></form></body></html>";

struct RespostaLogin {
    posts: usize,
    gets: usize,
}

impl EnvioDoControle for RespostaLogin {
    type Corpo = Cursor<Vec<u8>>;

    fn get(&mut self, _: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        self.gets += 1;
        Err(FalhaTransporte::Rede)
    }

    fn post(
        &mut self,
        _: SubmissaoDerivada,
        _: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        self.posts += 1;
        let bytes = LOGIN.as_bytes().to_vec();
        Ok(RespostaDoPost {
            resposta: testes_http::resposta(200, "text/html; charset=utf-8", bytes, None),
            localizacao: None,
        })
    }
}

#[test]
#[ignore = "focal local da oferta aquecida com login HTTP 200"]
fn oferta_aquecida_classifica_login_http_200_sem_fallback() {
    let (_pasta, arquivo) = crate::pesquisa_web::fluxo::tests::cookie();
    let cookie = CookieDaSessao::ler(&arquivo);
    let url = url_controle();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let indice = IndiceLocal::em(arquivo.with_file_name("indice").join("ies.sqlite3"));
    let colheita = Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), &url);
    colheita.guardar_autocomplete(
        CatalogoDaPesquisa::Contato.acao(),
        &OfertaDeAutocomplete {
            sigla: UNIDADE.to_owned(),
            referer: url_da_tela(),
            url_relativa: format!(
                "controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa&{CONTEXTO}&infra_hash={}",
                hash('f')
            ),
            codificacao: CodificacaoDaTela::Iso88591,
            multiplo: true,
        },
    );
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: ORIGEM,
        cookie: &cookie,
        controle_do_relogin: None,
    };
    let mut envio = RespostaLogin { posts: 0, gets: 0 };

    let resultado = buscar_sugestoes(
        &sessao,
        None,
        CatalogoDaPesquisa::Contato,
        "Pessoa de teste",
        &colheita,
        &mut envio,
    );

    let Err(erro) = resultado else {
        panic!("resposta de login não pode virar resultado de autocomplete")
    };
    assert_eq!(
        erro,
        ErroBuscaDeProcesso::Transporte(FalhaTransporte::PaginaDeLoginRecebidaNoControle)
    );
    assert_eq!((envio.posts, envio.gets), (1, 0));
}
