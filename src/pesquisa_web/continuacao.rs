use super::avancados::OpcoesAvancadas;
use super::erro_busca::ErroBuscaDeProcesso;
use super::filtros::{FiltrosDaPesquisa, TipoDocumental};
pub(crate) use super::regras_formulario::PesquisarEm;
use crate::configuracao::ArquivosDeAcesso;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::unidade_retornos::DataCivil;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

#[derive(clap::Args, Debug)]
pub(crate) struct Opcoes {
    /// Publica um token local caso a pesquisa tenha outra página
    #[arg(long, conflicts_with = "continuar")]
    com_continuacao: bool,
    /// Avança com um token da pesquisa no mesmo perfil
    #[arg(long, value_name = "TOKEN", conflicts_with_all = ["termo", "pagina"], value_parser = token)]
    continuar: Option<String>,
}

fn token(texto: &str) -> Result<String, &'static str> {
    if texto.len() == 32 && texto.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(texto.to_ascii_lowercase())
    } else {
        Err("Use o token de 32 dígitos hexadecimais devolvido pela pesquisa")
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ErroContinuacao {
    #[error("O índice local está indisponível para continuar a pesquisa")]
    IndiceIndisponivel,
    #[error("Token ausente, expirado ou de outro perfil. Inicie a pesquisa novamente")]
    TokenNaoEncontrado,
    #[error("A consulta guardada é inválida. Inicie a pesquisa novamente")]
    ConsultaInvalida,
    #[error("O token pertence a outra unidade. Use a unidade da pesquisa original")]
    UnidadeDivergente,
}

#[derive(Serialize, Deserialize)]
struct Criterios {
    termo: String,
    texto: Option<String>,
    numero_documento: Option<String>,
    nome_na_arvore: Option<String>,
    tipo_documental: Option<TipoDocumental>,
    tipo: Option<String>,
    descricao: Option<String>,
    observacao: Option<String>,
    assunto: Option<String>,
    interessado: Option<String>,
    de: Option<String>,
    ate: Option<String>,
    considerar_documentos: bool,
    serie_documental: Option<String>,
    avancados: Option<OpcoesAvancadas>,
}

impl Criterios {
    fn novos(termo: &str, filtros: FiltrosDaPesquisa<'_>) -> Self {
        Self {
            termo: termo.to_owned(),
            texto: filtros.texto.map(str::to_owned),
            numero_documento: filtros.numero_documento.map(str::to_owned),
            nome_na_arvore: filtros.nome_na_arvore.map(str::to_owned),
            tipo_documental: filtros.tipo_documental,
            tipo: filtros.tipo.map(str::to_owned),
            descricao: filtros.descricao.map(str::to_owned),
            observacao: filtros.observacao.map(str::to_owned),
            assunto: filtros.assunto.map(str::to_owned),
            interessado: filtros.contato_pedido.map(str::to_owned),
            de: filtros.de.map(|data| data.to_string()),
            ate: filtros.ate.map(|data| data.to_string()),
            considerar_documentos: filtros.considerar_documentos,
            serie_documental: filtros.serie_documental.map(str::to_owned),
            avancados: filtros.avancados.cloned(),
        }
    }

    fn filtros(&self) -> Result<FiltrosDaPesquisa<'_>, ErroContinuacao> {
        let data = |texto: &str| DataCivil::ler(texto).ok_or(ErroContinuacao::ConsultaInvalida);
        Ok(FiltrosDaPesquisa {
            texto: self.texto.as_deref(),
            numero_documento: self.numero_documento.as_deref(),
            nome_na_arvore: self.nome_na_arvore.as_deref(),
            tipo_documental: self.tipo_documental,
            tipo: self.tipo.as_deref(),
            descricao: self.descricao.as_deref(),
            observacao: self.observacao.as_deref(),
            assunto: self.assunto.as_deref(),
            contato_pedido: self.interessado.as_deref(),
            de: self.de.as_deref().map(data).transpose()?,
            ate: self.ate.as_deref().map(data).transpose()?,
            considerar_documentos: self.considerar_documentos,
            serie_documental: self.serie_documental.as_deref(),
            avancados: self.avancados.as_ref(),
            ..Default::default()
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Guardada {
    unidade: String,
    origem: String,
    pagina: u32,
    criterios: Criterios,
}

pub(crate) struct Continuacao {
    escopo: Option<String>,
    guardada: Option<Guardada>,
}

impl Opcoes {
    pub(crate) fn retomando(&self) -> bool {
        self.continuar.is_some()
    }

    pub(crate) fn conferir(&self, filtros: FiltrosDaPesquisa<'_>) {
        let avancados = filtros
            .avancados
            .is_some_and(|o| *o != OpcoesAvancadas::default());
        let tem_filtros = FiltrosDaPesquisa {
            avancados: None,
            ..filtros
        } != FiltrosDaPesquisa::default();
        if self.retomando() && (avancados || tem_filtros) {
            crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::ContinuacaoComCriterios);
        }
    }

    pub(crate) fn preparar(
        &self,
        arquivos: &ArquivosDeAcesso,
        indice: &IndiceLocal,
        em: PesquisarEm,
    ) -> Result<Continuacao, ErroContinuacao> {
        let escopo = (self.com_continuacao || self.retomando()).then(|| escopo(arquivos, em));
        let guardada = if let (Some(escopo), Some(token)) = (&escopo, &self.continuar) {
            let consulta = indice.ler_continuacao(escopo, token);
            if !indice.ligado() {
                return Err(ErroContinuacao::IndiceIndisponivel);
            }
            let consulta = consulta.ok_or(ErroContinuacao::TokenNaoEncontrado)?;
            let guardada: Guardada =
                serde_json::from_str(&consulta).map_err(|_| ErroContinuacao::ConsultaInvalida)?;
            if guardada.pagina < 2 {
                return Err(ErroContinuacao::ConsultaInvalida);
            }
            Some(guardada)
        } else {
            None
        };
        Ok(Continuacao { escopo, guardada })
    }
}

impl Continuacao {
    pub(crate) fn parametros<'a>(
        &'a self,
        pedido: super::fluxo::PedidoDeBusca<'a>,
        filtros: FiltrosDaPesquisa<'a>,
    ) -> Result<(super::fluxo::PedidoDeBusca<'a>, FiltrosDaPesquisa<'a>), ErroContinuacao> {
        let Some(guardada) = &self.guardada else {
            return Ok((pedido, filtros));
        };
        if pedido.unidade.is_some_and(|unidade| {
            unidade.split_whitespace().collect::<Vec<_>>().join(" ") != guardada.unidade
        }) {
            return Err(ErroContinuacao::UnidadeDivergente);
        }
        Ok((
            super::fluxo::PedidoDeBusca {
                termo: &guardada.criterios.termo,
                pagina: Some(guardada.pagina),
                unidade: Some(&guardada.unidade),
            },
            guardada.criterios.filtros()?,
        ))
    }

    pub(crate) fn conferir_origem(&self, origem: &str) -> Result<(), ErroBuscaDeProcesso> {
        if let Some(guardada) = &self.guardada
            && Instalacao::interpretar(origem)
                .is_none_or(|instalacao| instalacao.url_base() != guardada.origem)
        {
            return Err(ErroBuscaDeProcesso::ContinuacaoDeOutraInstalacao);
        }
        Ok(())
    }

    pub(crate) fn publicar<R>(
        &self,
        indice: &IndiceLocal,
        origem: &str,
        busca: &super::fluxo::BuscaRealizada<R>,
        termo: &str,
        filtros: FiltrosDaPesquisa<'_>,
    ) -> Result<Option<String>, serde_json::Error> {
        let (Some(escopo), Some(pagina)) = (&self.escopo, busca.proxima_pagina) else {
            return Ok(None);
        };
        let guardada = Guardada {
            unidade: busca.unidade.clone(),
            origem: Instalacao::interpretar(origem)
                .map_or_else(|| origem.to_owned(), |instalacao| instalacao.url_base()),
            pagina,
            criterios: Criterios::novos(termo, filtros),
        };
        let guardada = serde_json::to_string(&guardada)?;
        Ok(indice.guardar_continuacao(escopo, &guardada))
    }
}

fn escopo(arquivos: &ArquivosDeAcesso, em: PesquisarEm) -> String {
    let mut hash = Sha256::new();
    hash.update(match em {
        PesquisarEm::Processos => b"P",
        PesquisarEm::Documentos => b"D",
    });
    for caminho in [&arquivos.origem, &arquivos.url_controle, &arquivos.cookie] {
        let absoluto = std::path::absolute(caminho);
        let caminho = absoluto.as_deref().unwrap_or(caminho);
        let bytes = caminho.as_os_str().as_encoded_bytes();
        hash.update(bytes.len().to_le_bytes());
        hash.update(bytes);
    }
    hex::encode(hash.finalize())
}
