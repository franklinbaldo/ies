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

fn lista_de_selecao(selecao: crate::marcadores_unidade::Selecao) -> Lista {
    Lista {
        total_declarado: selecao.total_declarado,
        faixa_observada: selecao.faixa_observada,
        itens: selecao.itens,
    }
}

fn operar_sn(
    sessao: &ReferenciasDaSessao,
    catalogo: &super::catalogo::Catalogo,
    id: &str,
    confirmar: bool,
    filtro_inicial: Estado,
) -> anyhow::Result<Resultado> {
    let atual = catalogo.unidade.as_str();
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url.as_str();
    let mut requisicoes = catalogo.requisicoes;

    let (visivel, _) = super::lista_acao::ler_catalogo_atual(&catalogo.html)?;
    let (anterior, estado_onde_esta) = if let Some(m) = visivel.itens.iter().find(|m| m.id == id) {
        (m.clone(), filtro_inicial)
    } else {
        let outro = if filtro_inicial == Estado::Ativo {
            Estado::Inativo
        } else {
            Estado::Ativo
        };
        let selecao = super::filtro_sn::consultar(
            sessao,
            instalacao,
            atual,
            url_lista,
            &catalogo.html,
            &catalogo.mime,
            outro,
        )?;
        requisicoes = requisicoes.saturating_add(4);
        let lista_oposta = lista_de_selecao(selecao);
        let m = alvo(&lista_oposta, id)?.clone();
        (m, outro)
    };

    if confirmar {
        let (html_op, mime_op, antes_vista) = if estado_onde_esta == filtro_inicial {
            (catalogo.html.clone(), catalogo.mime.clone(), visivel)
        } else {
            let (h, m, l) = super::lista_acao::trocar_vista(
                sessao,
                instalacao,
                atual,
                url_lista,
                &catalogo.html,
                &catalogo.mime,
                estado_onde_esta,
            )?;
            requisicoes = requisicoes.saturating_add(1);
            (h, m, l)
        };
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime_op)
            .context("CharsetNaoSuportado")?;
        let tela = TelaServida {
            url: url_lista,
            html: &html_op,
            codificacao,
        };
        let submissao = super::lista_acao::derivar_acao_da_lista(
            instalacao,
            &tela,
            atual,
            id,
            AcaoDoSei::MarcadorExcluir,
            "acaoExcluir",
        )?;
        requisicoes = requisicoes.saturating_add(1);
        confirmacao::conferir_escrita(
            submissao,
            sessao.cookie(),
            "ExclusaoNaoConfirmada: confira antes de repetir",
            |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
            || {
                let (pos_html, pos_mime) = super::filtro_sn::reler(sessao, url_lista, atual)?;
                requisicoes = requisicoes.saturating_add(1);
                let (depois_visivel, filtro_pos) =
                    super::lista_acao::ler_catalogo_atual(&pos_html)?;
                let filtro_pos = filtro_pos.context("FiltroInesperado")?;
                if filtro_pos == estado_onde_esta {
                    conferir(&antes_vista, &depois_visivel, id)?;
                } else {
                    requisicoes = requisicoes.saturating_add(4);
                    let selecao_alvo = super::filtro_sn::consultar(
                        sessao,
                        instalacao,
                        atual,
                        url_lista,
                        &pos_html,
                        &pos_mime,
                        estado_onde_esta,
                    )?;
                    conferir(&antes_vista, &lista_de_selecao(selecao_alvo), id)?;
                }
                if filtro_pos != filtro_inicial {
                    let _ = super::lista_acao::restaurar_se_trocado(
                        sessao,
                        instalacao,
                        atual,
                        url_lista,
                        (&pos_html, &pos_mime),
                        filtro_inicial,
                    );
                }
                Ok(())
            },
        )?;
    }

    Ok(Resultado {
        unidade: atual.to_owned(),
        id: id.to_owned(),
        nome: anterior.nome,
        estado_anterior: anterior.estado,
        previa: !confirmar,
        excluido: confirmar,
        requisicoes,
    })
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    unidade: Option<&str>,
    id: &str,
    confirmar: bool,
) -> anyhow::Result<Resultado> {
    confirmacao::exigir_para(
        crate::origem_de_treinamento::Escrita::MarcadorExcluir,
        sessao.origem(),
        "x",
        "",
    )?;
    ensure!(
        id.parse::<i64>()
            .is_ok_and(|n| n > 0 && n.to_string() == id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, unidade)?;
    let atual = catalogo.unidade.clone();
    unidade_exata(&catalogo.html, &atual)?;
    if let Ok(Some(filtro_inicial)) = super::filtro_sn::valor(&catalogo.html) {
        return operar_sn(sessao, &catalogo, id, confirmar, filtro_inicial);
    }
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url;
    let ler = |url: &str| -> anyhow::Result<_> {
        let r = transporte::get_https(url, sessao.cookie().valor()?)?;
        let mime = r.mime.clone();
        let html = transporte::decodificar_resposta(r)?;
        unidade_exata(&html, &atual)?;
        Ok((html, mime))
    };
    let html = catalogo.html;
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
    Ok(Resultado {
        unidade: atual,
        id: id.to_owned(),
        nome: anterior.nome.clone(),
        estado_anterior: anterior.estado,
        previa: !confirmar,
        excluido: confirmar,
        requisicoes: catalogo
            .requisicoes
            .saturating_add(if confirmar { 3 } else { 1 }),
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
