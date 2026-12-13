//! #332 — upload temporário, cadastro definitivo e releitura independente.
//! Testes técnicos auxiliares aos cenários BDD-332-03 e BDD-332-04.
use super::{
    cadastro::CadastroExterno,
    cadastro_envio::{FalhaCadastroEnvio, OpcoesCadastro, preparar_cadastro_definitivo_com_opcoes},
    recibo::{FalhaUpload, ReciboUpload},
};
use crate::arvore_processo::{ArvoreLida, DocumentoNaArvore};
use crate::documento_criar::ErroConferenciaDeCriacao;
use crate::formulario_web::{
    ErroSubmissaoFormulario, RespostaDoEnvio, SubmissaoDerivada, TelaServida,
};
use crate::instalacao::Instalacao;
use crate::processo_obter::ErroProcessoObter;

pub(crate) struct FotoProcesso {
    pub(crate) id: String,
    pub(crate) documentos: Vec<DocumentoNaArvore>,
    pub(crate) pastas_nao_carregadas: bool,
}
impl FotoProcesso {
    pub(crate) fn da_arvore(arvore: &ArvoreLida) -> Self {
        Self {
            id: arvore.processo.id.clone(),
            documentos: arvore.documentos.clone(),
            pastas_nao_carregadas: arvore.pastas_nao_carregadas(),
        }
    }
}
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum FalhaConfirmacao {
    FotoInicialIncompleta,
    FotoInicialInconsistente,
    UploadRecusado(#[source] FalhaUpload),
    UploadIncerto(#[source] FalhaUpload),
    TemporarioSemCadastro(#[source] FalhaCadastroEnvio),
    CadastroIncerto(#[source] ErroSubmissaoFormulario),
    ReleituraIncerta(#[source] ErroProcessoObter),
    /// A árvore lida depois do cadastro não prova o documento criado.
    CriacaoNaoConferida(#[source] ErroConferenciaDeCriacao),
    NaoConfirmado,
}
impl FalhaConfirmacao {
    pub(crate) fn temporario_possivel(&self) -> bool {
        !matches!(
            self,
            Self::FotoInicialIncompleta | Self::FotoInicialInconsistente | Self::UploadRecusado(_)
        )
    }
}
pub(crate) fn conferir_foto_inicial(antes: &FotoProcesso) -> Result<(), FalhaConfirmacao> {
    if antes.pastas_nao_carregadas {
        return Err(FalhaConfirmacao::FotoInicialIncompleta);
    }
    let mut ids = std::collections::HashSet::new();
    if antes.id.is_empty()
        || antes
            .documentos
            .iter()
            .any(|doc| doc.id.is_empty() || !ids.insert(doc.id.as_str()))
    {
        return Err(FalhaConfirmacao::FotoInicialInconsistente);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn confirmar_sequencia<T, U, C, L>(
    transporte: &mut T,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    cadastro: &CadastroExterno,
    antes: &FotoProcesso,
    tipo: &str,
    id_hipotese: Option<&str>,
    enviar_upload: U,
    enviar_cadastro: C,
    reler: L,
) -> Result<String, FalhaConfirmacao>
where
    U: FnOnce(&mut T) -> Result<ReciboUpload, FalhaUpload>,
    C: FnOnce(&mut T, SubmissaoDerivada) -> Result<RespostaDoEnvio, ErroSubmissaoFormulario>,
    L: FnOnce(&mut T) -> Result<FotoProcesso, ErroProcessoObter>,
{
    confirmar_sequencia_com_opcoes(
        transporte,
        instalacao,
        tela,
        unidade,
        cadastro,
        antes,
        tipo,
        "pdf",
        OpcoesCadastro::default(),
        id_hipotese,
        enviar_upload,
        enviar_cadastro,
        reler,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn confirmar_sequencia_com_opcoes<T, U, C, L>(
    transporte: &mut T,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    cadastro: &CadastroExterno,
    antes: &FotoProcesso,
    tipo: &str,
    extensao: &str,
    opcoes: OpcoesCadastro<'_>,
    id_hipotese: Option<&str>,
    enviar_upload: U,
    enviar_cadastro: C,
    reler: L,
) -> Result<String, FalhaConfirmacao>
where
    U: FnOnce(&mut T) -> Result<ReciboUpload, FalhaUpload>,
    C: FnOnce(&mut T, SubmissaoDerivada) -> Result<RespostaDoEnvio, ErroSubmissaoFormulario>,
    L: FnOnce(&mut T) -> Result<FotoProcesso, ErroProcessoObter>,
{
    conferir_foto_inicial(antes)?;

    let recibo = enviar_upload(transporte).map_err(|erro| match erro {
        FalhaUpload::Recusado { .. } | FalhaUpload::PreparacaoMultipart(_) => {
            FalhaConfirmacao::UploadRecusado(erro)
        }
        FalhaUpload::NaoConfirmado { .. }
        | FalhaUpload::EnvioSemResposta(_)
        | FalhaUpload::CorpoNaoLido(_)
        | FalhaUpload::CorpoIlegivel(_)
        | FalhaUpload::TamanhoDoReciboIlegivel(_) => FalhaConfirmacao::UploadIncerto(erro),
    })?;
    let submissao = preparar_cadastro_definitivo_com_opcoes(
        instalacao,
        tela,
        unidade,
        cadastro,
        &recibo,
        id_hipotese,
        opcoes,
    )
    .map_err(FalhaConfirmacao::TemporarioSemCadastro)?;
    // Mesmo após um erro de envio a releitura pode mostrar o efeito: nunca
    // transformar uma falha de resposta em permissão para repetir o POST.
    let envio = enviar_cadastro(transporte, submissao);
    let leitura = reler(transporte);
    let resposta = envio.map_err(FalhaConfirmacao::CadastroIncerto)?;
    let depois = leitura.map_err(FalhaConfirmacao::ReleituraIncerta)?;

    if depois.id != antes.id || depois.pastas_nao_carregadas {
        return Err(FalhaConfirmacao::NaoConfirmado);
    }
    // A árvore rotula o externo com o número entre parênteses (UnB, live
    // 09/11/2026 e cassette documento-mover-cancelar-unb): `Anexo (0012272)`.
    // Com --numero-documento ou --nome-na-arvore, o SEI insere esses termos
    // entre o tipo e `(<numero_sei>)`.
    let numero = crate::documento_criar::conferir_criacao_com_rotulo(
        &antes.documentos,
        &depois.documentos,
        |rotulo, numero| {
            if opcoes.numero.is_none() && opcoes.nome_arvore.is_none() {
                return rotulo == format!("{tipo} ({numero})");
            }
            let Some(meio) = rotulo
                .strip_prefix(tipo)
                .and_then(|r| r.strip_prefix(' '))
                .and_then(|r| r.strip_suffix(&format!(" ({numero})")))
            else {
                return false;
            };
            opcoes.numero.is_none_or(|n| meio.contains(n.trim()))
                && opcoes.nome_arvore.is_none_or(|a| meio.contains(a.trim()))
        },
    )
    .map_err(FalhaConfirmacao::CriacaoNaoConferida)?;
    let novo = depois
        .documentos
        .iter()
        .find(|doc| doc.numero_sei.as_deref() == Some(numero.as_str()))
        .ok_or(FalhaConfirmacao::NaoConfirmado)?;
    // A árvore publica `documento_pdf` para PDF e `documento_<ext>` para outros
    // externos (ex.: `documento_html` observado em PEN1 5.0.4). Nunca aceita
    // `documento_interno` nem `documento_cancelado`.
    let icone_valido = if extensao.eq_ignore_ascii_case("pdf") {
        novo.natureza.icone == "documento_pdf"
    } else {
        novo.natureza.icone.starts_with("documento_")
            && !matches!(
                novo.natureza.icone.as_str(),
                "documento_interno" | "documento_cancelado" | "documento_formulario"
            )
    };
    if !icone_valido || novo.natureza.cancelamento.cancelado() {
        return Err(FalhaConfirmacao::NaoConfirmado);
    }
    let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
        return Err(FalhaConfirmacao::NaoConfirmado);
    };
    if !redir.localizacao().is_some_and(|location| {
        crate::documento_criar::redirecionamento_do_mesmo_controlador(
            location,
            redir.url_do_envio(),
            &novo.id,
        )
    }) {
        return Err(FalhaConfirmacao::NaoConfirmado);
    }
    Ok(numero)
}

#[cfg(test)]
#[path = "tests_confirmacao.rs"]
mod tests;
