//! Catálogo fixo da hipótese sintética de inclusão de assuntos.
use super::{HASH, assuntos_pen3, campo_unico, campos_do_formulario};
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::criacao_processo::Criado;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const CATALOGO_SINTETICO: [(&str, &str); 2] = [
    ("21", "000.01 - Assunto de Ensaio"),
    ("022", "000.02 - Sugestão posterior"),
];

fn catalogo(instalacao: &Instalacao) -> Option<&'static [(&'static str, &'static str)]> {
    if assuntos_pen3::da_instalacao(instalacao) {
        Some(assuntos_pen3::CATALOGO)
    } else if instalacao.url_base() == "https://sei.test/sei" {
        Some(&CATALOGO_SINTETICO)
    } else {
        None
    }
}

pub(super) fn validar_lupa(
    instalacao: &Instalacao,
    id_base: &str,
    rotulo_base: &str,
    hdn: &str,
) -> Option<Vec<(String, String)>> {
    let mut partes = hdn.split('¥');
    let (id0, rot0) = partes.next()?.split_once('±')?;
    if id0 != id_base || rot0 != rotulo_base {
        return None;
    }
    let cat = catalogo(instalacao);
    let mut extras = Vec::new();
    for item in partes {
        let (id, rot) = item.split_once('±')?;
        let valido = cat.is_some_and(|c| c.iter().any(|(ci, cr)| *ci == id && *cr == rot));
        if !valido {
            return None;
        }
        extras.push((id.to_owned(), rot.to_owned()));
    }
    Some(extras)
}

fn redirecionar(instalacao: &Instalacao, criado: &Criado) -> Resposta {
    let acao = if assuntos_pen3::da_instalacao(instalacao) {
        "arvore_visualizar"
    } else {
        "procedimento_trabalhar"
    };
    Resposta::redirecionar(format!(
        "controlador.php?acao={acao}&id_procedimento={}&infra_hash={HASH}",
        criado.id_procedimento
    ))
}

pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    instalacao: &Instalacao,
) -> Resposta {
    let Some(catalogo) = catalogo(instalacao) else {
        return Resposta::nova(Estado::AcessoNegado);
    };
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if alvo.split_once('?').map_or(alvo, |(c, _)| c) != "/sei/controlador_ajax.php"
        || parametro_unico(alvo, "acao_ajax") != Some("assunto_auto_completar_RI1223")
        || parametro_unico(alvo, "infra_hash") != Some(HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(campos) = campos_do_formulario(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(termo) = campo_unico(&campos, "palavras_pesquisa") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campos.len() != 1 || termo.trim().is_empty() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let mut xml = String::from("<itens>");
    for (id, rotulo) in catalogo {
        if rotulo.starts_with(termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'/>",
                escapar(id),
                escapar(rotulo)
            )
            .expect("String");
        }
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "application/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

pub(super) fn eh_mutacao_unitaria(criado: &Criado, anterior: &str, pedido: &str) -> bool {
    if !pedido.is_empty()
        && criado.assuntos.iter().any(|alvo| {
            criado.assuntos.iter().any(|a| a.id != alvo.id)
                && criado
                    .assuntos
                    .iter()
                    .filter(|a| a.id != alvo.id)
                    .map(|a| format!("{}±{}", a.id, a.rotulo))
                    .collect::<Vec<_>>()
                    .join("¥")
                    == pedido
        })
    {
        return true;
    }
    let sufixo = if anterior.is_empty() {
        Some(pedido)
    } else {
        pedido
            .strip_prefix(anterior)
            .and_then(|restante| restante.strip_prefix('¥'))
    };
    sufixo.is_some_and(|item| !item.is_empty() && !item.contains('¥') && item.contains('±'))
}

/// Aceita apenas a exclusão integral de um ID, sem reordenar os remanescentes.
pub(super) fn alterar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    anterior: &str,
    pedido: &str,
) -> Resposta {
    let Some(catalogo) = catalogo(instalacao) else {
        return Resposta::nova(Estado::AcessoNegado);
    };
    if pedido.is_empty() {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let mut candidatos = criado.assuntos.iter().filter(|alvo| {
        criado
            .assuntos
            .iter()
            .filter(|a| a.id != alvo.id)
            .map(|a| format!("{}±{}", a.id, a.rotulo))
            .collect::<Vec<_>>()
            .join("¥")
            == pedido
    });
    let Some(alvo) = candidatos.next() else {
        return incluir(
            banco, instalacao, cenario, criado, anterior, pedido, catalogo,
        );
    };
    if candidatos.any(|outro| outro.id != alvo.id) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let quantidade = criado.assuntos.iter().filter(|a| a.id == alvo.id).count();
    match banco.execute(
        "DELETE FROM processo_criado_assunto WHERE id_assunto=?1
         AND id_processo IN (SELECT p.id FROM processo_criado p
             WHERE p.origem=?2 AND p.cenario=?3 AND p.id_procedimento=?4 AND p.nivel=?7
               AND p.especificacao=?5 AND p.observacoes=?6
               AND p.hipotese_id IS ?8 AND p.hipotese_nome IS ?9 AND p.id_tipo=?10
               AND EXISTS (SELECT 1 FROM processo_criado_assunto a
                           WHERE a.id_processo=p.id AND a.id_assunto<>?1)
               AND (SELECT COUNT(*) FROM processo_criado_assunto a
                    WHERE a.id_processo=p.id AND a.id_assunto=?1)=?11)",
        rusqlite::params![
            alvo.id,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.especificacao,
            criado.observacoes,
            criado.nivel,
            criado.hipotese_id,
            criado.hipotese_nome,
            criado.id_tipo,
            quantidade as i64
        ],
    ) {
        Ok(n) if n == quantidade => redirecionar(instalacao, criado),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn incluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    anterior: &str,
    pedido: &str,
    catalogo: &[(&str, &str)],
) -> Resposta {
    let separador = if anterior.is_empty() { "" } else { "¥" };
    let Some((id, rotulo)) = catalogo
        .iter()
        .copied()
        .find(|(id, rotulo)| pedido == format!("{anterior}{separador}{id}±{rotulo}"))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match banco.execute(
        "INSERT INTO processo_criado_assunto (id_processo,posicao,id_assunto,assunto)
         SELECT p.id, COALESCE((SELECT MAX(a.posicao)
           FROM processo_criado_assunto a WHERE a.id_processo=p.id),-1)+1, ?1, ?2
         FROM processo_criado p
         WHERE p.origem=?3 AND p.cenario=?4 AND p.id_procedimento=?5 AND p.nivel=?8
           AND p.especificacao=?6 AND p.observacoes=?7
           AND p.hipotese_id IS ?9 AND p.hipotese_nome IS ?10 AND p.id_tipo=?11
           AND NOT EXISTS (SELECT 1 FROM processo_criado_assunto a
             WHERE a.id_processo=p.id AND a.id_assunto=?1)",
        rusqlite::params![
            id,
            rotulo,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.especificacao,
            criado.observacoes,
            criado.nivel,
            criado.hipotese_id,
            criado.hipotese_nome,
            criado.id_tipo
        ],
    ) {
        Ok(1) => redirecionar(instalacao, criado),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
