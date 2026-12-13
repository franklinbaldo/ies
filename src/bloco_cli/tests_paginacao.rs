use super::tests_reuso::{cenario, lista};
use super::*;
use crate::indice_local::IndiceLocal;

const ESCOPO: &str = "&infra_sistema=100000100&infra_unidade_atual=110000001";

struct PaginacaoComCorpo {
    rede: EnvioFalso,
    resposta_post: Option<(String, String)>,
    corpo_post: Option<String>,
}

impl EnvioDoControle for PaginacaoComCorpo {
    type Corpo = Cursor<Vec<u8>>;
    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        self.rede.get(url, cookie)
    }
    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        _: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        self.corpo_post = Some(std::str::from_utf8(submissao.corpo()).unwrap().to_owned());
        let (_, html) = self.resposta_post.take().expect("POST inesperado");
        Ok(RespostaDoPost {
            resposta: RespostaWeb {
                status_code: 200,
                mime: "text/html; charset=utf-8".to_owned(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(html.into_bytes()),
            },
            localizacao: None,
        })
    }
}

fn tabela_paginada(
    tipo: TipoBloco,
    idx: usize,
    total: usize,
    ini: usize,
    fim: usize,
    num: usize,
    filtros: bool,
) -> (String, String) {
    let opcoes: String = (0..total.div_ceil(2))
        .map(|i| {
            let sel = if i == idx { " selected" } else { "" };
            format!("<option value='{i}'{sel}>{}</option>", i + 1)
        })
        .collect();
    let f = if filtros {
        "<input type='text' name='txtPalavrasPesquisaBloco' value='urgente'>\
         <select name='selGrupoBloco'><option value=''>Todos</option><option value='41' selected>G</option></select>\
         <select name='selUnidadeGeradora'><option value='' selected>Todas</option></select>\
         <input type='checkbox' name='chkSinEstadoGerado' checked>\
         <input type='checkbox' name='chkSinEstadoDisponibilizado' checked>\
         <input type='checkbox' name='chkSinEstadoConcluido'>"
    } else {
        ""
    };
    let linhas: String = (ini..=fim)
        .enumerate()
        .map(|(offset, _)| {
            let id = num + offset;
            format!(
                "<tr><td></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={id}&amp;infra_hash={HASH}'>{id}</a></td>\
                 <td>Gerado</td><td>Item {id}</td></tr>"
            )
        })
        .collect();
    lista(
        tipo,
        "PPI",
        &format!(
            "<input type='hidden' name='hdnInfraPaginaAtual' value='{idx}'>\
             <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
             <select name='selInfraPaginacaoSuperior'>{opcoes}</select>\
             <select name='selInfraPaginacaoInferior'>{opcoes}</select>{f}\
             <table id='tblBlocos'><caption>Lista ({total} registros - {ini} a {fim}):</caption>\
             <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>{linhas}</table>"
        ),
    )
}

