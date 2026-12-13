//! Extração de linhas, ofertas e formulários de assinatura em `rel_bloco_protocolo_listar`.
use super::super::documentos::Foto as FotoObservada;
use super::EnvioDoControle;
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento::NumeroDocumento;
use crate::documento_assinar::tela::{
    ASSINAR_DOCUMENTO, CARGO, FORMA_DE_AUTENTICACAO, ORGAO, PELA_SENHA, SENHA, TelaDeAssinatura,
    USUARIO, conferir_tela_de_assinatura,
};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao,
    derivar_submissao_com_action, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte;
use anyhow::{Context as _, bail, ensure};
use serde::Serialize;
use std::collections::HashSet;

const OPERACAO_ABRIR_MODAL: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoAssinar,
    formulario: "frmRelBlocoProtocoloLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraNroItens",
        "hdnInfraItemId",
        "hdnInfraItens",
        "hdnInfraItensHash",
        "hdnInfraItensSelecionados",
        "hdnInfraSelecoes",
        "hdnInfraPaginaAtual",
        "hdnInfraHashCriterios",
    ],
    campos_ocultos_reescritos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_usuario: &["txtPalavrasPesquisaRelBlocoProtocolo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "PEN1/SEI 5.0: POST em frmRelBlocoProtocoloLista apenas abre o modal frmAssinaturas sem assinar",
    },
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct LinhaAssinatura {
    pub(super) documento: String,
    pub(super) processo: String,
    pub(super) id_documento: String,
    pub(super) assinaturas: Vec<String>,
}

pub(super) fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn texto_limpo(el: Elemento<'_>) -> String {
    el.texto()
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn assinaturas_da_celula(celula: Elemento<'_>) -> Vec<String> {
    let rotulos: Vec<String> = celula
        .descendentes()
        .filter(|n| {
            n.atributo("class")
                .is_some_and(|c| c.split_whitespace().any(|cls| cls == "divRotuloItemCelula"))
        })
        .map(texto_limpo)
        .filter(|s| !s.is_empty())
        .collect();
    if !rotulos.is_empty() {
        return rotulos;
    }
    let bruto = texto_limpo(celula);
    if bruto.is_empty() {
        Vec::new()
    } else {
        vec![bruto]
    }
}

pub(super) fn extrair_linhas(
    foto: &FotoObservada,
    bloco: &str,
) -> anyhow::Result<Vec<LinhaAssinatura>> {
    let dom = arvore(&foto.html);
    let tabela = dom
        .com_id("tblProtocolosBlocos")
        .next()
        .context("TabelaDeProtocolosAusente")?;
    let mut headers = None;
    let mut trs = Vec::new();
    for tr in tabela.elementos("tr") {
        let th: Vec<_> = tr.filhos().filter(|n| n.nome() == "th").collect();
        if !th.is_empty() {
            headers = Some(th.into_iter().map(texto_limpo).collect::<Vec<_>>());
            continue;
        }
        let td: Vec<_> = tr.filhos().filter(|n| n.nome() == "td").collect();
        if !td.is_empty() {
            trs.push(td);
        }
    }
    let headers = headers.context("CabecalhoDoBlocoInvalido")?;
    let col_assinaturas = headers.iter().position(|h| h == "Assinaturas");
    ensure!(trs.len() == foto.detalhe.itens.len(), "LinhasDivergentes");
    let mut linhas = Vec::with_capacity(trs.len());
    for (idx, (item, td)) in foto.detalhe.itens.iter().zip(trs).enumerate() {
        let documento = item
            .documento
            .as_deref()
            .filter(|d| !d.is_empty())
            .context("ItemSemNumeroDocumento")?;
        let mut id_documento = item.id_documento.clone();
        if id_documento.is_none() {
            let chk_name = format!("chkInfraItem{idx}");
            if let Some(val) = td[0]
                .descendentes()
                .find(|n| n.nome() == "input" && n.atributo("name") == Some(chk_name.as_str()))
                .and_then(|n| n.atributo("value"))
                && let Some((id, b)) = val.split_once('-')
                && b == bloco
                && decimal(id)
            {
                id_documento = Some(id.to_owned());
            }
        }
        let id_documento = id_documento
            .filter(|id| decimal(id))
            .context("IdDocumentoNaoIdentificadoNoBloco")?;
        let assinaturas = col_assinaturas
            .and_then(|col| td.get(col).copied())
            .map(assinaturas_da_celula)
            .unwrap_or_default();
        linhas.push(LinhaAssinatura {
            documento: documento.to_owned(),
            processo: item.processo.clone(),
            id_documento,
            assinaturas,
        });
    }
    Ok(linhas)
}

fn validar_url_assinatura_bloco(
    instalacao: &Instalacao,
    url_tela: &str,
    href: &str,
    bloco: &str,
    id_documento_esperado: Option<&str>,
) -> anyhow::Result<String> {
    ensure!(
        href.starts_with("controlador.php?")
            && href.bytes().all(|b| (33..=126).contains(&b))
            && !href.contains(['#', '\\', '\'']),
        "LinkDeAssinaturaInvalido"
    );
    let (_, query) = href.split_once('?').context("LinkDeAssinaturaSemQuery")?;
    let q = ConsultaDoControlador::ler(query)?;
    ensure!(
        q.acao() == Ok(AcaoDoSei::DocumentoAssinar.como_na_url()),
        "AcaoDeAssinaturaInvalida"
    );
    let hash = q.unico("infra_hash")?;
    ensure!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "InfraHashDeAssinaturaInvalido"
    );
    let mut blocos = q.valores("id_bloco");
    let primeiro_bloco = blocos.next();
    ensure!(
        primeiro_bloco == Some(bloco) && blocos.all(|b| b == bloco),
        "BlocoDoLinkDeAssinaturaDivergente"
    );
    if let Some(esperado) = id_documento_esperado {
        ensure!(
            q.unico("id_documento") == Ok(esperado),
            "DocumentoDoLinkDeAssinaturaDivergente"
        );
    }
    let base = url_tela.split_once('?').map_or(url_tela, |(a, _)| a);
    let (pasta, _) = base.rsplit_once('/').context("UrlDetalheSemBarra")?;
    let completa = format!("{pasta}/{href}");
    let (host, caminho) = completa
        .strip_prefix("https://")
        .and_then(|r| r.split_once('?'))
        .and_then(|(a, _)| a.split_once('/'))
        .context("UrlAssinaturaInvalida")?;
    ensure!(
        instalacao.autoriza_controlador(host, caminho),
        "UrlAssinaturaForaDaInstalacao"
    );
    Ok(completa)
}

