//! Regras de edição cadastral estendida para `ies documento alterar`.
use super::super::ler_hipotese_selecionada;
use super::{PropriedadesLidas, cadastro_do_documento};
use crate::dominio::{NivelDeAcesso, NivelDeCriacao};
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::visao_do_controle::EnvioHttps;
use anyhow::{Context, bail, ensure};
use serde_json::{Map, Value};

pub(super) struct PedidoAlteracao<'a> {
    pub(super) descricao: Option<&'a str>,
    pub(super) observacao: Option<String>,
    pub(super) nome_arvore: Option<&'a str>,
    pub(super) numero: Option<&'a str>,
    pub(super) data: Option<String>,
    pub(super) nivel: Option<NivelDeCriacao>,
    pub(super) hipotese_legal: Option<&'a str>,
    pub(super) participantes: super::participantes::PedidoParticipantes<'a>,
}

pub(super) struct Alvos<'a> {
    pub(super) pedido: PedidoAlteracao<'a>,
    pub(super) id_hipotese_resolvida: Option<String>,
    pub(super) nivel_pedido_texto: Option<String>,
    pub(super) participantes: super::participantes::PlanoParticipantes,
}

pub(super) fn normalizar_quebras(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

pub(super) fn normalizar_espacos(texto: &str) -> String {
    texto
        .replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn formatar_nivel(nivel: NivelDeAcesso, hipotese: Option<&(String, String)>) -> String {
    match (nivel, hipotese) {
        (NivelDeAcesso::Restrito, Some((id, nome))) => {
            format!("{}#{id}#{}", nivel.como_texto(), normalizar_espacos(nome))
        }
        _ => nivel.como_texto().to_owned(),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Recebe todas as dimensões opcionais de alteração cadastral do documento"
)]
pub(super) fn validar_pedido<'a>(
    descricao: Option<&'a str>,
    observacao: Option<&'a str>,
    nome_arvore: Option<&'a str>,
    numero: Option<&'a str>,
    data: Option<crate::unidade_retornos::DataCivil>,
    nivel: Option<NivelDeCriacao>,
    hipotese_legal: Option<&'a str>,
    participantes_args: &'a super::participantes::AlterarParticipantesArgs,
) -> anyhow::Result<PedidoAlteracao<'a>> {
    if let Some(d) = descricao {
        ensure!(!d.as_bytes().contains(&0), "DescricaoDeDocumentoInvalida");
    }
    if let Some(n) = nome_arvore {
        ensure!(!n.as_bytes().contains(&0), "NomeArvoreDeDocumentoInvalido");
    }
    if let Some(num) = numero {
        ensure!(!num.as_bytes().contains(&0), "NumeroDeDocumentoInvalido");
    }
    let obs = if let Some(o) = observacao {
        ensure!(!o.as_bytes().contains(&0), "ObservacaoDeDocumentoInvalida");
        Some(normalizar_quebras(o))
    } else {
        None
    };
    match (nivel, hipotese_legal) {
        (Some(NivelDeCriacao::Restrito), None) => bail!("NivelRestritoSemHipotese"),
        (Some(NivelDeCriacao::Publico), Some(_)) => bail!("HipoteseExigeNivelRestrito"),
        _ => {}
    }
    let participantes = super::participantes::PedidoParticipantes::de_args(participantes_args)?;
    Ok(PedidoAlteracao {
        descricao,
        observacao: obs,
        nome_arvore,
        numero,
        data: data.map(|d| d.to_string()),
        nivel,
        hipotese_legal,
        participantes,
    })
}

pub(super) fn precisa_alterar(
    pedido: &PedidoAlteracao<'_>,
    antes: &PropriedadesLidas,
    nivel_anterior: &str,
) -> (bool, Option<String>) {
    let nivel_pedido = match (pedido.nivel, pedido.hipotese_legal) {
        (Some(NivelDeCriacao::Publico), _) => Some("publico".to_owned()),
        (Some(NivelDeCriacao::Restrito), Some(h)) => {
            let texto = match h.split_once('#') {
                Some((id, nome)) => format!("restrito#{id}#{}", normalizar_espacos(nome)),
                None => format!("restrito#{h}"),
            };
            Some(texto)
        }
        _ => None,
    };
    let mudou_desc = pedido
        .descricao
        .is_some_and(|d| d != antes.descricao.as_str());
    let obs_antes = normalizar_quebras(&antes.observacoes);
    let mudou_obs = pedido
        .observacao
        .as_deref()
        .is_some_and(|o| o != obs_antes.as_str());
    let mudou_nome = pedido
        .nome_arvore
        .is_some_and(|n| n != antes.nome_na_arvore.as_str());
    let mudou_numero = pedido
        .numero
        .is_some_and(|n| Some(n) != antes.numero.as_deref());
    let mudou_data = pedido
        .data
        .as_deref()
        .is_some_and(|d| Some(d) != antes.data.as_deref());
    let mudou_nivel = nivel_pedido.as_deref().is_some_and(|n| n != nivel_anterior);
    (
        mudou_desc || mudou_obs || mudou_nome || mudou_numero || mudou_data || mudou_nivel,
        nivel_pedido,
    )
}

