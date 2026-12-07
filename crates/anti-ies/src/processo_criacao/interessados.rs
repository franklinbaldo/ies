//! Catálogo fixo da hipótese sintética de alteração; não deriva ofertas do pedido.
use super::{HASH, campo_unico, campos_do_formulario};
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::criacao_processo::Criado;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

const CATALOGO: [(&str, &str); 4] = [
    ("021", "Entidade & <A> + %"),
    ("21", "Entidade & <A> + %"),
    ("020", "Entidade distinta"),
    ("022", "Entidade sentinela"),
];

pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    instalacao: &Instalacao,
) -> Resposta {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if alvo.split_once('?').map_or(alvo, |(c, _)| c) != "/sei/controlador_ajax.php"
        || parametro_unico(alvo, "acao_ajax") != Some("contato_auto_completar_contexto_RI1225")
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
    let normalizar = |texto: &str| {
        texto
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let termo = normalizar(termo);
    let mut xml = String::from("<itens>");
    for (id, nome) in CATALOGO {
        if normalizar(nome).contains(&termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'/>",
                escapar(id),
                escapar(nome)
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

/// O wire novo precisa ser exatamente o anterior acrescido de um par oferecido.
pub(super) fn acrescimo(anterior: &str, pedido: &str) -> Option<(&'static str, &'static str)> {
    let separador = if anterior.is_empty() { "" } else { "¥" };
    CATALOGO
        .into_iter()
        .find(|(id, nome)| pedido == format!("{anterior}{separador}{id}±{nome}"))
}

pub(super) fn incluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    id: &str,
    nome: &str,
) -> Resposta {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::AcessoNegado);
    }
    match banco.execute(
        "INSERT INTO processo_criado_interessado (id_processo,posicao,id_interessado,nome)
         SELECT p.id, COALESCE((SELECT MAX(i.posicao)
           FROM processo_criado_interessado i WHERE i.id_processo=p.id),-1)+1, ?1, ?2
         FROM processo_criado p
         WHERE p.origem=?3 AND p.cenario=?4 AND p.id_procedimento=?5 AND p.nivel=?8
           AND p.especificacao=?6 AND p.observacoes=?7
           AND p.hipotese_id IS ?9 AND p.hipotese_nome IS ?10 AND p.id_tipo=?11
           AND NOT EXISTS (SELECT 1 FROM processo_criado_interessado i
             WHERE i.id_processo=p.id AND i.id_interessado=?1)",
        rusqlite::params![
            id,
            nome,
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
        Ok(1) => Resposta::redirecionar(format!(
            "controlador.php?acao=procedimento_trabalhar&id_procedimento={}&infra_hash={HASH}",
            criado.id_procedimento
        )),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acrescimo_preserva_prefixo_e_catalogo() {
        let anterior = "21±Entidade & <A> + %¥020±Entidade distinta";
        assert_eq!(
            acrescimo(anterior, &format!("{anterior}¥022±Entidade sentinela")),
            Some(("022", "Entidade sentinela"))
        );
        assert_eq!(
            acrescimo("", "022±Entidade sentinela"),
            Some(("022", "Entidade sentinela"))
        );
        for pedido in [
            "022±Entidade sentinela",
            "21±Entidade & <A> + %",
            "21±Entidade & <A> + %¥020±Entidade distinta¥022±Falso",
            "21±Entidade & <A> + %¥020±Entidade distinta¥999±Entidade sentinela",
        ] {
            assert_eq!(acrescimo(anterior, pedido), None);
        }
    }
}
