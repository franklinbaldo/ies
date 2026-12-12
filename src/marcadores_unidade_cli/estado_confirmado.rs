//! #880: hipótese sintética de transição de estado, sem exclusão.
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

#[derive(serde::Serialize)]
struct Resultado {
    unidade: String,
    id: String,
    estado_anterior: Estado,
    estado_pedido: Estado,
    previa: bool,
    alterado: bool,
    requisicoes: u8,
}

fn ler_lista_selecao(selecao: crate::marcadores_unidade::Selecao) -> Lista {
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
    ativo: bool,
    confirmar: bool,
    filtro_inicial: Estado,
) -> anyhow::Result<Resultado> {
    let atual = catalogo.unidade.as_str();
    let instalacao = &catalogo.instalacao;
    let url_lista = catalogo.url.as_str();
    let pedido = if ativo {
        Estado::Ativo
    } else {
        Estado::Inativo
    };
    let mut requisicoes = catalogo.requisicoes;

    // Ler a vista atual e, se não encontrar o ID, consultar a vista oposta (sem mutar estado permanente).
    let (visivel, _) = super::lista_acao::ler_catalogo_atual(&catalogo.html)?;
    let (estado_anterior, mut anterior_opt) =
        if let Some(m) = visivel.itens.iter().find(|m| m.id == id) {
            (m.estado, Some((visivel.clone(), filtro_inicial)))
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
            let lista_oposta = ler_lista_selecao(selecao);
            let m = alvo(&lista_oposta, id)?;
            (m.estado, Some((lista_oposta, outro)))
        };

    let (_, estado_onde_esta) = anterior_opt.take().context("MarcadorAusente")?;
    let mudou = estado_anterior != pedido;
    if mudou && confirmar {
        let (mut html_op, mut mime_op, antes_vista) = if estado_onde_esta == filtro_inicial {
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
        let a_ref = alvo(&antes_vista, id)?.clone();
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime_op)
            .context("CharsetNaoSuportado")?;
        let tela = TelaServida {
            url: url_lista,
            html: &html_op,
            codificacao,
        };
        let (acao, fn_js) = if ativo {
            (AcaoDoSei::MarcadorReativar, "acaoReativar")
        } else {
            (AcaoDoSei::MarcadorDesativar, "acaoDesativar")
        };
        let submissao =
            super::lista_acao::derivar_acao_da_lista(instalacao, &tela, atual, id, acao, fn_js)?;
        requisicoes = requisicoes.saturating_add(1);
        confirmacao::conferir_escrita(
            submissao,
            sessao.cookie(),
            "EstadoNaoConfirmado: confira antes de repetir",
            |resposta| confirmacao::aceite_da_lista(resposta, instalacao),
            || {
                let (pos_html, pos_mime) = super::filtro_sn::reler(sessao, url_lista, atual)?;
                requisicoes = requisicoes.saturating_add(1);
                let (depois_visivel, filtro_pos) =
                    super::lista_acao::ler_catalogo_atual(&pos_html)?;
                let filtro_pos = filtro_pos.context("FiltroInesperado")?;
                // 1. Verificar estado na vista onde o marcador estava antes (se estivermos nela, ele deve ter sumido).
                if filtro_pos == estado_onde_esta {
                    ensure!(
                        depois_visivel.itens.len() + 1 == antes_vista.itens.len()
                            && depois_visivel.itens.iter().all(|m| m.id != id),
                        "CatalogoPosteriorDivergente"
                    );
                }
                // 2. Restaurar o filtro inicial se necessário e aproveitar a resposta quando já é a vista destino.
                let lista_dest = if filtro_pos == pedido {
                    if filtro_pos != filtro_inicial {
                        let _ = super::lista_acao::restaurar_se_trocado(
                            sessao,
                            instalacao,
                            atual,
                            url_lista,
                            (&pos_html, &pos_mime),
                            filtro_inicial,
                        );
                        requisicoes = requisicoes.saturating_add(1);
                    }
                    depois_visivel
                } else if filtro_inicial == pedido {
                    let (_, _, lista_restaurada) = super::lista_acao::trocar_vista(
                        sessao,
                        instalacao,
                        atual,
                        url_lista,
                        &pos_html,
                        &pos_mime,
                        filtro_inicial,
                    )?;
                    requisicoes = requisicoes.saturating_add(1);
                    lista_restaurada
                } else {
                    requisicoes = requisicoes.saturating_add(4);
                    let selecao_dest = super::filtro_sn::consultar(
                        sessao, instalacao, atual, url_lista, &pos_html, &pos_mime, pedido,
                    )?;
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
                    ler_lista_selecao(selecao_dest)
                };
                let d = alvo(&lista_dest, id)?;
                ensure!(
                    d.estado == pedido && d.nome == a_ref.nome && d.cor == a_ref.cor,
                    "CatalogoPosteriorDivergente"
                );
                Ok(())
            },
        )?;
        let _ = (&mut html_op, &mut mime_op);
    }
    Ok(Resultado {
        unidade: atual.to_owned(),
        id: id.to_owned(),
        estado_anterior,
        estado_pedido: pedido,
        previa: !confirmar,
        alterado: mudou && confirmar,
        requisicoes,
    })
}

fn operar(
    sessao: &ReferenciasDaSessao,
    indice: &crate::indice_local::IndiceLocal,
    unidade: Option<&str>,
    id: &str,
    ativo: bool,
    confirmar: bool,
) -> anyhow::Result<Resultado> {
    let escrita = if ativo {
        crate::origem_de_treinamento::Escrita::MarcadorReativar
    } else {
        crate::origem_de_treinamento::Escrita::MarcadorDesativar
    };
    confirmacao::exigir_para(escrita, sessao.origem(), "x", "")?;
    ensure!(
        id.parse::<i64>()
            .is_ok_and(|n| n > 0 && n.to_string() == id),
        "IdInvalido"
    );
    let catalogo = super::catalogo::obter(sessao, indice, unidade)?;
    let atual = catalogo.unidade.clone();
    unidade_exata(&catalogo.html, &atual)?;
    if let Ok(Some(filtro_inicial)) = super::filtro_sn::valor(&catalogo.html) {
        return operar_sn(sessao, &catalogo, id, ativo, confirmar, filtro_inicial);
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
    let pedido = if ativo {
        Estado::Ativo
    } else {
        Estado::Inativo
    };
    let mudou = anterior.estado != pedido;
    if mudou && confirmar {
        let acao = if ativo {
            AcaoDoSei::MarcadorReativar
        } else {
            AcaoDoSei::MarcadorDesativar
        };
        let url = confirmacao::link_edicao(&html, &url_lista, instalacao, id)?;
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
            campos.next().and_then(|e| e.atributo("value")) == Some(id) && campos.next().is_none(),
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
                let (posterior, _) = ler(&url_lista)?;
                conferir(&antes, &marcadores_unidade::ler(&posterior)?, id, pedido)
            },
        )?;
    }
    Ok(Resultado {
        unidade: atual,
        id: id.to_owned(),
        estado_anterior: anterior.estado,
        estado_pedido: pedido,
        previa: !confirmar,
        alterado: mudou && confirmar,
        requisicoes: catalogo
            .requisicoes
            .saturating_add(if mudou && confirmar { 3 } else { 0 }),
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
    } else if r.alterado {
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
