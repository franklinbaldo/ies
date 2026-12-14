use super::*;
use crate::indice_local::IndiceLocal;

const ESCOPO: &str = "&infra_sistema=100000100&infra_unidade_atual=110000001";

fn href(tipo: TipoBloco) -> String {
    format!(
        "controlador.php?acao={}{ESCOPO}&infra_hash={HASH}",
        tipo.acao().como_na_url()
    )
}

pub(super) fn lista(tipo: TipoBloco, unidade: &str, tabela: &str) -> (String, String) {
    let href = href(tipo);
    let html = format!(
        "<div id='divInfraBarraSistemaMovel'><a id='lnkInfraUnidade' href='#'>{unidade}</a></div>\
         <div id='divInfraBarraSistemaPadrao'><a id='lnkInfraUnidade' href='#'>{unidade}</a></div>\
         <form id='frmBlocoLista' method='post' action='{}'>{tabela}</form>",
        href.replace('&', "&amp;")
    );
    (format!("{ORIGEM}/{href}"), html)
}

pub(super) fn cenario(arquivos: &Arquivos) -> EnvioFalso {
    let mut rede = envio(true);
    let (_, mut controle) = rede.telas.pop_front().unwrap();
    for tipo in TipoBloco::TODOS {
        let tag = format!("<a href='{}'>Lista</a>", href(tipo).replace('&', "&amp;"));
        controle = controle.replace("</html>", &format!("{tag}</html>"));
    }
    controle = controle.replace(
        &format!("<a href='controlador.php?acao=bloco_assinatura_listar&amp;infra_hash={HASH}'>Blocos</a>"),
        "",
    );
    let (_, assinatura) = rede.telas.pop_front().unwrap();
    let tabela = assinatura
        .split_once('>')
        .unwrap()
        .1
        .strip_suffix("</form>")
        .unwrap();
    let vazio = "<div id='divInfraAreaTabela'><label>Nenhum registro encontrado.</label></div>";
    rede.telas
        .push_front(lista(TipoBloco::Reuniao, "PPI", vazio));
    rede.telas
        .push_front(lista(TipoBloco::Interno, "PPI", vazio));
    rede.telas
        .push_front(lista(TipoBloco::Assinatura, "PPI", tabela));
    rede.telas
        .push_front((arquivos.sessao.url_do_controle().to_owned(), controle));
    rede
}

#[test]
fn resolve_o_mesmo_bloco_com_quatro_gets_quando_as_tres_listas_foram_colhidas() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let ler = |rede: &mut EnvioFalso| {
        resolucao::ler_bloco_por_numero_alcance(
            abertura::Abertura::nova(&arquivos.sessao, &colheita, rede),
            Some("PPI"),
            "2195",
            None,
            false,
        )
        .unwrap()
    };
    let mut fria = cenario(&arquivos);
    let antes = ler(&mut fria);
    assert_eq!(antes.requisicoes, 5);
    assert!(fria.telas.is_empty());
    let mut aquecida = cenario(&arquivos);
    aquecida.telas.pop_front().unwrap();
    let depois = ler(&mut aquecida);
    assert_eq!(depois.requisicoes, 4);
    assert!(aquecida.telas.is_empty());
    let (Leitura::Detalhe(antes), Leitura::Detalhe(depois)) = (antes.leitura, depois.leitura)
    else {
        panic!("detalhe esperado");
    };
    assert_eq!(json!(antes), json!(depois));
}

#[test]
fn resolve_bloco_por_tipo_unico_sem_consultar_os_demais() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let mut fria = cenario(&arquivos);
    let detalhe = fria.telas.pop_back().unwrap();
    fria.telas.pop_back(); // reuniao
    fria.telas.pop_back(); // interno
    fria.telas.push_back(detalhe);
    let antes = resolucao::ler_bloco_por_numero_tipos(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut fria),
        Some("PPI"),
        "2195",
        &[TipoBloco::Assinatura],
    )
    .unwrap();
    assert_eq!(antes.requisicoes, 3);
    assert!(fria.telas.is_empty());

    let mut aquecida = cenario(&arquivos);
    aquecida.telas.pop_front(); // controle
    let detalhe = aquecida.telas.pop_back().unwrap();
    aquecida.telas.pop_back(); // reuniao
    aquecida.telas.pop_back(); // interno
    aquecida.telas.push_back(detalhe);
    let depois = resolucao::ler_bloco_por_numero_tipos(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut aquecida),
        Some("PPI"),
        "2195",
        &[TipoBloco::Assinatura],
    )
    .unwrap();
    assert_eq!(depois.requisicoes, 2);
    assert!(aquecida.telas.is_empty());
}