pub(super) fn extrair_links_individuais(
    html: &HtmlServido,
    instalacao: &Instalacao,
    url_tela: &str,
    bloco: &str,
    linhas: &[LinhaAssinatura],
) -> anyhow::Result<Vec<Option<String>>> {
    let dom = arvore(html);
    let mut saida = vec![None; linhas.len()];
    for script in dom.elementos("script") {
        let conteudo = script.texto();
        for bruto in conteudo.lines() {
            let linha = bruto.trim();
            let Some((antes, depois)) = linha.split_once("=\"") else {
                continue;
            };
            let Some(href) = depois.strip_suffix("\";") else {
                continue;
            };
            let href = href.replace("&amp;", "&");
            if let Some(rest) = antes.strip_prefix("arrLinkAssinatura[")
                && let Some(idx_str) = rest.strip_suffix(']')
                && let Ok(idx) = idx_str.parse::<usize>()
                && let Some(alvo) = linhas.get(idx)
            {
                let url = validar_url_assinatura_bloco(
                    instalacao,
                    url_tela,
                    &href,
                    bloco,
                    Some(&alvo.id_documento),
                )?;
                if saida[idx].is_some() {
                    bail!("LinkDeAssinaturaDuplicado");
                }
                saida[idx] = Some(url);
            }
        }
    }
    Ok(saida)
}

pub(super) fn extrair_action_modal(
    html: &HtmlServido,
    instalacao: &Instalacao,
    url_tela: &str,
    bloco: &str,
) -> anyhow::Result<Option<String>> {
    let dom = arvore(html);
    let _ = localizar_formulario(&dom, "frmRelBlocoProtocoloLista")?;
    let tem_btn_assinar = dom
        .com_id("btnAssinar")
        .any(|n| n.atributo("onclick") == Some("acaoAssinaturaMultipla();"));
    let mut encontrou: Option<String> = None;
    let mut dentro_multipla = false;
    let mut viu_chave = false;
    let mut profundidade: i32 = 0;
    let mut funcoes = 0usize;
    for script in dom.elementos("script") {
        let conteudo = script.texto();
        for bruto in conteudo.lines() {
            let linha = bruto.trim();
            if !dentro_multipla {
                if linha.starts_with("function acaoAssinaturaMultipla(") {
                    funcoes += 1;
                    ensure!(funcoes == 1, "ActionDeAssinaturaMultiplaDuplicada");
                    dentro_multipla = true;
                    viu_chave = linha.contains('{');
                    profundidade = linha.bytes().filter(|&b| b == b'{').count() as i32
                        - linha.bytes().filter(|&b| b == b'}').count() as i32;
                    if viu_chave && profundidade <= 0 {
                        dentro_multipla = false;
                        profundidade = 0;
                    }
                }
                continue;
            }
            if let Some(depois) = linha
                .strip_prefix("document.getElementById('frmRelBlocoProtocoloLista').action=")
                .or_else(|| {
                    linha.strip_prefix(
                        "document.getElementById(\"frmRelBlocoProtocoloLista\").action=",
                    )
                })
            {
                let depois = depois.trim();
                let href = depois
                    .strip_prefix('\'')
                    .and_then(|s| s.strip_suffix("';"))
                    .or_else(|| depois.strip_prefix('"').and_then(|s| s.strip_suffix("\";")));
                if let Some(href) = href {
                    let href = href.replace("&amp;", "&");
                    if href.starts_with("controlador.php?acao=documento_assinar") {
                        ensure!(encontrou.is_none(), "ActionDeAssinaturaMultiplaDuplicada");
                        encontrou = Some(href);
                    }
                }
            }
            if linha.contains('{') {
                viu_chave = true;
            }
            profundidade += linha.bytes().filter(|&b| b == b'{').count() as i32
                - linha.bytes().filter(|&b| b == b'}').count() as i32;
            if viu_chave && profundidade <= 0 {
                dentro_multipla = false;
                profundidade = 0;
            }
        }
    }
    match (tem_btn_assinar, encontrou) {
        (true, Some(href)) => {
            validar_url_assinatura_bloco(instalacao, url_tela, &href, bloco, None)?;
            Ok(Some(href))
        }
        (false, None) => Ok(None),
        _ => bail!("OfertaDeAssinaturaNoBlocoInconsistente"),
    }
}

