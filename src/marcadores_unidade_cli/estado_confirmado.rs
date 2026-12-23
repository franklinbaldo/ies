//! #880: hipótese sintética de transição de estado, sem exclusão.
use super::{confirmacao, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario,
    ResultadoDoEnvio, TelaServida, derivar_submissao,
};
use crate::marcadores_unidade::{Estado, Lista, Marcador};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{self, sessao::ReferenciasDaSessao};
use anyhow::{Context, ensure};

fn alvo<'a>(lista: &'a Lista, id: &str) -> anyhow::Result<&'a Marcador> {
    ensure!(
        lista.itens.len() == lista.total_declarado,
        "CatalogoIncompleto"
    );
    lista
        .itens
        .iter()
        .find(|m| m.id == id)
        .context("MarcadorAusente")
}

fn conferir(antes: &Lista, depois: &Lista, id: &str, estado: Estado) -> anyhow::Result<()> {
    let a = alvo(antes, id)?;
    let d = alvo(depois, id)?;
    ensure!(
        d.estado == estado
            && d.nome == a.nome
            && d.cor == a.cor
            && antes.itens.len() == depois.itens.len()
            && antes
                .itens
                .iter()
                .filter(|m| m.id != id)
                .all(|m| depois.itens.contains(m)),
        "CatalogoPosteriorDivergente"
    );
    Ok(())
}

fn unidade_exata(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_html(&arvore(html))?.as_deref() == Some(unidade),
        "UnidadeNaoConfirmada"
    );
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesfechoEstado {
    Previa,
    SemAlteracao,
    Alterado,
}

impl DesfechoEstado {
    fn de(confirmar: bool, mudou: bool) -> Self {
        match (confirmar, mudou) {
            (false, _) => Self::Previa,
            (true, false) => Self::SemAlteracao,
            (true, true) => Self::Alterado,
        }
    }
}

