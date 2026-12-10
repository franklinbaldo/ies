use super::*;

mod catalogos;
mod login_http_200;
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use crate::controle_reconhecido::unidade_do_controle;
use crate::pesquisa_web::{
    formulario_pesquisa::derivar_pesquisa_em_filtrada, regras_formulario::PesquisarEm,
};
use clap::Parser;
use std::path::{Path, PathBuf};

fn cassette(origem: &str, card: &str) -> serde_json::Value {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let zip = ZipDoAcervo::ler(&cache.join(format!("todos-sei-cassettes-{origem}.zip"))).unwrap();
    conferir_cassette_ate(&raiz.join(card), &zip, 120_000_000)
        .unwrap()
        .json
}

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .unwrap()
}

fn tem_par(corpo: &[u8], campo: &str, valor: &str) -> bool {
    form_urlencoded::parse(corpo).any(|(nome, v)| nome == campo && v == valor)
}

#[test]
#[ignore = "exige os ZIPs públicos no cache do acervo"]
fn replay_go_formulario_avancado_publica_orgaos_datas_valor_tramitacoes_e_documentos() {
    #[derive(Parser)]
    struct Prova {
        #[command(flatten)]
        avancados: OpcoesAvancadas,
    }
    let dados = cassette("go", "cassettes/go/pesquisa-paginas-go--c4018448aa04.md");
    let passos = gravacao::respostas(&dados);
    let controle = html(&passos[0]);
    let pagina = &passos[1];
    assert_eq!(
        (pagina.metodo, pagina.operacao),
        ("GET", "protocolo_pesquisar")
    );
    let formulario = html(pagina);
    assert!(super::super::contato::publica_retorno_multiplo(
        &formulario,
        "txtContato"
    ));
    assert!(super::super::contato::publica_retorno_multiplo(
        &formulario,
        "txtAssinante"
    ));
    let url = gravacao::url_sem_consulta(&dados, pagina.interacao);
    let tela = TelaServida {
        url: &url,
        html: &formulario,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(
            pagina.interacao,
        ))
        .unwrap(),
    };
    let Prova { avancados } = Prova::parse_from([
        "prova",
        "--orgao-gerador",
        "AGEHAB",
        "--orgao-gerador",
        "ABC",
        "--restringir-orgao",
        "--em-tramitacoes",
        "--tipo-data",
        "geracao",
        "--valor-minimo",
        "1.234,56",
        "--valor-maximo",
        "2.000,00",
    ]);
    let filtros = FiltrosDaPesquisa {
        avancados: Some(&avancados),
        considerar_documentos: true,
        texto: Some("documento"),
        ..Default::default()
    };
    let unidade = unidade_do_controle(&controle).unwrap();
    let envio = derivar_pesquisa_em_filtrada(
        PesquisarEm::Processos,
        &gravacao::instalacao(&dados).unwrap(),
        &tela,
        (&unidade, ""),
        filtros,
    )
    .unwrap();
    for (campo, valor) in [
        ("chkSinConsiderarDocumentos", "S"),
        ("chkSinTramitacao", "S"),
        ("chkSinRestringirOrgao", "S"),
        ("selData", "G"),
        ("txtDinValorInicio", "1.234,56"),
        ("txtDinValorFim", "2.000,00"),
        ("selOrgaoPesquisa[]", "28"),
        ("selOrgaoPesquisa[]", "31"),
        ("rdoPesquisarEm", "P"),
        ("txtProtocoloPesquisa", ""),
        ("q", "documento"),
    ] {
        assert!(tem_par(envio.corpo(), campo, valor), "campo {campo}");
    }
}