pub(super) fn selecionar_alvos(
    linhas: &[LinhaAssinatura],
    pedidos: &[NumeroDocumento],
) -> anyhow::Result<Vec<usize>> {
    if pedidos.is_empty() {
        return Ok((0..linhas.len()).collect());
    }
    let mut indices = Vec::with_capacity(pedidos.len());
    let mut vistos = HashSet::new();
    for num in pedidos {
        ensure!(
            vistos.insert(num.as_str()),
            "DocumentoDuplicadoNosArgumentos"
        );
        let matches: Vec<_> = linhas
            .iter()
            .enumerate()
            .filter(|(_, l)| l.documento == num.as_str())
            .map(|(i, _)| i)
            .collect();
        let [idx] = matches.as_slice() else {
            if matches.is_empty() {
                bail!("DocumentoNaoEncontradoNoBloco");
            }
            bail!("DocumentoAmbiguoNoBloco");
        };
        indices.push(*idx);
    }
    Ok(indices)
}

pub(super) fn assinatura_do_usuario(rotulo: &str, assinante: &str) -> bool {
    rotulo == assinante || rotulo.starts_with(&format!("{assinante} / "))
}

pub(super) fn obter_tela_assinatura_modal<V: EnvioDoControle>(
    foto: &FotoObservada,
    bloco: &str,
    action_relativa: &str,
    ids_bloco: &[&str],
    cookie: &str,
    envio: &mut V,
) -> anyhow::Result<(String, HtmlServido, String)> {
    let codificacao = foto.codificacao.context("CharsetDoDetalheNaoSuportado")?;
    let (item_id, itens_selecionados) = if let [unico] = ids_bloco {
        (format!("{unico}-{bloco}"), String::new())
    } else {
        let joined = ids_bloco
            .iter()
            .map(|id| format!("{id}-{bloco}"))
            .collect::<Vec<_>>()
            .join(",");
        (String::new(), joined)
    };
    let submissao = derivar_submissao_com_action(
        &OPERACAO_ABRIR_MODAL,
        &foto.instalacao,
        &TelaServida {
            url: &foto.url,
            html: &foto.html,
            codificacao,
        },
        Some(&foto.unidade),
        &[
            ("hdnInfraItemId", item_id.as_str()),
            ("hdnInfraItensSelecionados", itens_selecionados.as_str()),
            ("txtPalavrasPesquisaRelBlocoProtocolo", ""),
        ],
        Some(action_relativa),
    )?;
    let url = submissao.url().to_owned();
    let resposta = envio.post(submissao, cookie)?.resposta;
    let mime = resposta.mime.clone();
    let html = transporte::decodificar_resposta(resposta)?;
    Ok((url, html, mime))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn derivar_post_assinatura(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    unidade: &str,
    tela: &TelaDeAssinatura,
    cargo: &str,
    senha: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let codificacao =
        crate::pagina_do_controle::codificacao_da_tela(mime).context("CharsetAssinatura")?;
    let servida = TelaServida {
        url,
        html,
        codificacao,
    };
    let campos = [
        (FORMA_DE_AUTENTICACAO, PELA_SENHA),
        (ORGAO, tela.orgao.as_str()),
        (USUARIO, tela.assinante.as_str()),
        (CARGO, cargo),
        (SENHA, senha),
    ];
    Ok(derivar_submissao(
        &ASSINAR_DOCUMENTO,
        instalacao,
        &servida,
        Some(unidade),
        &campos,
    )?)
}

pub(super) fn ler_tela_por_get<V: EnvioDoControle>(
    url: &str,
    id_documento: &str,
    cookie: &str,
    envio: &mut V,
) -> anyhow::Result<(HtmlServido, String, TelaDeAssinatura)> {
    let resposta = envio.get(url, cookie)?;
    let mime = resposta.mime.clone();
    let html = transporte::decodificar_resposta(resposta)?;
    let tela = conferir_tela_de_assinatura(&html, id_documento)?;
    Ok((html, mime, tela))
}
