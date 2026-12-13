use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ResultadoDoEnvio,
};
use crate::legenda::ler_legenda;
use crate::transporte::RespostaWeb;
use std::io::Cursor;

const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ControlePrazoListar,
    formulario: "frmTesteLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: crate::formulario_web::EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

fn pagina_html(
    indice: usize,
    itens: &[&str],
    inicio: usize,
    fim: usize,
    total: usize,
) -> HtmlServido {
    let hash = "a".repeat(64);
    let rows: String = itens
        .iter()
        .map(|id| format!("<div class='item'>{id}</div>"))
        .collect();
    let prev = if indice > 0 {
        "<a id='lnkInfraPaginaAnteriorSuperior' onclick=\"infraAcaoPaginar('-',0,'Infra',null);\">Anterior</a>"
    } else {
        ""
    };
    let next = if fim < total {
        "<a id='lnkInfraProximaPaginaSuperior' onclick=\"infraAcaoPaginar('+',0,'Infra',null);\">Próxima</a>"
    } else {
        ""
    };
    HtmlServido::de_teste(&format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>
         <form id='frmTesteLista' method='post' action='controlador.php?acao=controle_prazo_listar&amp;infra_sistema=1&amp;infra_unidade_atual=2&amp;infra_hash={hash}'>
           <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>
           <select id='selInfraPaginacaoSuperior' onchange=\"infraAcaoPaginar('=',this.value,'Infra',null);\">
             <option value='0'>1</option>
             <option value='1'>2</option>
           </select>
           {prev}{next}
           <table><caption>Lista ({total} registros - {inicio} a {fim}):</caption></table>
           {rows}
         </form></body></html>"
    ))
}

fn ler_fake(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<String>)> {
    let dom = arvore(html);
    let cap = dom.elementos("caption").next().context("cap")?;
    let legenda = ler_legenda(&cap.texto())?;
    let itens = dom
        .elementos("div")
        .filter(|d| d.atributo("class") == Some("item"))
        .map(|d| d.texto().trim().to_owned())
        .collect();
    Ok((legenda, itens))
}

fn resposta_html(html: HtmlServido) -> Result<RespostaDoPost<Cursor<Vec<u8>>>, FalhaTransporte> {
    Ok(RespostaDoPost {
        resposta: RespostaWeb {
            status_code: 200,
            mime: "text/html; charset=utf-8".into(),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(html.as_str().as_bytes().to_vec()),
        },
        localizacao: None,
    })
}

#[test]
fn pagina_especifica_e_todas_com_regressao_e_restauracao() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cookie = CookieDaSessao::sintetico("PHPSESSID=1");
    let url = "https://sei.test/sei/controlador.php?acao=controle_prazo_listar";

    // Pedir página 2 a partir da página 1.
    let p1 = pagina_html(0, &["10", "20"], 1, 2, 3);
    let (leg1, it1) = ler_fake(&p1).unwrap();
    let mut posts = Vec::new();
    let res_p2 = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Pagina(2),
        TelaPaginavel {
            url: url.into(),
            mime: "text/html; charset=utf-8".into(),
            html: p1,
        },
        leg1,
        it1,
        ler_fake,
        |sub, _| {
            posts.push(String::from_utf8(sub.corpo().to_vec()).unwrap());
            resposta_html(pagina_html(1, &["30"], 3, 3, 3))
        },
        Some(String::as_str),
    )
    .unwrap();
    assert_eq!(res_p2.itens, vec!["30"]);
    assert_eq!(res_p2.pagina_atual, Some(2));
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains("hdnInfraPaginaAtual=1"));

    // Todas a partir da página 2: regride -> 0 -> 1 -> restaura 1.
    let p2 = pagina_html(1, &["30"], 3, 3, 3);
    let (leg2, it2) = ler_fake(&p2).unwrap();
    let mut trilha = Vec::new();
    let res_todas = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Todas,
        TelaPaginavel {
            url: url.into(),
            mime: "text/html; charset=utf-8".into(),
            html: p2,
        },
        leg2,
        it2,
        ler_fake,
        |sub, _| {
            let body = String::from_utf8(sub.corpo().to_vec()).unwrap();
            if body.contains("hdnInfraPaginaAtual=0") {
                trilha.push(0usize);
                resposta_html(pagina_html(0, &["10", "20"], 1, 2, 3))
            } else {
                trilha.push(1usize);
                resposta_html(pagina_html(1, &["30"], 3, 3, 3))
            }
        },
        Some(String::as_str),
    )
    .unwrap();
    assert_eq!(res_todas.itens, vec!["10", "20", "30"]);
    assert_eq!(res_todas.total_declarado, 3);
    assert_eq!(res_todas.faixa_observada, Some(Faixa { inicio: 1, fim: 3 }));
    assert_eq!(trilha, vec![0, 1]);
}