#[test]
fn paginacao_assinatura_reuniao_pagina_tres_volta_a_um_e_preserva_filtros() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);

    let mut rede = cenario(&arquivos);
    let controle = rede.telas.pop_front().unwrap();
    rede.telas = VecDeque::from([
        controle.clone(),
        tabela_paginada(TipoBloco::Assinatura, 0, 6, 1, 2, 501, true),
    ]);
    let mut envio = PaginacaoComCorpo {
        rede,
        resposta_post: Some(tabela_paginada(
            TipoBloco::Assinatura,
            1,
            6,
            3,
            4,
            502,
            true,
        )),
        corpo_post: None,
    };
    let res = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Assinatura,
        None,
        Some(2),
    )
    .unwrap();
    assert_eq!(
        res["lista"]["faixa_observada"],
        json!({"inicio": 3, "fim": 4})
    );
    let corpo = envio.corpo_post.unwrap();
    for s in [
        "hdnInfraPaginaAtual=1",
        "selInfraPaginacaoSuperior=1",
        "txtPalavrasPesquisaBloco=urgente",
        "selGrupoBloco=41",
        "chkSinEstadoGerado=on",
        "chkSinEstadoDisponibilizado=on",
    ] {
        assert!(corpo.contains(s), "faltou {s} em {corpo}");
    }
    assert!(!corpo.contains("chkSinEstadoConcluido"));

    let mut rede = cenario(&arquivos);
    rede.telas = VecDeque::from([tabela_paginada(TipoBloco::Reuniao, 0, 6, 1, 2, 701, true)]);
    let mut envio = PaginacaoComCorpo {
        rede,
        resposta_post: Some(tabela_paginada(TipoBloco::Reuniao, 2, 6, 5, 6, 703, true)),
        corpo_post: None,
    };
    let res = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Reuniao,
        None,
        Some(3),
    )
    .unwrap();
    assert_eq!(res["requisicoes"], 2);
    assert_eq!(
        res["lista"]["faixa_observada"],
        json!({"inicio": 5, "fim": 6})
    );

    let mut rede = cenario(&arquivos);
    rede.telas = VecDeque::from([tabela_paginada(TipoBloco::Interno, 1, 6, 3, 4, 802, false)]);
    let mut envio = PaginacaoComCorpo {
        rede,
        resposta_post: Some(tabela_paginada(TipoBloco::Interno, 0, 6, 1, 2, 801, false)),
        corpo_post: None,
    };
    let res = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Interno,
        None,
        Some(1),
    )
    .unwrap();
    assert_eq!(res["requisicoes"], 2);
    assert_eq!(
        res["lista"]["faixa_observada"],
        json!({"inicio": 1, "fim": 2})
    );
    assert!(envio.corpo_post.unwrap().contains("hdnInfraPaginaAtual=0"));

    let mut rede = cenario(&arquivos);
    rede.telas = VecDeque::from([tabela_paginada(
        TipoBloco::Assinatura,
        0,
        6,
        1,
        2,
        501,
        true,
    )]);
    let mut envio = PaginacaoComCorpo {
        rede,
        resposta_post: None,
        corpo_post: None,
    };
    let err = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Assinatura,
        None,
        Some(4),
    )
    .err()
    .unwrap();
    assert!(matches!(
        err,
        FalhaLeitura::Bloco(ErroBloco::PaginaDeBlocosNaoOferecida)
    ));
    assert!(envio.corpo_post.is_none());

    // Lista real de 2 páginas usa apenas setas `infraAcaoPaginar`, sem `<select>` de paginação
    let duas_paginas = |idx: usize, ini: usize, fim: usize, num: usize| {
        let link = if idx == 0 {
            "<a id='lnkInfraProximaPaginaSuperior' onclick=\"infraAcaoPaginar('+',0,'Infra', null);\">»</a>"
        } else {
            "<a id='lnkInfraPaginaAnteriorSuperior' onclick=\"infraAcaoPaginar('-',1,'Infra', null);\">«</a>"
        };
        let linhas: String = (ini..=fim)
            .enumerate()
            .map(|(off, _)| {
                let id = num + off;
                format!(
                    "<tr><td></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={id}&amp;infra_hash={HASH}'>{id}</a></td>\
                     <td>Gerado</td><td>Item {id}</td></tr>"
                )
            })
            .collect();
        lista(
            TipoBloco::Reuniao,
            "PPI",
            &format!(
                "<input type='hidden' name='hdnInfraPaginaAtual' value='{idx}'>\
                 <input type='hidden' name='hdnInfraTipoPagina' value='1'>{link}\
                 <input type='checkbox' name='chkSinEstadoGerado' checked>\
                 <table id='tblBlocos'><caption>Lista (4 registros - {ini} a {fim}):</caption>\
                 <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>{linhas}</table>"
            ),
        )
    };
    let mut rede = cenario(&arquivos);
    rede.telas = VecDeque::from([duas_paginas(0, 1, 2, 901)]);
    let mut envio = PaginacaoComCorpo {
        rede,
        resposta_post: Some(duas_paginas(1, 3, 4, 903)),
        corpo_post: None,
    };
    let res = ler_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Reuniao,
        None,
        Some(2),
    )
    .unwrap();
    assert_eq!(
        res["lista"]["faixa_observada"],
        json!({"inicio": 3, "fim": 4})
    );
    let corpo = envio.corpo_post.unwrap();
    assert!(corpo.contains("hdnInfraPaginaAtual=1") && corpo.contains("chkSinEstadoGerado=on"));
    assert!(!corpo.contains("selInfraPaginacao"));
}

