use std::fmt::Write as _;

use time::{PrimitiveDateTime, macros::format_description};

use crate::historico_processo::{AndamentosLidos, TipoDoHistorico};
use crate::processo::{Andamento, NumeroProcesso};

fn mais_recente(itens: &[Andamento]) -> Option<&Andamento> {
    let minutos = format_description!("[day]/[month]/[year] [hour]:[minute]");
    let segundos = format_description!("[day]/[month]/[year] [hour]:[minute]:[second]");
    let mut recente: Option<(PrimitiveDateTime, &Andamento)> = None;
    for item in itens {
        let data = PrimitiveDateTime::parse(&item.ocorrido_em, segundos)
            .or_else(|_| PrimitiveDateTime::parse(&item.ocorrido_em, minutos))
            .ok()?;
        if recente.is_none_or(|(anterior, _)| data > anterior) {
            recente = Some((data, item));
        }
    }
    recente.map(|(_, item)| item)
}

pub(super) fn resumo<'a>(
    texto: &mut String,
    nup: &NumeroProcesso,
    lidos: &'a AndamentosLidos,
) -> Option<&'a Andamento> {
    let recente = mais_recente(&lidos.itens);
    if let Some(item) = recente {
        let _ = write!(
            texto,
            "\nÚltimo andamento lido: {} · {} · {}",
            item.ocorrido_em,
            item.unidade.as_deref().unwrap_or("unidade não publicada"),
            item.descricao
        );
    } else if !lidos.itens.is_empty() {
        texto.push_str(
            "\n! Data em formato desconhecido no histórico. Consulte os andamentos abaixo.",
        );
    }
    if lidos.tipo == TipoDoHistorico::Resumido
        && crate::saida::identificador_em_comando(nup.as_str())
    {
        let _ = write!(
            texto,
            "\nConsultar histórico completo e remessas: ies processo {} --andamentos-completos",
            nup.as_str()
        );
    }
    recente
}
