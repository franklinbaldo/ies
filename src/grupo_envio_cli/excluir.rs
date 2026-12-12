//! Exclusão de grupo de envio na unidade ativa (SEI real e bancada sintética).
use super::{
    Grupo, Linha, abrir_lista_com_colheita, alterar_leitura, conferir_unidade_publicada,
    ler_pagina, reuso::reler_lista_publicada,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, consulta_do_controlador,
    derivar_submissao, derivar_submissao_com_action, enviar_submissao_via,
};
use crate::tela_html::javascript::url_da_acao_individual_inline;
use crate::transporte::{decodificar_resposta, sessao::ReferenciasDaSessao};
use crate::visao_do_controle::EnvioDoControle;
use anyhow::Context;
use serde::{Deserialize, Serialize};

const EXCLUIR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoUnidadeExcluir,
    formulario: "frmGrupoCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("aiesExcluirGrupo"),
    campos_ocultos_exigidos: &["hdnIdGrupoUnidade", "aiesFotoGrupoExclusao"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoEnvioExcluidoNaUnidade,
    },
};

const EXCLUIR_LISTA_SEI: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoUnidadeExcluir,
    formulario: "frmGrupoUnidadeLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::GrupoEnvioExcluidoNaUnidade,
    },
};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plano {
    origem: String,
    unidade: String,
    antes: Grupo,
    ids: Vec<String>,
    // Comparador publicado/derivado; não é credencial, assinatura ou campo SEI.
    foto: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Previa {
    estado: String,
    plano: Plano,
}

pub(super) fn ler_previa(caminho: &std::path::Path) -> anyhow::Result<Plano> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(caminho)?
        .take(20_001)
        .read_to_end(&mut bytes)?;
    anyhow::ensure!(bytes.len() <= 20_000, "Prévia excede limite");
    let previa: Previa = serde_json::from_slice(&bytes)?;
    anyhow::ensure!(previa.estado == "previa", "Arquivo não contém prévia");
    Ok(previa.plano)
}

fn ids_integrais(
    html: &crate::tela_html::HtmlServido,
) -> anyhow::Result<(Vec<String>, Vec<Linha>)> {
    let (legenda, linhas) = ler_pagina(html)?;
    anyhow::ensure!(
        linhas.len() == legenda.total,
        "Catálogo parcial: ausência não demonstrada"
    );
    let mut ids: Vec<_> = linhas.iter().map(|l| l.item.id.clone()).collect();
    ids.sort_unstable();
    Ok((ids, linhas))
}

fn foto_servida(html: &crate::tela_html::HtmlServido) -> anyhow::Result<String> {
    let dom = crate::tela_html::arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        anyhow::bail!("Formulário ambíguo")
    };
    let fotos: Vec<_> = form
        .descendentes()
        .filter(|n| n.atributo("name") == Some("aiesFotoGrupoExclusao"))
        .collect();
    let [foto] = fotos.as_slice() else {
        anyhow::bail!("Foto ambígua")
    };
    anyhow::ensure!(
        foto.nome() == "input"
            && foto.atributo("type") == Some("hidden")
            && !foto.presente("disabled"),
        "Foto inválida"
    );
    Ok(foto
        .atributo("value")
        .filter(|v| v.starts_with("excluir.v1."))
        .context("Foto ausente")?
        .to_owned())
}

// O cenário pertence ao simulador e não é observável separadamente pela CLI.
// Compare todos os demais campos da foto reversível com o DOM literal aprovado.
fn foto_confere(plano: &Plano) -> bool {
    let grupo = &plano.antes;
    let esperada = format!(
        "excluir.{}",
        iesei::grupos_envio::foto(
            &plano.origem,
            "",
            &plano.unidade,
            &grupo.id,
            &grupo.nome,
            std::iter::once((grupo.descricao.as_str(), "")).chain(
                grupo
                    .unidades
                    .iter()
                    .map(|m| (m.id.as_str(), m.nome.as_str()))
            ),
        )
    );
    let a: Vec<_> = plano.foto.split('.').collect();
    let b: Vec<_> = esperada.split('.').collect();
    a.len() == b.len()
        && a.iter().zip(b).enumerate().all(|(i, (x, y))| {
            if i == 3 {
                x.len() % 2 == 0
                    && x.bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            } else {
                *x == y
            }
        })
}