pub(super) fn preparar_nivel(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    documento: &str,
    processo: &str,
    pedido: &PedidoAlteracao<'_>,
) -> anyhow::Result<Option<String>> {
    let Some(nivel) = pedido.nivel else {
        return Ok(None);
    };
    let dom = arvore(tela.html);
    let form = cadastro_do_documento(&dom, documento, processo)?;
    let (radio_id, radio_valor) = match nivel {
        NivelDeCriacao::Publico => ("optPublico", "0"),
        NivelDeCriacao::Restrito => ("optRestrito", "1"),
    };
    let radios: Vec<_> = form
        .elementos("input")
        .filter(|no| {
            no.atributo("name") == Some("rdoNivelAcesso")
                && no.atributo("value") == Some(radio_valor)
        })
        .collect();
    ensure!(
        matches!(
            radios.as_slice(),
            [no] if no.atributo("id") == Some(radio_id)
                && no.atributo("type") == Some("radio")
                && !no.presente("disabled")
        ),
        "NivelDeAcessoNaoOferecido"
    );
    let selects: Vec<_> = form.com_id("selHipoteseLegal").collect();
    let [select] = selects.as_slice() else {
        bail!("SeletorHipoteseLegalAusente");
    };
    ensure!(
        select.nome() == "select" && select.atributo("name") == Some("selHipoteseLegal"),
        "SeletorHipoteseLegalInvalido"
    );
    if nivel == NivelDeCriacao::Restrito {
        ensure!(!select.presente("disabled"), "NivelDeAcessoNaoOferecido");
        let mut consultas = 0u32;
        let id = crate::processo_criar_hipotese::resolver(
            rede,
            instalacao,
            tela,
            cookie,
            &mut consultas,
            pedido.hipotese_legal,
        )?;
        return Ok(Some(id));
    }
    Ok(None)
}

pub(super) fn aplicar_campo_texto<'a>(
    no: Elemento<'a>,
    nome: &str,
    alvos: &Alvos<'_>,
) -> anyhow::Result<Option<String>> {
    match nome {
        "txtDescricao" => {
            let alvo = alvos.pedido.descricao;
            if let Some(d) = alvo {
                let limite: usize = no
                    .atributo("maxlength")
                    .context("LimiteDaDescricaoAusente")?
                    .parse()?;
                ensure!(
                    !d.as_bytes().contains(&0) && d.encode_utf16().count() <= limite,
                    "DescricaoDeDocumentoInvalida"
                );
                return Ok(Some(d.to_owned()));
            }
            Ok(Some(no.atributo("value").unwrap_or_default().to_owned()))
        }
        "txtNomeArvore" => {
            if let Some(n) = alvos.pedido.nome_arvore {
                let limite: usize = no.atributo("maxlength").map_or(Ok(50usize), str::parse)?;
                ensure!(
                    !n.as_bytes().contains(&0) && n.encode_utf16().count() <= limite,
                    "NomeArvoreDeDocumentoInvalido"
                );
                return Ok(Some(n.to_owned()));
            }
            Ok(Some(no.atributo("value").unwrap_or_default().to_owned()))
        }
        "txtNumero" => {
            if let Some(num) = alvos.pedido.numero {
                let limite: usize = no.atributo("maxlength").map_or(Ok(50usize), str::parse)?;
                ensure!(
                    !num.as_bytes().contains(&0) && num.encode_utf16().count() <= limite,
                    "NumeroDeDocumentoInvalido"
                );
                return Ok(Some(num.to_owned()));
            }
            Ok(Some(no.atributo("value").unwrap_or_default().to_owned()))
        }
        "txtDataElaboracao" => {
            if let Some(data) = &alvos.pedido.data {
                return Ok(Some(data.clone()));
            }
            Ok(Some(no.atributo("value").unwrap_or_default().to_owned()))
        }
        _ => Ok(None),
    }
}

pub(super) fn aplicar_textarea(
    no: Elemento<'_>,
    nome: &str,
    alvos: &Alvos<'_>,
) -> anyhow::Result<String> {
    if nome == "txaObservacoes"
        && let Some(o) = &alvos.pedido.observacao
    {
        ensure!(
            !o.as_bytes().contains(&0) && o.encode_utf16().count() <= 1000,
            "ObservacaoDeDocumentoInvalida"
        );
        return Ok(o.replace('\n', "\r\n"));
    }
    Ok(normalizar_quebras(&no.texto()).replace('\n', "\r\n"))
}