impl serde::Serialize for DesfechoEstado {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        let (previa, alterado) = match self {
            Self::Previa => (true, false),
            Self::SemAlteracao => (false, false),
            Self::Alterado => (false, true),
        };
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("previa", &previa)?;
        map.serialize_entry("alterado", &alterado)?;
        map.end()
    }
}

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    estado_anterior: Estado,
    estado_pedido: Estado,
    #[serde(flatten)]
    desfecho: DesfechoEstado,
    requisicoes: u8,
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    unidade: Option<&str>,
    id: &str,
    ativo: bool,
    confirmar: bool,
) -> anyhow::Result<Resultado> {
    if confirmar {
        let escrita = if ativo {
            crate::origem_de_treinamento::Escrita::MarcadorReativar
        } else {
            crate::origem_de_treinamento::Escrita::MarcadorDesativar
        };
        crate::origem_de_treinamento::exigir(escrita, sessao.origem())?;
    }
    ensure!(
        id.parse::<i64>()
            .is_ok_and(|n| n > 0 && n.to_string() == id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, unidade)?;
    let atual = catalogo.unidade;
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url;
    unidade_exata(&catalogo.html, &atual)?;
    let ler = |url: &str| -> anyhow::Result<_> {
        let r = transporte::get_https(url, sessao.cookie().valor()?)?;
        let mime = r.mime.clone();
        let html = transporte::decodificar_resposta(r)?;
        unidade_exata(&html, &atual)?;
        Ok((html, mime))
    };
    let sintetico = instalacao.url_base() == "https://sei.test/sei";
    let html = catalogo.html;
    let mime = catalogo.mime;
    let mut requisicoes = catalogo.requisicoes;
    let pedido = if ativo {
        Estado::Ativo
    } else {
        Estado::Inativo
    };
    let vista_inicial = super::filtro_sn::valor(&html)?;
    if sintetico && vista_inicial.is_none() {
        let antes_cat = super::paginacao::ler_todas_lista(
            instalacao,
            sessao.cookie(),
            &atual,
            &url_lista,
            html,
            &mime,
        )?;
        requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
        let (anterior, pagina_alvo) = super::paginacao::localizar(&antes_cat, id)?;
        let antes = &antes_cat.lista;
        let mudou = anterior.estado != pedido;
        if mudou && confirmar {
            let acao = if ativo {
                AcaoDoSei::MarcadorReativar
            } else {
                AcaoDoSei::MarcadorDesativar
            };
            let url =
                confirmacao::link_edicao(&pagina_alvo.html, &pagina_alvo.url, instalacao, id)?;
            let (html, mime) = ler(&url)?;
            let dom = arvore(&html);
            let mut forms = dom.com_id("frmMarcadorEstado");
            let form = forms.next().context("FormularioEstadoAusente")?;
            ensure!(forms.next().is_none(), "FormularioEstadoAmbiguo");
            let action = form.atributo("action").context("ActionAusente")?;
            url_publicada(action, &url, instalacao, acao)?;
            ensure!(
                id_decimal_do_controlador(action, "id_marcador").ok() == Some(id),
                "IdentidadeDivergente"
            );
            let mut campos = form
                .elementos("input")
                .filter(|e| e.atributo("name") == Some("hdnInfraItemId"));
            ensure!(
                campos.next().and_then(|e| e.atributo("value")) == Some(id)
                    && campos.next().is_none(),
                "IdentidadeDivergente"
            );
            let operacao = OperacaoDeFormulario {
                acao,
                formulario: "frmMarcadorEstado",
                envio: EnvioDoFormulario::BotaoDeEnvio("sbmEstado"),
                campos_ocultos_exigidos: &["hdnInfraItemId"],
                campos_ocultos_reescritos: &[],
                campos_usuario: &[],
                resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
                unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
                efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
            };
            let tela = TelaServida {
                url: &url,
                html: &html,
                codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                    .context("CharsetNaoSuportado")?,
            };
            let submissao = derivar_submissao(&operacao, instalacao, &tela, Some(&atual), &[])?;
            confirmacao::conferir_escrita(
                submissao,
                sessao.cookie(),
                "EstadoNaoConfirmado: confira antes de repetir",
                |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
                || {
                    let (posterior, mime_post) = ler(&url_lista)?;
                    let depois_cat = super::paginacao::ler_todas_lista(
                        instalacao,
                        sessao.cookie(),
                        &atual,
                        &url_lista,
                        posterior,
                        &mime_post,
                    )?;
                    conferir(antes, &depois_cat.lista, id, pedido)
                },
            )?;
            requisicoes = requisicoes.saturating_add(3);
        }
        return Ok(Resultado {
            unidade: atual,
            id: id.to_owned(),
            estado_anterior: anterior.estado,
            estado_pedido: pedido,
            desfecho: DesfechoEstado::de(confirmar, mudou),
            requisicoes,
        });
    }

    // SEI real (vista S/N via hdnMarcadoresFiltro ou mista sem hdnMarcadoresFiltro).
    let (acao, origem_esperada) = if ativo {
        (AcaoDoSei::MarcadorReativar, Estado::Inativo)
    } else {
        (AcaoDoSei::MarcadorDesativar, Estado::Ativo)
    };
    let (mut lista_html, mut lista_mime) = (html, mime);
    let mut antes_cat = super::paginacao::ler_todas_lista(
        instalacao,
        sessao.cookie(),
        &atual,
        &url_lista,
        lista_html.clone(),
        &lista_mime,
    )?;
    requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
    let mut pag_idx = antes_cat
        .lista
        .itens
        .iter()
        .position(|m| m.id == id)
        .map(|pos| antes_cat.pagina_do_item[pos]);
    let (anterior_estado, anterior_nome, anterior_cor, mudou) =
        if let Some(m) = antes_cat.lista.itens.iter().find(|m| m.id == id) {
            let mudou = m.estado != pedido;
            (m.estado, m.nome.clone(), m.cor.clone(), mudou)
        } else if let Some(vista) = vista_inicial {
            let oposto = if vista == Estado::Ativo {
                Estado::Inativo
            } else {
                Estado::Ativo
            };
            if confirmar && oposto == origem_esperada {
                let (h, m, reqs) = super::filtro_sn::mudar(
                    sessao,
                    instalacao,
                    &atual,
                    &url_lista,
                    &lista_html,
                    &lista_mime,
                    oposto,
                )?;
                requisicoes = requisicoes.saturating_add(reqs);
                lista_html = h;
                lista_mime = m;
                antes_cat = super::paginacao::ler_todas_lista(
                    instalacao,
                    sessao.cookie(),
                    &atual,
                    &url_lista,
                    lista_html.clone(),
                    &lista_mime,
                )?;
                requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
                let pos = antes_cat
                    .lista
                    .itens
                    .iter()
                    .position(|m| m.id == id)
                    .context("MarcadorAusente")?;
                pag_idx = Some(antes_cat.pagina_do_item[pos]);
                let item = &antes_cat.lista.itens[pos];
                let mudou = item.estado != pedido;
                (item.estado, item.nome.clone(), item.cor.clone(), mudou)
            } else {
                let (sel, reqs) = super::paginacao::consultar_todas_oposta(
                    sessao,
                    instalacao,
                    &atual,
                    &url_lista,
                    &lista_html,
                    &lista_mime,
                    oposto,
                )?;
                requisicoes = requisicoes.saturating_add(reqs);
                let item = sel
                    .itens
                    .iter()
                    .find(|m| m.id == id)
                    .context("MarcadorAusente")?;
                let mudou = item.estado != pedido;
                (item.estado, item.nome.clone(), item.cor.clone(), mudou)
            }
        } else {
            anyhow::bail!("MarcadorAusente");
        };

    if mudou {
        if vista_inicial.is_some()
            && !confirmar
            && super::filtro_sn::valor(&lista_html)? == Some(origem_esperada)
            && let Some(idx) = pag_idx
        {
            let pag = &antes_cat.paginas[idx];
            let _ = confirmacao::preparar_inline(
                &pag.html, &pag.mime, &pag.url, instalacao, &atual, id, acao,
            )?;
        }
        if confirmar {
            if vista_inicial.is_some()
                && super::filtro_sn::valor(&lista_html)? != Some(origem_esperada)
            {
                let (h, m, reqs) = super::filtro_sn::mudar(
                    sessao,
                    instalacao,
                    &atual,
                    &url_lista,
                    &lista_html,
                    &lista_mime,
                    origem_esperada,
                )?;
                requisicoes = requisicoes.saturating_add(reqs);
                lista_html = h;
                lista_mime = m;
                antes_cat = super::paginacao::ler_todas_lista(
                    instalacao,
                    sessao.cookie(),
                    &atual,
                    &url_lista,
                    lista_html.clone(),
                    &lista_mime,
                )?;
                requisicoes = requisicoes.saturating_add(antes_cat.requisicoes);
                let pos = antes_cat
                    .lista
                    .itens
                    .iter()
                    .position(|m| m.id == id)
                    .context("MarcadorAusente")?;
                pag_idx = Some(antes_cat.pagina_do_item[pos]);
            }
            let alvo_pag = &antes_cat.paginas[pag_idx.context("MarcadorAusente")?];
            let submissao = confirmacao::preparar_inline(
                &alvo_pag.html,
                &alvo_pag.mime,
                &alvo_pag.url,
                instalacao,
                &atual,
                id,
                acao,
            )?;
            let mut html_pos_escrita = None;
            let antes_lista = &antes_cat.lista;
            confirmacao::conferir_escrita(
                submissao,
                sessao.cookie(),
                "EstadoNaoConfirmado: confira antes de repetir",
                |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
                || {
                    let (posterior, mime_post) = ler(&url_lista)?;
                    let depois_cat = super::paginacao::ler_todas_lista(
                        instalacao,
                        sessao.cookie(),
                        &atual,
                        &url_lista,
                        posterior.clone(),
                        &mime_post,
                    )?;
                    let depois = &depois_cat.lista;
                    if vista_inicial.is_some() {
                        ensure!(
                            depois.itens.iter().all(|m| m.id != id)
                                && antes_lista.itens.len() == depois.itens.len() + 1,
                            "CatalogoPosteriorDivergente"
                        );
                        let (sel, _) = super::paginacao::consultar_todas_oposta(
                            sessao, instalacao, &atual, &url_lista, &posterior, &mime_post, pedido,
                        )?;
                        let novo = sel
                            .itens
                            .iter()
                            .find(|m| m.id == id)
                            .context("CatalogoPosteriorDivergente")?;
                        ensure!(
                            novo.estado == pedido
                                && novo.nome == anterior_nome
                                && novo.cor == anterior_cor,
                            "CatalogoPosteriorDivergente"
                        );
                        html_pos_escrita = Some((posterior, mime_post));
                        Ok(())
                    } else {
                        conferir(antes_lista, depois, id, pedido)
                    }
                },
            )?;
            requisicoes = requisicoes.saturating_add(2);
            if let (Some(inicial), Some((post_html, post_mime))) = (vista_inicial, html_pos_escrita)
                && super::filtro_sn::valor(&post_html)? != Some(inicial)
            {
                let (_, _, reqs) = super::filtro_sn::mudar(
                    sessao, instalacao, &atual, &url_lista, &post_html, &post_mime, inicial,
                )?;
                requisicoes = requisicoes.saturating_add(reqs);
            }
        }
    } else if let Some(inicial) = vista_inicial
        && super::filtro_sn::valor(&lista_html)? != Some(inicial)
    {
        let (_, _, reqs) = super::filtro_sn::mudar(
            sessao,
            instalacao,
            &atual,
            &url_lista,
            &lista_html,
            &lista_mime,
            inicial,
        )?;
        requisicoes = requisicoes.saturating_add(reqs);
    }

    Ok(Resultado {
        unidade: atual,
        id: id.to_owned(),
        estado_anterior: anterior_estado,
        estado_pedido: pedido,
        desfecho: DesfechoEstado::de(confirmar, mudou),
        requisicoes,
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    id: &str,
    ativo: bool,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let r = operar(&sessao, &indice, unidade, id, ativo, confirmar)?;
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else if r.desfecho == DesfechoEstado::Alterado {
        println!(
            "Marcador {}: estado {:?} confirmado.",
            r.id, r.estado_pedido
        );
    } else {
        println!(
            "Marcador {}: {:?} -> {:?}; nenhuma escrita realizada.",
            r.id, r.estado_anterior, r.estado_pedido
        );
    }
    Ok(())
}