fn foto_real(origem: &str, unidade: &str, grupo: &Grupo) -> String {
    format!(
        "real.{}",
        iesei::grupos_envio::foto(
            origem,
            "",
            unidade,
            &grupo.id,
            &grupo.nome,
            std::iter::once((grupo.descricao.as_str(), "")).chain(
                grupo
                    .unidades
                    .iter()
                    .map(|m| (m.id.as_str(), m.nome.as_str()))
            ),
        )
    )
}

fn destino(linha: &Linha, url: &str, origem: &str) -> anyhow::Result<String> {
    let [href] = linha.exclusao.as_slice() else {
        anyhow::bail!("Exclusão não oferecida")
    };
    let (_, query) = href.split_once('?').context("Link sem consulta")?;
    anyhow::ensure!(
        ConsultaDoControlador::ler(query)?.unico("id_grupo_unidade")? == linha.item.id,
        "Link aponta outro grupo"
    );
    Ok(crate::unidade_lupa::destino_de_candidatos(
        vec![href.clone()],
        url,
        origem,
        AcaoDoSei::GrupoUnidadeExcluir,
    )?)
}

fn oferta_exclusao_script(
    linha: &Linha,
    html: &crate::tela_html::HtmlServido,
    url: &str,
    origem: &str,
) -> anyhow::Result<String> {
    let [onclick] = linha.exclusao_script.as_slice() else {
        anyhow::bail!("Exclusão não oferecida")
    };
    let prefixo = format!("acaoExcluir('{}',", linha.item.id);
    anyhow::ensure!(onclick.starts_with(&prefixo), "Link aponta outro grupo");
    let dom = crate::tela_html::arvore(html);
    let action = url_da_acao_individual_inline(&dom, "frmGrupoUnidadeLista", "acaoExcluir")
        .context("Exclusão não oferecida")?;
    crate::unidade_lupa::destino_de_candidatos(
        vec![action.clone()],
        url,
        origem,
        AcaoDoSei::GrupoUnidadeExcluir,
    )?;
    Ok(action)
}

#[derive(Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub(super) enum Resultado {
    Previa { plano: Plano },
    Excluido { plano: Plano },
}