#[test]
fn bloco_obter_preserva_listas_ja_conferidas_quando_reconsulta_controle() {
    for renovar_assinatura in [false, true] {
        let arquivos = Arquivos::criar_com_escopo(ESCOPO);
        let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
        let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
        let ler = |rede: &mut EnvioFalso| {
            resolucao::ler_bloco_por_numero_alcance(
                abertura::Abertura::nova(&arquivos.sessao, &colheita, rede),
                Some("PPI"),
                "2195",
                None,
                false,
            )
            .unwrap()
        };
        let original = ler(&mut cenario(&arquivos));
        let mut rede = cenario(&arquivos);
        let (url_controle, mut controle) = rede.telas.pop_front().unwrap();
        let assinatura = rede.telas.pop_front().unwrap();
        let interno = rede.telas.pop_front().unwrap();
        let reuniao = rede.telas.pop_front().unwrap();
        let detalhe = rede.telas.pop_front().unwrap();
        let recusada = (reuniao.0.clone(), reuniao.1.replace(">PPI<", ">OUTRA<"));
        let mut renovada = None;
        if renovar_assinatura {
            let novo_hash = "b".repeat(64);
            let href_antigo = href(TipoBloco::Assinatura);
            let href_novo = href_antigo.replace(HASH, &novo_hash);
            controle = controle.replace(
                &href_antigo.replace('&', "&amp;"),
                &href_novo.replace('&', "&amp;"),
            );
            let formulario = assinatura.1.replace(
                &href_antigo.replace('&', "&amp;"),
                &href_novo.replace('&', "&amp;"),
            );
            renovada = Some((format!("{ORIGEM}/{href_novo}"), formulario));
        }
        rede.telas
            .extend([assinatura, interno, recusada, (url_controle, controle)]);
        rede.telas.extend(renovada);
        rede.telas.extend([reuniao, detalhe]);

        let atual = ler(&mut rede);
        assert_eq!(atual.requisicoes, 6 + usize::from(renovar_assinatura));
        assert!(rede.telas.is_empty());
        let (Leitura::Detalhe(original), Leitura::Detalhe(atual)) =
            (original.leitura, atual.leitura)
        else {
            panic!("detalhe esperado");
        };
        assert_eq!(json!(original), json!(atual));
    }
}

#[test]
fn lista_reusa_o_menu_e_recua_quando_a_tela_desmente_a_unidade() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let ler = |rede: &mut EnvioFalso| {
        ler_via(
            abertura::Abertura::nova(&arquivos.sessao, &colheita, rede),
            Some("PPI"),
            TipoBloco::Assinatura,
            None,
            None,
        )
        .unwrap()
    };
    let antes = ler(&mut cenario(&arquivos));
    assert_eq!(antes["requisicoes"], 2);
    let mut aquecida = cenario(&arquivos);
    aquecida.telas.pop_front().unwrap();
    let depois = ler(&mut aquecida);
    assert_eq!(depois["requisicoes"], 1);
    assert_eq!(antes["lista"], depois["lista"]);

    let mut divergente = cenario(&arquivos);
    let outro = lista(TipoBloco::Assinatura, "OUTRA", "");
    divergente.telas.push_front(outro);
    let apos_recuperacao = ler(&mut divergente);
    assert_eq!(apos_recuperacao["requisicoes"], 3);
    assert_eq!(antes["lista"], apos_recuperacao["lista"]);
}

struct Paginacao {
    rede: EnvioFalso,
    segunda_pagina: Option<(String, String)>,
}

