//! Persistência e validação de interessados, destinatários e assuntos em `documento_alterar`.
use crate::Estado;
use crate::protocolo_sintetico::CONTATOS_RI1225;
use iesei::documentos_simulados::participantes::{ItemCadastro, ParticipantesDocumento};
use iesei::instalacao::Instalacao;

fn validar_lupa(
    bruto: &str,
    valido: impl Fn(&str, &str) -> bool,
) -> Result<Vec<ItemCadastro>, Estado> {
    if bruto.is_empty() {
        return Ok(Vec::new());
    }
    let mut itens = Vec::new();
    for parte in bruto.split('¥') {
        let Some((id, rotulo)) = parte.split_once('±') else {
            return Err(Estado::RequisicaoInvalida);
        };
        if id.is_empty() || rotulo.is_empty() || !valido(id, rotulo) {
            return Err(Estado::RequisicaoInvalida);
        }
        if itens
            .iter()
            .any(|existente: &ItemCadastro| existente.id == id)
        {
            return Err(Estado::RequisicaoInvalida);
        }
        itens.push(ItemCadastro {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
        });
    }
    Ok(itens)
}

fn catalogo_contatos(instalacao: &Instalacao, id: &str, rotulo: &str) -> bool {
    instalacao.url_base() == "https://sei.test/sei"
        && CONTATOS_RI1225
            .iter()
            .any(|(ci, cr)| *ci == id && *cr == rotulo)
}

fn catalogo_assuntos(instalacao: &Instalacao, id: &str, rotulo: &str) -> bool {
    instalacao.url_base() == "https://sei.test/sei"
        && crate::processo_criacao::ASSUNTOS_SINTETICOS
            .iter()
            .any(|(ci, cr)| *ci == id && *cr == rotulo)
}

pub(super) fn ler_enviados(
    instalacao: &Instalacao,
    campo: &impl Fn(&str) -> Option<String>,
    anteriores: &ParticipantesDocumento,
) -> Result<ParticipantesDocumento, Estado> {
    if !campo("txtRemetente").unwrap_or_default().is_empty()
        || !campo("hdnIdRemetente").unwrap_or_default().is_empty()
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let hdn_int = campo("hdnInteressados").ok_or(Estado::RequisicaoInvalida)?;
    let hdn_dest = campo("hdnDestinatarios").ok_or(Estado::RequisicaoInvalida)?;
    let hdn_ass = campo("hdnAssuntos").ok_or(Estado::RequisicaoInvalida)?;
    let interessados = validar_lupa(&hdn_int, |id, rot| {
        catalogo_contatos(instalacao, id, rot)
            || anteriores
                .interessados
                .iter()
                .any(|item| item.id == id && item.rotulo == rot)
    })?;
    let destinatarios = validar_lupa(&hdn_dest, |id, rot| {
        catalogo_contatos(instalacao, id, rot)
            || anteriores
                .destinatarios
                .iter()
                .any(|item| item.id == id && item.rotulo == rot)
    })?;
    let assuntos = validar_lupa(&hdn_ass, |id, rot| {
        catalogo_assuntos(instalacao, id, rot)
            || anteriores
                .assuntos
                .iter()
                .any(|item| item.id == id && item.rotulo == rot)
    })?;
    Ok(ParticipantesDocumento {
        interessados,
        destinatarios,
        assuntos,
        remetente: anteriores.remetente.clone(),
    })
}

pub(super) fn renderizar_opcoes(itens: &[ItemCadastro]) -> String {
    itens
        .iter()
        .map(|item| {
            format!(
                "<option value=\"{}\">{}</option>",
                crate::escapar(&item.id),
                crate::escapar(&item.rotulo)
            )
        })
        .collect()
}