pub(super) fn ajustar_nivel_e_hipotese(
    form: Elemento<'_>,
    campos: &mut Vec<(String, String)>,
    alvos: &Alvos<'_>,
) {
    let Some(nivel) = alvos.pedido.nivel else {
        return;
    };
    campos.retain(|(nome, _)| nome != "rdoNivelAcesso" && nome != "selHipoteseLegal");
    match nivel {
        NivelDeCriacao::Publico => {
            campos.push(("rdoNivelAcesso".to_owned(), "0".to_owned()));
            let tem_null = form.com_id("selHipoteseLegal").next().is_some_and(|sel| {
                sel.elementos("option")
                    .any(|o| o.atributo("value") == Some("null") && !o.presente("disabled"))
            });
            if tem_null {
                campos.push(("selHipoteseLegal".to_owned(), "null".to_owned()));
            }
        }
        NivelDeCriacao::Restrito => {
            campos.push(("rdoNivelAcesso".to_owned(), "1".to_owned()));
            if let Some(id) = &alvos.id_hipotese_resolvida {
                campos.push(("selHipoteseLegal".to_owned(), id.clone()));
            }
        }
    }
}

pub(super) fn conferir_releitura_estendida(
    mut antes: PropriedadesLidas,
    mut depois: PropriedadesLidas,
    nova_html: &HtmlServido,
    (processo, documento): (&str, &str),
    antes_hipotese: Option<&(String, String)>,
    alvos: &Alvos<'_>,
    incerta: &'static str,
) -> anyhow::Result<()> {
    antes.observacoes = normalizar_quebras(&antes.observacoes);
    depois.observacoes = normalizar_quebras(&depois.observacoes);
    if let Some(d) = alvos.pedido.descricao {
        d.clone_into(&mut antes.descricao);
    }
    if let Some(o) = &alvos.pedido.observacao {
        o.clone_into(&mut antes.observacoes);
    }
    if let Some(n) = alvos.pedido.nome_arvore {
        n.clone_into(&mut antes.nome_na_arvore);
    }
    if let Some(num) = alvos.pedido.numero {
        antes.numero = Some(num.to_owned());
    }
    if let Some(data) = &alvos.pedido.data {
        antes.data = Some(data.clone());
    }
    if let Some(nivel) = alvos.pedido.nivel {
        antes.nivel_de_acesso = nivel.como_acesso();
    }
    super::participantes::aplicar_esperado_na_releitura(&mut antes, &alvos.participantes);
    ensure!(antes == depois, "{incerta}");
    let depois_hipotese =
        ler_hipotese_selecionada(nova_html, documento, processo).context(incerta)?;
    match (alvos.pedido.nivel, &alvos.nivel_pedido_texto) {
        (Some(NivelDeCriacao::Publico), _) => ensure!(depois_hipotese.is_none(), "{incerta}"),
        (Some(NivelDeCriacao::Restrito), Some(esperado)) => {
            let obtido = formatar_nivel(depois.nivel_de_acesso, depois_hipotese.as_ref());
            ensure!(obtido == *esperado, "{incerta}");
        }
        (None, _) => {
            let antes_norm = antes_hipotese.map(|(id, n)| (id.clone(), normalizar_espacos(n)));
            let depois_norm = depois_hipotese.map(|(id, n)| (id, normalizar_espacos(&n)));
            ensure!(antes_norm == depois_norm, "{incerta}");
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn montar_json(
    mapa: &mut Map<String, Value>,
    antes: &PropriedadesLidas,
    nivel_anterior: &str,
    alvos: &Alvos<'_>,
) {
    if let Some(d) = alvos.pedido.descricao {
        mapa.insert(
            "descricao_anterior".into(),
            Value::String(antes.descricao.clone()),
        );
        mapa.insert("descricao".into(), Value::String(d.to_owned()));
    }
    if let Some(o) = &alvos.pedido.observacao {
        mapa.insert(
            "observacao_anterior".into(),
            Value::String(normalizar_quebras(&antes.observacoes)),
        );
        mapa.insert("observacao".into(), Value::String(o.clone()));
    }
    if let Some(n) = alvos.pedido.nome_arvore {
        mapa.insert(
            "nome_arvore_anterior".into(),
            Value::String(antes.nome_na_arvore.clone()),
        );
        mapa.insert("nome_arvore".into(), Value::String(n.to_owned()));
    }
    if let Some(num) = alvos.pedido.numero {
        mapa.insert(
            "numero_documento_anterior".into(),
            Value::String(antes.numero.clone().unwrap_or_default()),
        );
        mapa.insert("numero_documento".into(), Value::String(num.to_owned()));
    }
    if let Some(data) = &alvos.pedido.data {
        mapa.insert(
            "data_anterior".into(),
            Value::String(antes.data.clone().unwrap_or_default()),
        );
        mapa.insert("data".into(), Value::String(data.clone()));
    }
    if let Some(nivel_pedido) = &alvos.nivel_pedido_texto {
        mapa.insert(
            "nivel_anterior".into(),
            Value::String(nivel_anterior.to_owned()),
        );
        mapa.insert("nivel".into(), Value::String(nivel_pedido.clone()));
    }
    super::participantes::montar_json(mapa, antes, &alvos.participantes);
}
