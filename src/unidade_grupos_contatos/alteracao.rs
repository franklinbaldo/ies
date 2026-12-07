//! Replay da substituição de membro e descrição no mesmo grupo.
use super::acervo::{cassette, get_da_operacao, html, url};
use super::consulta::{Contato, Detalhes, campo, ler_contatos, ler_detalhes, limpo};
use super::criacao::contato;
use super::exclusao::oculto;
use super::{ACAO, FORM, Grupo, linha_por_id, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, Redirecionamento302, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, localizar_formulario, valor_da_lupa,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use anyhow::{Context, ensure};
use std::path::PathBuf;

const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoContatoAlterar;
const FORM_CADASTRO: &str = "frmGrupoContatoCadastro";
const SALVAR: &str = "sbmAlterarGrupoContato";
const ID: &str = "id_grupo_contato";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ALTERAR,
    formulario: FORM_CADASTRO,
    envio: EnvioDoFormulario::BotaoDeEnvio(SALVAR),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdContato",
        "hdnIdGrupoContato",
        "hdnContatos",
    ],
    campos_ocultos_reescritos: &["hdnContatos"],
    campos_usuario: &["txtNome", "txaDescricao", "txtContato"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoContatoAlteradoNaUnidade,
    },
};

fn consulta(url: &str) -> anyhow::Result<ConsultaDoControlador<'_>> {
    let (_, query) = url.split_once('?').context("ConsultaDaAlteracaoAusente")?;
    Ok(ConsultaDoControlador::ler(query)?)
}

fn oferta(
    instalacao: &Instalacao,
    url_lista: &str,
    html: &HtmlServido,
    id: &str,
    contexto: &web::Contexto<'_>,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORM)?;
    let linha = linha_por_id(form, id).context("GrupoSemLinhaUnicaParaEdicao")?;
    let links = linha
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|url| menciona_acao(url, ALTERAR))
        .map(str::to_owned)
        .collect();
    let destino = crate::unidade_lupa::destino_de_candidatos(
        links,
        url_lista,
        &instalacao.url_base(),
        ALTERAR,
    )?;
    let q = consulta(&destino)?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("acao_retorno") == Ok(ACAO.como_na_url())
            && q.unico(ID) == Ok(id),
        "OfertaDaEdicaoApontaParaOutroGrupo"
    );
    Ok(destino)
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    anterior: &Detalhes,
    descricao: &str,
    contato: &Contato,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM_CADASTRO)?;
    let nome = campo(form, "input", "txtNome")?;
    let publicado = nome.atributo("value").context("NomeAnteriorAusente")?;
    let desc = campo(form, "textarea", "txaDescricao")?;
    ensure!(
        oculto(form, "hdnInfraTipoPagina") == Some("1")
            && oculto(form, "hdnIdContato") == Some("")
            && oculto(form, "hdnIdGrupoContato") == Some(anterior.id.as_str())
            && oculto(form, "hdnContatos") == Some("")
            && nome.atributo("maxlength") == Some("50")
            && limpo(publicado) == anterior.nome
            && desc.atributo("onkeypress") == Some("return infraLimitarTexto(this,event,250);")
            && limpo(&desc.texto()) == anterior.descricao
            && ler_contatos(form)? == anterior.contatos
            && form.atributo("onsubmit") == Some("return OnSubmitForm();"),
        "FormularioNaoConfirmaOsDadosAnterioresDoGrupo"
    );
    let membro = valor_da_lupa([(contato.id.as_str(), contato.nome.as_str())]);
    let s = derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("txtNome", publicado),
            ("txaDescricao", descricao),
            ("txtContato", ""),
            ("hdnContatos", &membro),
        ],
    )?;
    let q = consulta(s.url())?;
    let contexto =
        web::Contexto::do_controle(instalacao, tela.url).context("EdicaoDeGrupoSemContexto")?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && s.nomes_dos_campos()
                == [
                    "hdnInfraTipoPagina",
                    SALVAR,
                    "txtNome",
                    "txaDescricao",
                    "txtContato",
                    "hdnIdContato",
                    "hdnIdGrupoContato",
                    "hdnContatos"
                ],
        "SubmissaoDeEdicaoDoGrupoDivergente"
    );
    Ok(s)
}

fn conferir_aceite(
    retorno: &Redirecionamento302,
    contexto: &web::Contexto<'_>,
    id: &str,
) -> anyhow::Result<()> {
    let (destino, ancora) = retorno
        .localizacao()
        .and_then(|loc| loc.split_once('#'))
        .context("RetornoDaEdicaoSemAncora")?;
    let query = consulta_do_controlador(destino, retorno.url_do_envio())
        .context("RetornoDaEdicaoForaDoControlador")?;
    let q = ConsultaDoControlador::ler(query)?;
    ensure!(
        contexto.confere_parametros(&q)
            && q.acao() == Ok(ACAO.como_na_url())
            && q.acao_de_origem() == Ok(ALTERAR.como_na_url())
            && q.valores(ID).next().is_none()
            && ancora.strip_prefix("ID-") == Some(id),
        "RetornoDaEdicaoDoGrupoDivergente"
    );
    Ok(())
}

