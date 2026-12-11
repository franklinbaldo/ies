use super::{Movimentacao, comprovar as comprovar_arvores, oferta_do_destino};
use crate::arvore_processo::ArvoreLida;
use crate::formulario_web::ErroSubmissaoFormulario;
use crate::processo_obter::ErroProcessoObter;
use anyhow::Result;
use std::fmt;

type Releitura = Result<ArvoreLida, ErroProcessoObter>;
type Prova = Result<Box<ObservacaoDaArvore>, Box<ErroProcessoObter>>;

pub(super) struct ObservacaoDaArvore {
    pub(super) processo: String,
    id: String,
    lista_completa: bool,
    pub(super) documento_observado: bool,
    pub(super) vinculo_de_saida_observado: Option<bool>,
}

impl fmt::Debug for ObservacaoDaArvore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObservacaoDaArvore")
            .field("processo", &self.processo)
            .field("id", &self.id)
            .field("lista_completa", &self.lista_completa)
            .field("documento_observado", &self.documento_observado)
            .field(
                "vinculo_de_saida_observado",
                &self.vinculo_de_saida_observado,
            )
            .finish()
    }
}

#[derive(Debug, thiserror::Error)]
pub(super) enum ErroDaMovimentacao {
    #[error(
        "MovimentacaoRecusadaPeloSei {{ recusa: {recusa}, origem: {origem:?}, destino: {destino:?} }}"
    )]
    MovimentacaoRecusadaPeloSei {
        #[source]
        recusa: anyhow::Error,
        origem: Prova,
        destino: Prova,
    },
    #[error(
        "MovimentacaoIncerta {{ falha_do_envio: {falha_do_envio:?}, divergencia: {divergencia:?}, origem: {origem:?}, destino: {destino:?} }}"
    )]
    MovimentacaoIncerta {
        falha_do_envio: Option<anyhow::Error>,
        divergencia: Option<anyhow::Error>,
        origem: Prova,
        destino: Prova,
    },
}

fn resumir(releitura: Releitura, feito: &Movimentacao, origem: bool) -> Prova {
    let arvore = releitura.map_err(Box::new)?;
    Ok(Box::new(ObservacaoDaArvore {
        documento_observado: arvore.documentos.iter().any(|d| {
            d.id == feito.id_documento && d.numero_sei.as_deref() == Some(feito.numero.as_str())
        }),
        vinculo_de_saida_observado: origem.then(|| oferta_do_destino(&arvore, feito).is_some()),
        lista_completa: arvore.documentos_completos(),
        processo: arvore.processo.nup,
        id: arvore.processo.id,
    }))
}

pub(super) fn comprovar(
    origem: Releitura,
    destino: Releitura,
    feito: &Movimentacao,
    falha_do_envio: Option<anyhow::Error>,
) -> Result<(), ErroDaMovimentacao> {
    let falha_do_envio = match falha_do_envio {
        Some(recusa)
            if matches!(
                recusa.downcast_ref::<ErroSubmissaoFormulario>(),
                Some(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_))
            ) =>
        {
            return Err(ErroDaMovimentacao::MovimentacaoRecusadaPeloSei {
                recusa,
                origem: resumir(origem, feito, true),
                destino: resumir(destino, feito, false),
            });
        }
        falha => falha,
    };
    let divergencia = if let (Ok(origem), Ok(destino)) = (&origem, &destino) {
        match comprovar_arvores(origem, destino, feito) {
            Ok(()) => return Ok(()),
            Err(erro) => Some(erro),
        }
    } else {
        None
    };
    Err(ErroDaMovimentacao::MovimentacaoIncerta {
        falha_do_envio,
        divergencia,
        origem: resumir(origem, feito, true),
        destino: resumir(destino, feito, false),
    })
}