#[test]
fn pagina_nao_oferecida_recusa_antes_do_post() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cookie = CookieDaSessao::sintetico("PHPSESSID=1");
    let p1 = pagina_html(0, &["10", "20"], 1, 2, 3);
    let (leg1, it1) = ler_fake(&p1).unwrap();
    let err = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Pagina(3),
        TelaPaginavel {
            url: "https://sei.test/sei/controlador.php?acao=controle_prazo_listar".into(),
            mime: "text/html; charset=utf-8".into(),
            html: p1,
        },
        leg1,
        it1,
        ler_fake,
        |_, _| -> Result<RespostaDoPost<Cursor<Vec<u8>>>, FalhaTransporte> {
            panic!("nao deve enviar POST para pagina nao oferecida")
        },
        Some(String::as_str),
    )
    .err()
    .unwrap();
    assert!(err.to_string().contains("não oferecida"), "{err}");
}

#[test]
fn pagina_unica_sem_paginador_nem_hdn_aceita_todas_e_pagina_1_e_recusa_pagina_2() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cookie = CookieDaSessao::sintetico("PHPSESSID=1");
    let hash = "a".repeat(64);
    let html = HtmlServido::de_teste(&format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>
         <form id='frmTesteLista' method='post' action='controlador.php?acao=controle_prazo_listar&amp;infra_sistema=1&amp;infra_unidade_atual=2&amp;infra_hash={hash}'>
           <table><caption>Lista (2 registros - 1 a 2):</caption></table>
           <div class='item'>10</div><div class='item'>20</div>
         </form></body></html>"
    ));
    let url = "https://sei.test/sei/controlador.php?acao=controle_prazo_listar";
    let (leg, it) = ler_fake(&html).unwrap();

    let res_todas = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Todas,
        TelaPaginavel {
            url: url.into(),
            mime: "text/html; charset=utf-8".into(),
            html: html.clone(),
        },
        leg.clone(),
        it.clone(),
        ler_fake,
        |_, _| -> Result<RespostaDoPost<Cursor<Vec<u8>>>, FalhaTransporte> {
            panic!("nao deve enviar POST em pagina unica")
        },
        Some(String::as_str),
    )
    .unwrap();
    assert_eq!(res_todas.itens, vec!["10", "20"]);
    assert_eq!(res_todas.total_declarado, 2);

    let res_p1 = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Pagina(1),
        TelaPaginavel {
            url: url.into(),
            mime: "text/html; charset=utf-8".into(),
            html: html.clone(),
        },
        leg.clone(),
        it.clone(),
        ler_fake,
        |_, _| -> Result<RespostaDoPost<Cursor<Vec<u8>>>, FalhaTransporte> {
            panic!("nao deve enviar POST para pagina 1 unica")
        },
        Some(String::as_str),
    )
    .unwrap();
    assert_eq!(res_p1.pagina_atual, Some(1));
    assert_eq!(res_p1.itens, vec!["10", "20"]);

    let err_p2 = coletar_alcance(
        &OPERACAO,
        &instalacao,
        &cookie,
        "TESTE",
        AlcanceDaLista::Pagina(2),
        TelaPaginavel {
            url: url.into(),
            mime: "text/html; charset=utf-8".into(),
            html,
        },
        leg,
        it,
        ler_fake,
        |_, _| -> Result<RespostaDoPost<Cursor<Vec<u8>>>, FalhaTransporte> {
            panic!("nao deve enviar POST para pagina 2 ausente")
        },
        Some(String::as_str),
    )
    .err()
    .unwrap();
    assert!(err_p2.to_string().contains("não oferecida"), "{err_p2}");
}