#[test]
#[ignore = "exige os ZIPs públicos no cache do acervo"]
fn replay_unb_resolve_opcoes_originais_e_confere_as_identidades_relidas() {
    let dados = cassette(
        "unb",
        "cassettes/unb/documento-busca-autocompletar-unb--3dfc2c884999.md",
    );
    let passos = gravacao::respostas(&dados);
    let unidade = unidade_do_controle(&html(&passos[0])).unwrap();
    let instalacao = gravacao::instalacao(&dados).unwrap();
    assert!(!super::super::contato::publica_retorno_multiplo(
        &html(&passos[1]),
        "txtContato"
    ));
    assert!(!super::super::contato::publica_retorno_multiplo(
        &html(&passos[1]),
        "txtAssinante"
    ));
    for (indice, campo) in [(2, UNIDADE), (5, GERADOR), (8, ASSINANTE)] {
        let anterior = &passos[indice - 1];
        let pagina = html(anterior);
        assert!(
            ler_url(&pagina, campo).is_ok(),
            "link publicado para {}",
            campo.nome
        );
        let xml = html(&passos[indice]);
        let [sugestao]: [super::super::contato::Sugestao; 1] = super::super::contato::itens(&xml)
            .unwrap()
            .try_into()
            .unwrap();
        let url = gravacao::url_sem_consulta(&dados, anterior.interacao);
        let selecionado = [Selecao {
            campo,
            id: sugestao.id,
            rotulo: sugestao.rotulo,
        }];
        let filtros = FiltrosDaPesquisa {
            selecoes: &selecionado,
            ..Default::default()
        };
        let envio = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao,
            &TelaServida {
                url: &url,
                html: &pagina,
                codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(
                    anterior.interacao,
                ))
                .unwrap(),
            },
            (&unidade, ""),
            filtros,
        )
        .unwrap();
        let nomes: Vec<_> = form_urlencoded::parse(envio.corpo())
            .map(|(nome, _)| nome)
            .collect();
        assert!(nomes.iter().any(|nome| nome == campo.oculto));
        assert!(nomes.iter().any(|nome| nome == campo.visivel));
        assert!(conferir_eco(&html(&passos[indice + 1]), filtros).is_ok());
    }
}

#[test]
#[ignore = "exige o ZIP público PEN3 no cache do acervo"]
fn replay_pen3_gerador_envia_a_sigla_que_a_tela_real_releu() {
    let dados = cassette(
        "pen3",
        "cassettes/pen3/documento-busca-autocompletar-pen3--7dae7da4031b.md",
    );
    let passos = gravacao::respostas(&dados);
    let indice = passos
        .iter()
        .position(|p| p.operacao == "usuario_auto_completar_sigla")
        .unwrap();
    let relida = html(&passos[indice + 1]);
    let dom = arvore(&relida);
    let form = localizar_formulario(&dom, "frmPesquisaProtocolo").unwrap();
    let tags: Vec<_> = form.descendentes().collect();
    let (visivel, oculto) = campos_do_formulario(&tags, GERADOR).unwrap();
    let sigla = visivel.atributo("value").unwrap();
    let id_publicado = oculto.atributo("value").unwrap();
    let xml = html(&passos[indice]);
    let candidatos = super::super::contato::itens(&xml).unwrap();
    assert!(
        candidatos
            .iter()
            .any(|c| c.id == id_publicado && c.rotulo != sigla)
    );
    let (id, rotulo) = super::super::contato::escolher(sigla, &candidatos, true).unwrap();
    assert!(id == id_publicado && rotulo == sigla);
}

