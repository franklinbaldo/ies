//! Exclusão de grupo de envio por prévia e releitura independente.
use super::{
    Grupo, Linha, abrir_lista_com_colheita, alterar_leitura, conferir_unidade_publicada,
    ler_pagina, obter_da_lista, reuso::reler_lista_publicada,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, decodificar_atributo, derivar_submissao, derivar_submissao_com_action,
    enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;
use crate::transporte::{decodificar_resposta, sessao::ReferenciasDaSessao};
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};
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

const EXCLUIR_LISTA: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoUnidadeExcluir,
    formulario: "frmGrupoUnidadeLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraItemId",
        "hdnInfraItensSelecionados",
    ],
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
    // Comparador sintético publicado; não é credencial, assinatura ou campo SEI.
    foto: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum EstadoDaPrevia {
    Previa,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Previa {
    #[expect(dead_code, reason = "Campo exigido pela validação da desserialização")]
    estado: EstadoDaPrevia,
    plano: Plano,
}

pub(super) fn ler_previa(caminho: &std::path::Path) -> anyhow::Result<Plano> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(caminho)?
        .take(20_001)
        .read_to_end(&mut bytes)?;
    anyhow::ensure!(bytes.len() <= 20_000, "Prévia excede limite");
    let previa: Previa = serde_json::from_slice(&bytes).context("Arquivo não contém prévia")?;
    Ok(previa.plano)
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

#[derive(Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub(super) enum Resultado {
    Previa { plano: Plano },
    Excluido { plano: Plano },
}

fn preparar_lista(
    instalacao: &Instalacao,
    lista: &TelaAtual,
    unidade: &str,
    linha: &Linha,
) -> anyhow::Result<SubmissaoDerivada> {
    let [(ancora, chamada)] = linha.exclusao_inline.as_slice() else {
        anyhow::bail!("Exclusão individual não oferecida na linha");
    };
    let prefixo = format!("acaoExcluir('{}',", linha.item.id);
    anyhow::ensure!(
        ancora.strip_prefix("#ID-") == Some(linha.item.id.as_str())
            && chamada
                .strip_prefix(&prefixo)
                .is_some_and(|resto| resto.starts_with('\'') && resto.ends_with("');")),
        "Oferta de exclusão aponta outro grupo"
    );
    let dom = arvore(&lista.html);
    let form = localizar_formulario(&dom, EXCLUIR_LISTA.formulario)?;
    for nome in ["hdnInfraItemId", "hdnInfraItensSelecionados"] {
        let mut controles = form
            .descendentes()
            .filter(|n| n.atributo("name") == Some(nome));
        anyhow::ensure!(
            controles.next().is_some_and(|c| c.nome() == "input"
                && c.atributo("type") == Some("hidden")
                && c.atributo("value") == Some(""))
                && controles.next().is_none(),
            "Seleção de exclusão ausente, ambígua ou não vazia"
        );
    }
    let acao = crate::tela_html::javascript::url_de_exclusao_inline(&dom, EXCLUIR_LISTA.formulario)
        .context("Ação de exclusão individual ausente ou ambígua")?;
    let acao = decodificar_atributo(&acao);
    let (_, query) = acao
        .split_once('?')
        .context("Action de exclusão sem query")?;
    let consulta = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        consulta.acao() == Ok(AcaoDoSei::GrupoUnidadeExcluir.como_na_url())
            && consulta.acao_de_origem() == Ok(AcaoDoSei::GrupoUnidadeListar.como_na_url()),
        "Action de exclusão fora do catálogo"
    );
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&lista.mime)
        .context("Charset não suportado")?;
    Ok(derivar_submissao_com_action(
        &EXCLUIR_LISTA,
        instalacao,
        &TelaServida {
            url: &lista.url,
            html: &lista.html,
            codificacao,
        },
        Some(unidade),
        &[("hdnInfraItemId", &linha.item.id)],
        Some(&acao),
    )?)
}

pub(super) fn excluir_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    id: &str,
    aprovado: Option<&Plano>,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Resultado> {
    let confirmar_escrita = confirmar || aprovado.is_some();
    if confirmar_escrita {
        crate::origem_de_treinamento::exigir(
            crate::origem_de_treinamento::Escrita::GrupoEnvioExcluir,
            sessao.origem(),
        )?;
    }
    let sintetico = sessao.origem() == "https://sei.test/sei";
    let (unidade, instalacao, lista) =
        abrir_lista_com_colheita(sessao, unidade_esperada, colheita, envio)?;
    let (ids, linhas, lista) =
        super::todas::ids_e_pagina(&instalacao, sessao, &unidade, lista, id, colheita, envio)?;
    let linha = linhas
        .iter()
        .find(|l| l.item.id == id)
        .context("Grupo ausente")?;
    let (plano, post) = if sintetico {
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
    } else {
        let post = preparar_lista(&instalacao, &lista, &unidade, linha)?;
        let antes = obter_da_lista(sessao, &unidade, &lista.url, &linhas, id, envio)?;
        let plano = Plano {
            origem: instalacao.url_base().clone(),
            unidade,
            antes,
            ids,
            foto: String::new(),
        };
        if let Some(esperado) = aprovado {
            anyhow::ensure!(esperado == &plano, "Prévia obsoleta; nenhum envio");
        }
        (plano, post)
    };
    if !confirmar_escrita {
        return Ok(Resultado::Previa { plano });
    }
    let incerto = "Exclusão não confirmada; confira antes de repetir";
    let resposta =
        enviar_submissao_via(post, sessao.cookie(), |p, c| envio.post(p, c)).context(incerto)?;
    let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
        anyhow::bail!(incerto)
    };
    let local = redir.localizacao().context(incerto)?;
    let sem_frag = local.split_once('#').map_or(local, |(u, _)| u);
    anyhow::ensure!(
        !sem_frag.contains('\\') && local.bytes().all(|b| (33..=126).contains(&b)),
        "{incerto}"
    );
    let query = consulta_do_controlador(sem_frag, redir.url_do_envio()).context(incerto)?;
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
    let (legenda_nova, linhas_novas) = ler_pagina(&nova.html).context(incerto)?;
    let mut atuais: Vec<_> = if linhas_novas.len() == legenda_nova.total {
        linhas_novas.into_iter().map(|l| l.item.id).collect()
    } else {
        super::todas::ler_catalogo_completo(
            &instalacao,
            sessao,
            &plano.unidade,
            nova,
            colheita,
            envio,
        )
        .context(incerto)?
        .linhas
        .into_iter()
        .map(|l| l.item.id)
        .collect()
    };
    atuais.sort_unstable();
    let esperados: Vec<_> = plano
        .ids
        .iter()
        .filter(|v| v.as_str() != id)
        .cloned()
        .collect();
    anyhow::ensure!(atuais == esperados, "{incerto}");
    Ok(Resultado::Excluido { plano })
}
