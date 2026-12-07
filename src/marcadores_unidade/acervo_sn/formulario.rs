use super::{Estado, HtmlServido, arvore, catalogo_get, gravacao, html_da_resposta, ler_cassette};
use crate::acao_do_sei::AcaoDoSei;
use crate::controle_contexto::unidade_html;
use crate::formulario_web::{
    CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao_com_action, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use regex::Regex;

const CAMPO: &str = "hdnMarcadoresFiltro";
const FORMULARIO: &str = "frmMarcadorLista";
const OCULTOS: [&str; 10] = [
    "hdnInfraTipoPagina",
    CAMPO,
    "hdnInfraNroItens",
    "hdnInfraItemId",
    "hdnInfraItens",
    "hdnInfraItensHash",
    "hdnInfraItensSelecionados",
    "hdnInfraSelecoes",
    "hdnInfraCampoOrd",
    "hdnInfraTipoOrd",
];

const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::MarcadorListar,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &OCULTOS,
    campos_ocultos_reescritos: &[CAMPO],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

fn url<'a>(resposta: &gravacao::Resposta<'a>) -> &'a str {
    resposta.interacao["response"]["url"]
        .as_str()
        .expect("URL servida")
}

fn conferir_unidade(html: &HtmlServido, unidade: &str) {
    assert!(
        unidade_html(&arvore(html))
            .expect("unidade publicada sem ambiguidade")
            .as_deref()
            == Some(unidade),
        "a troca conserva a unidade"
    );
}

fn derivar(
    instalacao: &Instalacao,
    servida: &gravacao::Resposta<'_>,
    html: &HtmlServido,
    unidade: &str,
    atual: &str,
    destino: &str,
) -> SubmissaoDerivada {
    let dom = arvore(html);
    let formulario = localizar_formulario(&dom, FORMULARIO).expect("formulário único");
    assert!(formulario.atributo("onsubmit").is_none());
    let oferta_esperada = format!("filtrar('{destino}')");
    let ofertas: Vec<_> = formulario
        .elementos("a")
        .filter_map(|e| e.atributo("onclick"))
        .filter(|atributo| atributo.starts_with("filtrar("))
        .collect();
    let [oferta] = ofertas.as_slice() else {
        panic!("oferta de filtro não é única")
    };
    assert_eq!(oferta.trim_end_matches(';'), oferta_esperada);

    let script = Regex::new(concat!(
        r"function\s+filtrar\(sinAtivos\)\s*\{\s*",
        r"document\.getElementById\('hdnMarcadoresFiltro'\)\.value\s*=\s*sinAtivos;\s*",
        r#"document\.getElementById\('frmMarcadorLista'\)\.action\s*=\s*['"]([^'"]+)['"];\s*"#,
        r"document\.getElementById\('frmMarcadorLista'\)\.submit\(\);\s*\}",
    ))
    .unwrap();
    let mut acoes = Vec::new();
    for no in dom.elementos("script") {
        for captura in script.captures_iter(&no.texto()) {
            acoes.push(captura[1].replace("&amp;", "&"));
        }
    }
    let [acao] = acoes.as_slice() else {
        panic!("ação de filtro não é única")
    };
    assert!(
        formulario.atributo("action") == Some(acao.as_str()),
        "o formulário e o script publicam a mesma ação"
    );

    let mut ocultos = Vec::new();
    for entrada in formulario.elementos("input") {
        let tipo = entrada.atributo("type");
        if tipo == Some("checkbox") {
            assert!(!entrada.presente("checked"), "sem itens selecionados");
        }
        if tipo == Some("hidden") {
            assert!(!entrada.presente("disabled"));
            let nome = entrada.atributo("name").expect("oculto nomeado");
            let valor = entrada.atributo("value").expect("valor do oculto");
            if nome == CAMPO {
                assert_eq!(entrada.atributo("id"), Some(CAMPO));
                assert_eq!(valor, atual);
            }
            if matches!(nome, "hdnInfraItemId" | "hdnInfraItensSelecionados") {
                assert!(valor.is_empty(), "nenhum alvo de gestão");
            }
            ocultos.push((nome, if nome == CAMPO { destino } else { valor }));
        }
    }
    assert!(
        ocultos.iter().map(|&(nome, _)| nome).eq(OCULTOS),
        "ordem e nomes dos campos publicados"
    );

    let codificacao = codificacao_da_tela(&gravacao::mime(servida.interacao))
        .expect("charset declarado pelo servidor");
    assert_eq!(codificacao, CodificacaoDaTela::Iso88591);
    let tela = TelaServida {
        url: url(servida),
        html,
        codificacao,
    };
    let derivada = derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        &tela,
        Some(unidade),
        &[(CAMPO, destino)],
        Some(acao),
    )
    .expect("submissão derivada da tela original");

    let codificar = |valor: &str| {
        let bytes: Vec<_> = valor
            .chars()
            .map(|c| u8::try_from(u32::from(c)).unwrap())
            .collect();
        form_urlencoded::byte_serialize(&bytes).collect::<String>()
    };
    let esperado = ocultos
        .into_iter()
        .map(|(nome, valor)| format!("{nome}={}", codificar(valor)))
        .collect::<Vec<_>>()
        .join("&");
    assert!(
        derivada.corpo() == esperado.as_bytes(),
        "as alterações se limitam ao filtro"
    );
    let destino = match destino {
        "S" => Estado::Ativo,
        "N" => Estado::Inativo,
        _ => panic!("vista da gravação"),
    };
    let producao =
        crate::marcadores_unidade_cli::derivar_filtro_producao(instalacao, &tela, unidade, destino)
            .unwrap_or_else(|_| panic!("a CLI deriva a submissão da gravação"));
    assert!(producao.url() == derivada.url());
    assert!(producao.corpo() == derivada.corpo());
    derivada
}