#[test]
fn ler_todas_coleta_todas_as_paginas_e_preserva_total() {
    struct MultiPost {
        rede: EnvioFalso,
        respostas_post: VecDeque<(String, String)>,
        corpos_post: Vec<String>,
    }
    impl EnvioDoControle for MultiPost {
        type Corpo = Cursor<Vec<u8>>;
        fn get(
            &mut self,
            url: &str,
            cookie: &str,
        ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
            self.rede.get(url, cookie)
        }
        fn post(
            &mut self,
            submissao: SubmissaoDerivada,
            _: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            self.corpos_post
                .push(std::str::from_utf8(submissao.corpo()).unwrap().to_owned());
            let (_, html) = self.respostas_post.pop_front().expect("POST inesperado");
            Ok(RespostaDoPost {
                resposta: RespostaWeb {
                    status_code: 200,
                    mime: "text/html; charset=utf-8".to_owned(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(html.into_bytes()),
                },
                localizacao: None,
            })
        }
    }

    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let mut rede = cenario(&arquivos);
    let controle = rede.telas.pop_front().unwrap();
    rede.telas = VecDeque::from([
        controle,
        tabela_paginada(TipoBloco::Interno, 0, 5, 1, 2, 101, true),
    ]);
    let mut envio = MultiPost {
        rede,
        respostas_post: VecDeque::from([
            tabela_paginada(TipoBloco::Interno, 1, 5, 3, 4, 103, true),
            tabela_paginada(TipoBloco::Interno, 2, 5, 5, 5, 105, true),
            tabela_paginada(TipoBloco::Interno, 0, 5, 1, 2, 101, true),
        ]),
        corpos_post: Vec::new(),
    };
    let res = ler_todas_via(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Interno,
    )
    .unwrap();
    assert_eq!(res["requisicoes"], 5);
    assert_eq!(res["lista"]["total_declarado"], 5);
    let nums: Vec<&str> = res["lista"]["itens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["numero"].as_str().unwrap())
        .collect();
    assert_eq!(nums, ["101", "102", "103", "104", "105"]);
    assert_eq!(envio.corpos_post.len(), 3);
    assert!(envio.corpos_post[2].contains("hdnInfraPaginaAtual=0"));
}

#[test]
fn filtros_extras_prioridade_revisao_comentario_enviam_e_restauram() {
    struct MultiPost {
        rede: EnvioFalso,
        respostas_post: VecDeque<(String, String)>,
        corpos_post: Vec<String>,
    }
    impl EnvioDoControle for MultiPost {
        type Corpo = Cursor<Vec<u8>>;
        fn get(
            &mut self,
            url: &str,
            cookie: &str,
        ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
            self.rede.get(url, cookie)
        }
        fn post(
            &mut self,
            submissao: SubmissaoDerivada,
            _: &str,
        ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
            self.corpos_post
                .push(std::str::from_utf8(submissao.corpo()).unwrap().to_owned());
            let (_, html) = self.respostas_post.pop_front().expect("POST inesperado");
            Ok(RespostaDoPost {
                resposta: RespostaWeb {
                    status_code: 200,
                    mime: "text/html; charset=utf-8".to_owned(),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(html.into_bytes()),
                },
                localizacao: None,
            })
        }
    }

    let pagina_extras = |prior: bool| {
        let chk_p = if prior { " checked" } else { "" };
        lista(
            TipoBloco::Assinatura,
            "PPI",
            &format!(
                "<input type='hidden' name='hdnInfraPaginaAtual' value='0'>\
                 <input type='text' name='txtPalavrasPesquisaBloco' value=''>\
                 <select name='selGrupoBloco'><option value='' selected>Todos</option></select>\
                 <input type='checkbox' name='chkSinEstadoGerado' checked>\
                 <input type='checkbox' name='chkSinPrioridade'{chk_p}>\
                 <input type='checkbox' name='chkSinRevisao'>\
                 <input type='checkbox' name='chkSinComentario'>\
                 <table id='tblBlocos'><caption>Lista (1 registro):</caption>\
                 <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
                 <tr><td></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=101&amp;infra_hash={HASH}'>101</a></td><td>Gerado</td><td>Com prioridade</td></tr></table>"
            ),
        )
    };
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let mut rede = cenario(&arquivos);
    let controle = rede.telas.pop_front().unwrap();
    rede.telas = VecDeque::from([controle.clone(), pagina_extras(false)]);
    let mut envio = MultiPost {
        rede,
        respostas_post: VecDeque::from([pagina_extras(true), pagina_extras(false)]),
        corpos_post: Vec::new(),
    };
    let res = super::filtros::listar_com_filtros(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut envio),
        Some("PPI"),
        TipoBloco::Assinatura,
        &super::filtros::FiltrosLista {
            estados: &[],
            grupo: None,
            palavras: None,
            prioridade: true,
            revisao: false,
            comentario: true,
        },
        None,
        false,
    )
    .unwrap();
    assert_eq!(res["lista"]["total_declarado"], 1);
    assert_eq!(envio.corpos_post.len(), 2);
    assert!(envio.corpos_post[0].contains("chkSinPrioridade=on"));
    assert!(envio.corpos_post[0].contains("chkSinComentario=on"));
    assert!(!envio.corpos_post[0].contains("chkSinRevisao=on"));
    assert!(!envio.corpos_post[1].contains("chkSinPrioridade=on"));

    let indice_sem = IndiceLocal::em(arquivos.pasta.join("indice_sem").join("ies.sqlite3"));
    let colheita_sem = Colheita::das_referencias(&indice_sem, &arquivos.sessao);
    let mut rede_sem_extra = cenario(&arquivos);
    rede_sem_extra.telas = VecDeque::from([
        controle,
        tabela_paginada(TipoBloco::Assinatura, 0, 2, 1, 2, 101, false),
    ]);
    let err = super::filtros::listar_com_filtros(
        abertura::Abertura::nova(&arquivos.sessao, &colheita_sem, &mut rede_sem_extra),
        Some("PPI"),
        TipoBloco::Assinatura,
        &super::filtros::FiltrosLista {
            estados: &[],
            grupo: None,
            palavras: None,
            prioridade: true,
            revisao: false,
            comentario: false,
        },
        None,
        false,
    )
    .unwrap_err();
    assert!(matches!(err, FalhaLeitura::FiltroDeBlocoNaoOferecido));
}