impl EnvioDoControle for Paginacao {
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
        cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let (url, html) = self.segunda_pagina.take().expect("um POST de paginação");
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        assert_eq!(submissao.url(), url);
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        for campo in [
            "hdnInfraPaginaAtual=1",
            "selInfraPaginacaoSuperior=1",
            "selInfraPaginacaoInferior=1",
        ] {
            assert!(corpo.split('&').any(|par| par == campo));
        }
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

fn pagina_interna(numero: u8) -> (String, String) {
    let indice = numero - 1;
    lista(
        TipoBloco::Interno,
        "PPI",
        &format!(
            "<input type='hidden' name='hdnInfraPaginaAtual' value='{indice}'>\
             <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
             <select name='selInfraPaginacaoSuperior'><option value='0' selected>1</option><option value='1'>2</option></select>\
             <select name='selInfraPaginacaoInferior'><option value='0' selected>1</option><option value='1'>2</option></select>\
             <table id='tblBlocos'><caption>Lista (2 registros - {numero} a {numero}):</caption>\
             <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
             <tr><td></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={numero}&amp;infra_hash={HASH}'>{numero}</a></td>\
             <td>Gerado</td><td>Treinamento</td></tr></table>"
        ),
    )
}

#[test]
fn pagina_dois_usa_um_post_e_poupa_o_get_do_controle() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice").join("ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    let ler = |fria: bool| {
        let mut rede = cenario(&arquivos);
        let controle = rede.telas.pop_front().unwrap();
        rede.telas = VecDeque::from([pagina_interna(1)]);
        if fria {
            rede.telas.push_front(controle);
        }
        let mut paginacao = Paginacao {
            rede,
            segunda_pagina: Some(pagina_interna(2)),
        };
        let valor = ler_via(
            abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut paginacao),
            Some("PPI"),
            TipoBloco::Interno,
            None,
            Some(2),
        )
        .unwrap();
        assert!(paginacao.segunda_pagina.is_none());
        assert!(paginacao.rede.telas.is_empty());
        valor
    };
    let antes = ler(true);
    let depois = ler(false);
    assert_eq!(antes["requisicoes"], 3);
    assert_eq!(depois["requisicoes"], 2);
    assert_eq!(antes["lista"], depois["lista"]);
    assert_eq!(
        depois["lista"]["faixa_observada"],
        json!({"inicio": 2, "fim": 2})
    );
}

#[test]
fn criar_bloco_reusa_a_lista_que_o_comando_listar_guardou() {
    let arquivos = Arquivos::criar_com_escopo(ESCOPO);
    let indice = IndiceLocal::em(arquivos.pasta.join("indice/ies.sqlite3"));
    let colheita = Colheita::das_referencias(&indice, &arquivos.sessao);
    ler_tipado(
        abertura::Abertura::nova(&arquivos.sessao, &colheita, &mut cenario(&arquivos)),
        Some("PPI"),
        TipoBloco::Assinatura,
        None,
        None,
    )
    .unwrap();

    let mut modelo = cenario(&arquivos);
    let controle = modelo.telas.pop_front().unwrap();
    let (url, inicial) = modelo.telas.pop_front().unwrap();
    let depois = inicial.replace("1 registros", "2 registros").replace(
        "</table>",
        &format!("<tr><td><input type='checkbox'></td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=2196&amp;infra_hash={HASH}'>2196</a></td><td>Gerado</td><td>Treinamento</td></tr></table>"),
    );
    let cadastro = format!("controlador.php?acao=bloco_assinatura_cadastrar&infra_hash={HASH}");
    let inicial = format!(
        "{inicial}<button id='btnNovo' onclick=\"location.href='{cadastro}'\">Novo</button>"
    );
    let formulario = format!(
        "<form id='frmBlocoCadastro' method='post' action='{cadastro}'>\
         <textarea name='txtDescricao'></textarea>\
         <select name='selGrupoBloco'><option value='null'>Nenhum</option></select>\
         <button type='submit' name='sbmCadastrarBloco' value='Salvar'>Salvar</button></form>"
    );
    let sem_indice = Colheita::nenhuma();
    for confirmar in [false, true] {
        for (quente, colheita) in [(false, &sem_indice), (true, &colheita)] {
            let mut rede = envio(false);
            rede.telas.clear();
            rede.telas.extend((!quente).then(|| controle.clone()));
            rede.telas.push_back((url.clone(), inicial.clone()));
            rede.telas
                .push_back((format!("{ORIGEM}/{cadastro}"), formulario.clone()));
            if confirmar {
                rede.aceite = Some((
                    302,
                    Some("controlador.php?acao=bloco_assinatura_listar&id_bloco=2196".into()),
                ));
                rede.telas.push_back((url.clone(), depois.clone()));
            }
            let resultado = criar::criar_via(
                &arquivos.sessao,
                Some("PPI"),
                "Treinamento",
                confirmar,
                colheita,
                &mut rede,
            )
            .unwrap();
            assert_eq!(
                resultado.bloco.as_ref().map(|bloco| bloco.numero.as_str()),
                confirmar.then_some("2196")
            );
            assert_eq!(rede.posts, usize::from(confirmar));
            let sem_reuso = if confirmar { 5 } else { 3 };
            let poupadas = usize::from(quente);
            assert_eq!(rede.urls.len() + rede.posts, sem_reuso - poupadas);
            assert!(rede.telas.is_empty());
        }
    }
}