pub(super) fn excluir_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    id: &str,
    aprovado: Option<&Plano>,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let sintetica = sessao.origem() == "https://sei.test/sei";
    if aprovado.is_some() {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoEnvioExcluir,
            sessao.origem(),
        )?;
    }
    let (unidade, instalacao, lista) =
        abrir_lista_com_colheita(sessao, unidade_esperada, colheita, envio)?;
    conferir_unidade_publicada(&lista.html, &unidade)?;
    let (ids, linhas) = ids_integrais(&lista.html)?;
    let linha = linhas
        .iter()
        .find(|l| l.item.id == id)
        .context("Grupo ausente")?;
    let (plano, post) = if !sintetica && linha.exclusao.is_empty() {
        let action = oferta_exclusao_script(linha, &lista.html, &lista.url, sessao.origem())?;
        let url_alt = super::alterar::destino_alteracao(linha, &lista.url, sessao.origem())?;
        let resp_alt = envio.get(&url_alt, sessao.cookie().valor()?)?;
        let html_alt = decodificar_resposta(resp_alt)?;
        conferir_unidade_publicada(&html_alt, &unidade)?;
        let antes = alterar_leitura::ler_literal(&html_alt, id)?;
        let foto = foto_real(&instalacao.url_base(), &unidade, &antes);
        let plano = Plano {
            origem: instalacao.url_base().clone(),
            unidade,
            antes,
            ids,
            foto,
        };
        if let Some(esperado) = aprovado {
            anyhow::ensure!(esperado == &plano, "Prévia obsoleta; nenhum envio");
        }
        let dom = crate::tela_html::arvore(&lista.html);
        let form = crate::formulario_web::localizar_formulario(&dom, "frmGrupoUnidadeLista")?;
        anyhow::ensure!(
            !form.descendentes().any(|n| n
                .atributo("name")
                .is_some_and(|v| v.starts_with("chkInfraItem"))
                && n.presente("checked")),
            "Seleção prévia inesperada na lista"
        );
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&lista.mime)
            .context("Charset não suportado")?;
        let tela = TelaServida {
            url: &lista.url,
            html: &lista.html,
            codificacao,
        };
        let post = derivar_submissao_com_action(
            &EXCLUIR_LISTA_SEI,
            &instalacao,
            &tela,
            Some(&plano.unidade),
            &[("hdnInfraItemId", id)],
            Some(&action),
        )?;
        (plano, post)
    } else {
        let url = destino(linha, &lista.url, sessao.origem())?;
        let resposta = envio.get(&url, sessao.cookie().valor()?)?;
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
            .context("Charset não suportado")?;
        let html = decodificar_resposta(resposta)?;
        conferir_unidade_publicada(&html, &unidade)?;
        let antes = alterar_leitura::ler_literal(&html, id)?;
        let plano = Plano {
            origem: instalacao.url_base().clone(),
            unidade,
            antes,
            ids,
            foto: foto_servida(&html)?,
        };
        anyhow::ensure!(foto_confere(&plano), "Foto diverge do DOM literal");
        if let Some(esperado) = aprovado {
            anyhow::ensure!(esperado == &plano, "Prévia obsoleta; nenhum envio");
        }
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let post = derivar_submissao(&EXCLUIR, &instalacao, &tela, Some(&plano.unidade), &[])?;
        anyhow::ensure!(
            post.nomes_dos_campos()
                == [
                    "hdnIdGrupoUnidade",
                    "aiesFotoGrupoExclusao",
                    "aiesExcluirGrupo"
                ],
            "Corpo inesperado"
        );
        let (_, query) = post.url().split_once('?').context("Action sem consulta")?;
        let consulta = ConsultaDoControlador::ler(query)?;
        let ids_action: Vec<_> = consulta.valores("id_grupo_unidade").collect();
        anyhow::ensure!(
            ids_action.is_empty() || ids_action == [id],
            "Action aponta outro grupo"
        );
        anyhow::ensure!(
            post.corpo().len() <= 8192,
            "Corpo excede transporte sintético"
        );
        (plano, post)
    };
    if aprovado.is_none() {
        return Ok(Resultado::Previa { plano });
    }
    let incerto = "Exclusão não confirmada; confira antes de repetir";
    let resposta =
        enviar_submissao_via(post, sessao.cookie(), |p, c| envio.post(p, c)).context(incerto)?;
    let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
        anyhow::bail!(incerto)
    };
    let local = redir.localizacao().context(incerto)?;
    let local_limpo = if sintetica {
        local
    } else {
        local.strip_suffix(&format!("#ID-{id}")).unwrap_or(local)
    };
    anyhow::ensure!(
        !local_limpo.contains(['#', '\\']) && local_limpo.bytes().all(|b| (33..=126).contains(&b)),
        "{incerto}"
    );
    let query = consulta_do_controlador(local_limpo, redir.url_do_envio()).context(incerto)?;
    anyhow::ensure!(
        ConsultaDoControlador::ler(query)
            .context(incerto)?
            .acao()
            .ok()
            == Some("grupo_unidade_listar"),
        "{incerto}"
    );
    let nova =
        reler_lista_publicada(sessao, colheita, &lista, &plano.unidade, envio).context(incerto)?;
    conferir_unidade_publicada(&nova.html, &plano.unidade).context(incerto)?;
    let (atuais, _) = ids_integrais(&nova.html).context(incerto)?;
    let esperados: Vec<_> = plano
        .ids
        .iter()
        .filter(|v| v.as_str() != id)
        .cloned()
        .collect();
    anyhow::ensure!(atuais == esperados, "{incerto}");
    Ok(Resultado::Excluido { plano })
}