fn xml_dos_contatos(passo: &Resposta<'_>) -> HtmlServido {
    assert_eq!(
        (passo.metodo, passo.operacao, passo.status),
        ("POST", "contato_auto_completar_contexto_RI1225", 200)
    );
    let mime = gravacao::mime(passo.interacao);
    assert_eq!(mime, "application/xml; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(passo.interacao), &mime).expect("XML da sugestão")
}

#[test]
#[ignore = "requer os ZIPs verificados dos ciclos no cache do acervo"]
fn replay_grupo_contato_alterar_original() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache verificado"));
    for (pasta, card) in [
        ("unb", "grupo-contato-ciclo-unb--8b63c99ba09a"),
        ("pen1", "grupo-contato-ciclo-pen1--bedf3697cd6e"),
        ("pen2", "grupo-contato-ciclo-pen2--41a81f6551bb"),
        ("pen3", "grupo-contato-ciclo-pen3--ef478028ecd9"),
        ("pen4", "grupo-contato-ciclo-pen4--c678fbf5b6dc"),
        ("ufrj", "grupo-contato-ciclo-ufrj--26ab74662672"),
    ] {
        let original = cassette(&cache, pasta, card);
        let instalacao = gravacao::instalacao(&original).expect("instalação gravada");
        let respostas = gravacao::respostas(&original);
        let p = |n: usize| &respostas[n - 1];
        let (unidade, contexto, menu) = web::menu(&instalacao, url(p(1)), &html(p(1)), None)
            .expect("oferta do menu no Controle");
        let [lista, formulario, ajax, post, relista, consulta_depois] =
            [p(17), p(18), p(19), p(20), p(21), p(22)];
        assert!(
            url(lista) == menu && url(relista) == menu,
            "releitura pelo menu"
        );
        let antes =
            super::ler(&instalacao, &html(lista), &unidade, &contexto).expect("catálogo antes");
        let depois =
            super::ler(&instalacao, &html(relista), &unidade, &contexto).expect("catálogo depois");
        let ids = gravacao::parametro(formulario.interacao, ID);
        let [id] = ids.as_slice() else {
            panic!("ID singular no formulário de edição");
        };
        let grupo = antes
            .grupos
            .iter()
            .find(|g| g.id == *id)
            .expect("grupo a alterar");
        assert_eq!(antes.grupos.len(), depois.grupos.len());
        assert!(
            antes.grupos.iter().all(|a| depois
                .grupos
                .iter()
                .any(|d| d.id == a.id && d.nome == a.nome)),
            "a alteração mantém os IDs e nomes do catálogo"
        );
        let alterado: &Grupo = depois
            .grupos
            .iter()
            .find(|g| g.id == *id)
            .expect("mesmo grupo relido");
        let anterior = respostas[9..16]
            .iter()
            .find(|r| {
                get_da_operacao(r, "grupo_contato_consultar")
                    && gravacao::parametro(r.interacao, ID) == [*id]
            })
            .expect("consulta anterior do mesmo grupo");
        let anterior = ler_detalhes(&html(anterior), &unidade, grupo).expect("dados anteriores");
        assert!(
            alterado.consulta == url(consulta_depois),
            "consulta do mesmo ID pelo catálogo relido"
        );
        let relido =
            ler_detalhes(&html(consulta_depois), &unidade, alterado).expect("dados relidos");
        assert!(
            relido.id == anterior.id
                && relido.nome == anterior.nome
                && relido.descricao != anterior.descricao
        );
        let [original] = anterior.contatos.as_slice() else {
            panic!("um membro anterior");
        };
        let [novo] = relido.contatos.as_slice() else {
            panic!("um membro posterior");
        };
        assert!(original.id != novo.id, "o membro foi substituído");
        let xml = xml_dos_contatos(ajax);
        let itens = crate::processo_enviar::itens_do_autocompletar(&xml).expect("candidatos XML");
        let escolhido = contato::escolher(&novo.nome, &itens).expect("membro relido foi oferecido");
        assert!(escolhido.id == novo.id);
        let tela_html = html(formulario);
        let form_url =
            oferta(&instalacao, &menu, &html(lista), id, &contexto).expect("link da linha");
        assert!(form_url == url(formulario), "GET de edição gravado");
        let mime = gravacao::mime(formulario.interacao);
        assert_eq!(mime, "text/html; charset=iso-8859-1");
        let tela = TelaServida {
            url: &form_url,
            html: &tela_html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .expect("charset original"),
        };
        let consulta_ajax =
            contato::preparar(&instalacao, &tela, "Contato sintético").expect("consulta derivada");
        assert!(
            consulta_ajax.url() == url(ajax),
            "URL do autocomplete gravado"
        );
        let s = preparar(
            &instalacao,
            &tela,
            &unidade,
            &anterior,
            "Descrição nova",
            &Contato {
                id: "007".into(),
                nome: "Contato sintético".into(),
            },
        )
        .expect("corpo candidato da substituição singular");
        assert_eq!(
            (post.metodo, post.operacao, post.status),
            ("POST", "grupo_contato_alterar", 302)
        );
        assert!(s.url() == url(post), "URL do POST gravado");
        let corpo = std::str::from_utf8(s.corpo()).expect("formulário codificado");
        assert!(corpo.starts_with("hdnInfraTipoPagina=1&sbmAlterarGrupoContato=Salvar&txtNome="));
        assert!(corpo.ends_with(&format!("&txaDescricao=Descri%E7%E3o+nova&txtContato=&hdnIdContato=&hdnIdGrupoContato={id}&hdnContatos=007%B1Contato+sint%E9tico")));
        assert!(post.interacao["request"].get("body_base64").is_none());
        assert!(ajax.interacao["request"].get("body_base64").is_none());
        let r = Redirecionamento302::sintetico(gravacao::localizacao(post.interacao), url(post));
        conferir_aceite(&r, &contexto, id).expect("âncora lexical do mesmo grupo");
    }
}