fn resposta_post(resposta: &gravacao::Resposta<'_>, pedido: &SubmissaoDerivada) -> HtmlServido {
    assert_eq!(
        (resposta.metodo, resposta.operacao, resposta.status),
        ("POST", "marcador_listar", 200)
    );
    assert!(pedido.url() == url(resposta), "destino original do POST");
    let metadados = resposta.interacao["request"]
        .as_object()
        .expect("metadados da requisição");
    assert!(metadados.keys().all(|chave| matches!(
        chave.as_str(),
        "method" | "operation" | "operation_parameter" | "pathname"
    )));
    HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML original do POST"))
}

#[test]
#[ignore = "ZIPs verificados no IES_ACERVO_CACHE, somente offline"]
fn replay_formulario_troca_e_retorno_catalogo_sn() {
    for (card, ativos, inativos) in [
        ("go/marcador-listar-estados-go--dccec894637f.md", 63, 810),
        ("pen2/marcador-listar-estados-pen2--cf33cf534827.md", 15, 0),
        ("pen3/marcador-listar-estados-pen3--bec8c23594cc.md", 2, 0),
        ("pen4/marcador-listar-estados-pen4--96cf765a9c69.md", 3, 1),
        ("ufrj/marcador-listar-estados-ufrj--2957966bf6ab.md", 15, 0),
    ] {
        let entrada = ler_cassette(&format!("cassettes/{card}"));
        let instalacao = gravacao::instalacao(&entrada).expect("instalação da gravação");
        let respostas = gravacao::respostas(&entrada);
        let [inicial, post_n, get_n, post_s, get_s] = &respostas[3..8] else {
            unreachable!("passos fixos da gravação")
        };
        let tela_s = catalogo_get(inicial);
        let unidade = unidade_html(&arvore(&tela_s))
            .unwrap()
            .expect("unidade inicial");
        let lista_s = super::testemunhas(&tela_s, Estado::Ativo, ativos);
        let troca = derivar(&instalacao, inicial, &tela_s, &unidade, "S", "N");

        let tela_post_n = resposta_post(post_n, &troca);
        let tela_get_n = catalogo_get(get_n);
        conferir_unidade(&tela_post_n, &unidade);
        conferir_unidade(&tela_get_n, &unidade);
        if inativos == 0 {
            let zero = super::ler_para_listagem(&tela_post_n, Estado::Inativo)
                .unwrap_or_else(|erro| panic!("{card}: zero no POST: {erro}"));
            assert_eq!(zero.total_declarado, 0);
            assert!(zero.itens.is_empty() && zero.faixa_observada.is_none());
            assert!(matches!(
                super::ler_para_listagem(&tela_get_n, Estado::Inativo),
                Err(super::ErroCatalogo::TabelaAusenteOuAmbigua)
            ));
        } else {
            let lista = super::testemunhas(&tela_post_n, Estado::Inativo, inativos);
            let relida = super::testemunhas(&tela_get_n, Estado::Inativo, inativos);
            assert!(
                lista.itens == relida.itens,
                "mesmos inativos no POST e no GET"
            );
        }

        let voltar = derivar(&instalacao, post_n, &tela_post_n, &unidade, "N", "S");
        let pela_releitura = derivar(&instalacao, get_n, &tela_get_n, &unidade, "N", "S");
        assert!(
            voltar.url() == pela_releitura.url() && voltar.corpo() == pela_releitura.corpo(),
            "o formulário da resposta ao POST e o da releitura preservam os mesmos dados"
        );
        let tela_post_s = resposta_post(post_s, &voltar);
        let tela_get_s = catalogo_get(get_s);
        for html in [&tela_post_s, &tela_get_s] {
            conferir_unidade(html, &unidade);
            let restaurada = super::testemunhas(html, Estado::Ativo, ativos);
            assert!(
                restaurada.itens == lista_s.itens,
                "mesmos ativos após voltar à vista S"
            );
        }
    }
}
