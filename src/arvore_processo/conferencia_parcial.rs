//! Conferência das pastas para consulta informativa de processos (#342).
//! Somente lacunas de documentos degradam; corrupção e identidade divergente recusam.

use super::anexados::AnexadoLido;
use super::pastas::{NoDePasta, conferir_pastas};
use super::{ArvoreLida, DocumentoLido, DocumentoNaArvore, ErroArvore, PastaNaArvore};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CoberturaDosDocumentos {
    Inteira,
    PastasFechadas,
    Omitida(ErroArvore),
}

impl CoberturaDosDocumentos {
    pub(super) fn documentos_incluidos(&self) -> bool {
        !matches!(self, Self::Omitida(_))
    }
}

impl ArvoreLida {
    pub(crate) fn documentos_completos(&self) -> bool {
        self.cobertura_dos_documentos == CoberturaDosDocumentos::Inteira
    }

    pub(crate) fn pastas_nao_carregadas(&self) -> bool {
        !self.documentos_completos()
    }

    pub(crate) fn documentos_incluidos(&self) -> bool {
        self.cobertura_dos_documentos.documentos_incluidos()
    }

    pub(crate) fn aviso_leitura_parcial(&self) -> Option<&ErroArvore> {
        match &self.cobertura_dos_documentos {
            CoberturaDosDocumentos::Omitida(causa) => Some(causa),
            _ => None,
        }
    }

    pub(crate) fn omitir_documentos(&mut self, causa: ErroArvore) {
        self.cobertura_dos_documentos = CoberturaDosDocumentos::Omitida(causa);
        self.documentos.clear();
        self.documentos_movidos.clear();
        self.pastas.clear();
    }
}

pub(super) struct Conferencia {
    pub(super) pastas: Vec<PastaNaArvore>,
    pub(super) documentos: Vec<DocumentoNaArvore>,
    pub(super) cobertura: CoberturaDosDocumentos,
}

pub(super) fn conferir(
    id: &str,
    nos: &[NoDePasta],
    protocolos: &[(usize, String)],
    documentos: Vec<DocumentoLido>,
    anexados: &[AnexadoLido],
    indices_de_documentos: &HashMap<usize, usize>,
    permitir_parcial: bool,
) -> Result<Conferencia, ErroArvore> {
    let (pastas, cobertura) = match conferir_pastas(
        id,
        nos,
        protocolos,
        &documentos,
        anexados,
        indices_de_documentos,
    ) {
        Ok((pastas, true)) => (pastas, CoberturaDosDocumentos::PastasFechadas),
        Ok((pastas, false)) => (pastas, CoberturaDosDocumentos::Inteira),
        Err(erro) if permitir_parcial && erro.admite_leitura_parcial() => {
            (Vec::new(), CoberturaDosDocumentos::Omitida(erro))
        }
        Err(erro) => return Err(erro),
    };
    Ok(Conferencia {
        pastas,
        documentos: if cobertura.documentos_incluidos() {
            documentos.into_iter().map(|d| d.documento).collect()
        } else {
            Vec::new()
        },
        cobertura,
    })
}