#[test]
#[ignore = "exige o ZIP público PEN3 no cache do acervo"]
fn replay_pen3_contato_documental_deriva_papeis_e_le_autocomplete() {
    use crate::formulario_web::derivar_consulta_ajax;
    use crate::pesquisa_web::contato::{escolher, itens, publica_retorno_multiplo};
    use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;

    let dados = cassette(
        "pen3",
        "cassettes/pen3/cadastro-busca-pen3--ed36615e4ba4.md",
    );
    let passos = gravacao::respostas(&dados);
    let [controle, _, _, pagina, positivo, pagina_vazia, vazio] = passos.as_slice() else {
        panic!("sequência do cadastro de pesquisa");
    };
    assert!(
        !passos
            .iter()
            .any(|passo| { passo.metodo == "POST" && passo.operacao == "protocolo_pesquisar" })
    );
    for (formulario, consulta) in [(pagina, positivo), (pagina_vazia, vazio)] {
        assert_eq!(
            (formulario.metodo, formulario.operacao, formulario.status),
            ("GET", "protocolo_pesquisar", 200)
        );
        assert_eq!(
            (consulta.metodo, consulta.operacao, consulta.status),
            ("POST", "contato_auto_completar_pesquisa", 200)
        );
        let observado = html(formulario);
        let dom = arvore(&observado);
        let form = localizar_formulario(&dom, "frmPesquisaProtocolo").unwrap();
        let modos: Vec<_> = form
            .elementos("input")
            .filter(|campo| {
                campo.atributo("name") == Some("rdoPesquisarEm") && campo.presente("checked")
            })
            .filter_map(|campo| campo.atributo("value"))
            .collect();
        assert_eq!(modos, ["D"]);

        let tags: Vec<_> = form.descendentes().collect();
        let (visivel, oculto) = campos_do_formulario(&tags, CONTATO).unwrap();
        assert!(visivel.atributo("value") == Some("") && oculto.atributo("value") == Some(""));
        for nome in ["chkSinInteressado", "chkSinRemetente", "chkSinDestinatario"] {
            let caixa = super::super::filtros::unico(&tags, "input", nome).unwrap();
            assert!(caixa.presente("checked"));
            assert_eq!(
                super::super::filtros::valor_da_caixa(&tags, nome).unwrap(),
                "S"
            );
        }
        assert!(publica_retorno_multiplo(&observado, CONTATO.visivel));
    }

    let formulario = html(pagina);
    let url = gravacao::url_sem_consulta(&dados, pagina.interacao);
    let tela = TelaServida {
        url: &url,
        html: &formulario,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(
            pagina.interacao,
        ))
        .unwrap(),
    };
    let instalacao = gravacao::instalacao(&dados).unwrap();
    let url_ajax = ler_url(&formulario, CONTATO).unwrap();
    let (nomes, mut parametros) = parametros(
        CONTATO,
        "",
        publica_retorno_multiplo(&formulario, CONTATO.visivel),
    );
    const CONSULTA_DE_ENSAIO: &str = "Contato de ensaio";
    parametros.insert(0, ("palavras_pesquisa", CONSULTA_DE_ENSAIO));
    let consulta = ConsultaAjax {
        acao_ajax: CONTATO.acao,
        campos: nomes,
        efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
            evidencia: "cadastro-busca-pen3",
        },
    };
    let ajax =
        derivar_consulta_ajax(&consulta, &instalacao, &tela, &url_ajax, &parametros).unwrap();
    assert!(tem_par(
        ajax.corpo(),
        "palavras_pesquisa",
        CONSULTA_DE_ENSAIO
    ));
    assert!(tem_par(ajax.corpo(), "retorno_multiplo", "1"));

    let candidatos = itens(&html(positivo)).unwrap();
    assert_eq!(candidatos.len(), 7);
    let (id, rotulo) = escolher(&candidatos[0].rotulo, &candidatos, false).unwrap();
    assert!(id == candidatos[0].id && rotulo == candidatos[0].rotulo);
    let sem_opcoes = itens(&html(vazio)).unwrap();
    assert!(sem_opcoes.is_empty());
    assert!(matches!(
        escolher(CONSULTA_DE_ENSAIO, &sem_opcoes, false),
        Err(ErroBuscaDeProcesso::ContatoNaoOferecido)
    ));

    // Só deriva a submissão com contato. A cassette termina no autocomplete.
    let selecionado = [Selecao {
        campo: CONTATO,
        id,
        rotulo: rotulo.clone(),
    }];
    let avancados = OpcoesAvancadas {
        contato: Some(rotulo),
        papel_contato: vec![PapelDoContato::Remetente, PapelDoContato::Destinatario],
        ..Default::default()
    };
    let unidade = unidade_do_controle(&html(controle)).unwrap();
    let envio = derivar_pesquisa_em_filtrada(
        PesquisarEm::Documentos,
        &instalacao,
        &tela,
        (&unidade, ""),
        FiltrosDaPesquisa {
            avancados: Some(&avancados),
            selecoes: &selecionado,
            ..Default::default()
        },
    )
    .unwrap();
    let corpo = envio.corpo();
    assert!(tem_par(corpo, "rdoPesquisarEm", "D"));
    assert!(tem_par(corpo, "hdnIdContato", &selecionado[0].id));
    assert!(
        form_urlencoded::parse(corpo)
            .any(|(nome, valor)| nome == "txtContato" && !valor.is_empty())
    );
    assert!(tem_par(corpo, "chkSinRemetente", "S"));
    assert!(tem_par(corpo, "chkSinDestinatario", "S"));
    assert!(!form_urlencoded::parse(corpo).any(|(nome, _)| nome == "chkSinInteressado"));
}
