//! #880: exclusão definitiva do catálogo exclusivamente sintético.
use super::{confirmacao, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario,
    ResultadoDoEnvio, TelaServida, derivar_submissao,
};
use crate::marcadores_unidade::{self, Estado, Lista, Marcador};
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

fn conferir(antes: &Lista, depois: &Lista, id: &str) -> anyhow::Result<()> {
    ensure!(
        depois.itens.len() == depois.total_declarado
            && antes.itens.len() == depois.itens.len() + 1
            && depois.itens.iter().all(|m| m.id != id)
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

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    nome: String,
    estado_anterior: Estado,
    previa: bool,
    excluido: bool,
    requisicoes: u8,
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    unidade: Option<&str>,
    id: &str,
    confirmar: bool,
) -> anyhow::Result<Resultado> {
    if confirmar {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::MarcadorExcluir,
            sessao.origem(),
        )?;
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
    let vista_inicial = super::filtro_sn::valor(&html)?;
    if sintetico && vista_inicial.is_none() {
        let antes = marcadores_unidade::ler(&html)?;
        let anterior = alvo(&antes, id)?;
        let acao = AcaoDoSei::MarcadorExcluir;
        let url = confirmacao::link_edicao(&html, &url_lista, instalacao, id)?;
        let (html, mime) = ler(&url)?;
        let dom = arvore(&html);
        let mut forms = dom.com_id("frmMarcadorExcluir");
        let form = forms.next().context("FormularioExcluirAusente")?;
        ensure!(forms.next().is_none(), "FormularioExcluirAmbiguo");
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
            campos.next().and_then(|e| e.atributo("value")) == Some(id) && campos.next().is_none(),
            "IdentidadeDivergente"
        );
        for (nome, valor) in [
            ("hdnNomeAnterior", anterior.nome.as_str()),
            (
                "hdnEstadoAnterior",
                if anterior.estado == Estado::Ativo {
                    "1"
                } else {
                    "0"
                },
            ),
        ] {
            let mut campos = form
                .elementos("input")
                .filter(|e| e.atributo("name") == Some(nome));
            ensure!(
                campos.next().and_then(|e| e.atributo("value")) == Some(valor)
                    && campos.next().is_none(),
                "IdentidadeDivergente"
            );
        }
        let operacao = OperacaoDeFormulario {
            acao,
            formulario: "frmMarcadorExcluir",
            envio: EnvioDoFormulario::BotaoDeEnvio("sbmExcluir"),
            campos_ocultos_exigidos: &["hdnInfraItemId", "hdnNomeAnterior", "hdnEstadoAnterior"],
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
        if confirmar {
            confirmacao::conferir_escrita(
                submissao,
                sessao.cookie(),
                "ExclusaoNaoConfirmada: confira antes de repetir",
                |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
                || {
                    let (posterior, _) = ler(&url_lista)?;
                    conferir(&antes, &marcadores_unidade::ler(&posterior)?, id)
                },
            )?;
        }
        return Ok(Resultado {
            unidade: atual,
            id: id.to_owned(),
            nome: anterior.nome.clone(),
            estado_anterior: anterior.estado,
            previa: !confirmar,
            excluido: confirmar,
            requisicoes: requisicoes.saturating_add(if confirmar { 3 } else { 1 }),
        });
    }

    // SEI real: acaoExcluir inline em frmMarcadorLista.
    let (mut lista_html, mut lista_mime) = (html, mime);
    let mut antes = confirmacao::ler_lista(&lista_html)?;
    let (anterior_nome, anterior_estado) = if let Some(m) = antes.itens.iter().find(|m| m.id == id)
    {
        ensure!(
            antes.itens.len() == antes.total_declarado,
            "CatalogoIncompleto"
        );
        (m.nome.clone(), m.estado)
    } else if let Some(vista) = vista_inicial {
        let oposto = if vista == Estado::Ativo {
            Estado::Inativo
        } else {
            Estado::Ativo
        };
        if confirmar {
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
            antes = confirmacao::ler_lista(&lista_html)?;
            let item = alvo(&antes, id)?;
            (item.nome.clone(), item.estado)
        } else {
            let sel = super::filtro_sn::consultar(
                sessao,
                instalacao,
                &atual,
                &url_lista,
                &lista_html,
                &lista_mime,
                oposto,
            )?;
            requisicoes = requisicoes.saturating_add(4);
            let item = sel
                .itens
                .iter()
                .find(|m| m.id == id)
                .context("MarcadorAusente")?;
            (item.nome.clone(), item.estado)
        }
    } else {
        anyhow::bail!("MarcadorAusente");
    };

    if !confirmar {
        if vista_inicial.is_none() || super::filtro_sn::valor(&lista_html)? == Some(anterior_estado)
        {
            let _ = confirmacao::preparar_inline(
                &lista_html,
                &lista_mime,
                &url_lista,
                instalacao,
                &atual,
                id,
                AcaoDoSei::MarcadorExcluir,
            )?;
        }
        return Ok(Resultado {
            unidade: atual,
            id: id.to_owned(),
            nome: anterior_nome,
            estado_anterior: anterior_estado,
            previa: true,
            excluido: false,
            requisicoes,
        });
    }

    let submissao = confirmacao::preparar_inline(
        &lista_html,
        &lista_mime,
        &url_lista,
        instalacao,
        &atual,
        id,
        AcaoDoSei::MarcadorExcluir,
    )?;
    let mut post_estado = None;
    confirmacao::conferir_escrita(
        submissao,
        sessao.cookie(),
        "ExclusaoNaoConfirmada: confira antes de repetir",
        |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
        || {
            let (posterior, mime_post) = ler(&url_lista)?;
            let depois = confirmacao::ler_lista(&posterior)?;
            conferir(&antes, &depois, id)?;
            if vista_inicial.is_some() {
                let vista_atual =
                    super::filtro_sn::valor(&posterior)?.context("FiltroAusenteNaReleitura")?;
                let oposto = if vista_atual == Estado::Ativo {
                    Estado::Inativo
                } else {
                    Estado::Ativo
                };
                let sel_oposto = super::filtro_sn::consultar(
                    sessao, instalacao, &atual, &url_lista, &posterior, &mime_post, oposto,
                )?;
                ensure!(
                    sel_oposto.itens.iter().all(|m| m.id != id),
                    "CatalogoPosteriorDivergente"
                );
                post_estado = Some((posterior, mime_post));
            }
            Ok(())
        },
    )?;
    requisicoes = requisicoes.saturating_add(2);
    if let (Some(inicial), Some((post_html, post_mime))) = (vista_inicial, post_estado)
        && super::filtro_sn::valor(&post_html)? != Some(inicial)
    {
        let (_, _, reqs) = super::filtro_sn::mudar(
            sessao, instalacao, &atual, &url_lista, &post_html, &post_mime, inicial,
        )?;
        requisicoes = requisicoes.saturating_add(reqs);
    }

    Ok(Resultado {
        unidade: atual,
        id: id.to_owned(),
        nome: anterior_nome,
        estado_anterior: anterior_estado,
        previa: false,
        excluido: true,
        requisicoes,
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    id: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let r = operar(&sessao, &indice, unidade, id, confirmar)?;
    if json {
        println!("{}", serde_json::to_string(&r)?);
    } else if r.excluido {
        println!(
            "Exclusão definitiva confirmada: {}#{} na unidade {}.",
            r.id, r.nome, r.unidade
        );
    } else {
        println!(
            "Prévia: excluir definitivamente {}#{} ({:?}) na unidade {}; nenhuma escrita realizada.",
            r.id, r.nome, r.estado_anterior, r.unidade
        );
    }
    Ok(())
}
