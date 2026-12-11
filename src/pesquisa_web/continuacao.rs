use super::avancados::OpcoesAvancadas;
use super::erro_busca::ErroBuscaDeProcesso;
use super::filtros::{FiltrosDaPesquisa, TipoDocumental};
use super::oferta_continuacao::OfertaDePaginacao;
pub(crate) use super::regras_formulario::PesquisarEm;
use crate::configuracao::ArquivosDeAcesso;
use crate::indice_local::{CursorDaContinuacao, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::unidade_retornos::DataCivil;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

#[derive(clap::Args, Debug)]
pub(crate) struct Opcoes {
    #[arg(long = "com-continuacao", hide = true, conflicts_with = "continuar")]
    _com_continuacao: bool,
    /// Recupera os filtros pelo ID da busca. Use --pagina para indicar o destino
    #[arg(long, value_name = "ID", conflicts_with = "termo", value_parser = id_da_busca)]
    continuar: Option<String>,
}

fn id_da_busca(texto: &str) -> Result<String, &'static str> {
    if texto.len() == 32 && texto.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(texto.to_ascii_lowercase())
    } else {
        Err("Use o ID de 32 dígitos hexadecimais devolvido pela pesquisa")
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ErroContinuacao {
    #[error("O índice local está indisponível para continuar a pesquisa")]
    IndiceIndisponivel,
    #[error("ID ausente, expirado ou de outro perfil. Inicie a pesquisa novamente")]
    TokenNaoEncontrado,
    #[error("A consulta guardada é inválida. Inicie a pesquisa novamente")]
    ConsultaInvalida,
    #[error("O ID pertence a outra unidade. Use a unidade da pesquisa original")]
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
    #[serde(default)]
    geracao: String,
    #[serde(default)]
    unidade_id: Option<String>,
    #[serde(rename = "pagina")]
    primeira_pagina_seguinte: u32,
    criterios: Criterios,
    #[serde(default)]
    pagina_emitida: u32,
    #[serde(default)]
    oferta: Option<OfertaDePaginacao>,
}

struct Retomada {
    id: String,
    guardada: Guardada,
    consulta: String,
}

pub(crate) struct Continuacao {
    escopo: String,
    retomada: Option<Retomada>,
}

pub(crate) struct ProximaPagina {
    id: String,
    pagina: u32,
}

impl ProximaPagina {
    pub(crate) fn anexar_json(&self, valor: &mut serde_json::Value) {
        if let Some(objeto) = valor.as_object_mut() {
            objeto.insert("continuacao".to_owned(), serde_json::json!(self.id));
            objeto.insert("proxima_pagina".to_owned(), serde_json::json!(self.pagina));
        }
    }

    pub(crate) fn mostrar(&self, dominio: &str) {
        println!(
            "➡ Próxima página\n  ies {dominio} buscar --continuar {} --pagina {}",
            self.id, self.pagina
        );
    }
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
        let escopo = escopo(arquivos, em);
        let retomada = if let Some(id) = &self.continuar {
            let consulta = indice.ler_continuacao(&escopo, id);
            if !indice.ligado() {
                return Err(ErroContinuacao::IndiceIndisponivel);
            }
            let consulta = consulta.ok_or(ErroContinuacao::TokenNaoEncontrado)?;
            let guardada: Guardada =
                serde_json::from_str(&consulta).map_err(|_| ErroContinuacao::ConsultaInvalida)?;
            if guardada.primeira_pagina_seguinte < 2 {
                return Err(ErroContinuacao::ConsultaInvalida);
            }
            Some(Retomada {
                id: id.clone(),
                guardada,
                consulta,
            })
        } else {
            None
        };
        Ok(Continuacao { escopo, retomada })
    }
}

impl Continuacao {
    pub(crate) fn parametros<'a>(
        &'a self,
        pedido: super::fluxo::PedidoDeBusca<'a>,
        filtros: FiltrosDaPesquisa<'a>,
    ) -> Result<(super::fluxo::PedidoDeBusca<'a>, FiltrosDaPesquisa<'a>), ErroContinuacao> {
        let Some(Retomada { guardada, .. }) = &self.retomada else {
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
                pagina: pedido.pagina.or(Some(guardada.primeira_pagina_seguinte)),
                unidade: Some(&guardada.unidade),
            },
            guardada.criterios.filtros()?,
        ))
    }

    pub(crate) fn conferir_origem(&self, origem: &str) -> Result<(), ErroBuscaDeProcesso> {
        if let Some(Retomada { guardada, .. }) = &self.retomada
            && Instalacao::interpretar(origem)
                .is_none_or(|instalacao| instalacao.url_base() != guardada.origem)
        {
            return Err(ErroBuscaDeProcesso::ContinuacaoDeOutraInstalacao);
        }
        Ok(())
    }

    pub(crate) fn oferta_paginacao(
        &self,
        origem: &str,
        geracao: &str,
        url_do_controle: &str,
        unidade: &str,
        pagina: u32,
    ) -> Option<OfertaDePaginacao> {
        let Retomada { guardada, .. } = self.retomada.as_ref()?;
        let instalacao = Instalacao::interpretar(origem)?;
        if instalacao.url_base() != guardada.origem
            || guardada.geracao != geracao
            || guardada.unidade_id != unidade_dos_links(url_do_controle).ok()
            || guardada.unidade != unidade.split_whitespace().collect::<Vec<_>>().join(" ")
            || guardada.primeira_pagina_seguinte != pagina
            || guardada.pagina_emitida.saturating_add(1) != pagina
        {
            return None;
        }
        let oferta = guardada.oferta.as_ref()?;
        (oferta.cursor_coerente()
            && oferta.pagina_emitida == guardada.pagina_emitida
            && oferta.pagina_seguinte == pagina
            && oferta.unidade == guardada.unidade)
            .then(|| oferta.clone())
    }

    pub(crate) fn publicar<R>(
        &self,
        indice: &IndiceLocal,
        (origem, geracao, unidade_id): (&str, &str, Option<&str>),
        busca: &super::fluxo::BuscaRealizada<R>,
        termo: &str,
        filtros: FiltrosDaPesquisa<'_>,
    ) -> Result<Option<ProximaPagina>, serde_json::Error> {
        let Some(pagina) = busca.proxima_pagina else {
            return Ok(None);
        };
        let guardada = Guardada {
            unidade: busca.unidade.clone(),
            origem: Instalacao::interpretar(origem)
                .map_or_else(|| origem.to_owned(), |instalacao| instalacao.url_base()),
            geracao: geracao.to_owned(),
            unidade_id: unidade_id.map(str::to_owned),
            primeira_pagina_seguinte: pagina,
            pagina_emitida: busca
                .oferta_paginacao
                .as_ref()
                .map_or_else(|| pagina.saturating_sub(1), |o| o.pagina_emitida),
            oferta: busca.oferta_paginacao.clone(),
            criterios: Criterios::novos(termo, filtros),
        };
        let guardada = serde_json::to_string(&guardada)?;
        if let Some(retomada) = &self.retomada {
            let cursor = indice.atualizar_continuacao(
                &self.escopo,
                &retomada.id,
                &retomada.consulta,
                &guardada,
            );
            let id = match cursor {
                CursorDaContinuacao::Atualizado => Some(retomada.id.clone()),
                CursorDaContinuacao::AtualizadoPorOutraBusca(vigente)
                    if serde_json::from_str::<Guardada>(&vigente)
                        .is_ok_and(|vigente| vigente.primeira_pagina_seguinte == pagina) =>
                {
                    Some(retomada.id.clone())
                }
                CursorDaContinuacao::AtualizadoPorOutraBusca(_) => {
                    indice.guardar_continuacao(&self.escopo, &guardada)
                }
                CursorDaContinuacao::Indisponivel => None,
            };
            return Ok(id.map(|id| ProximaPagina { id, pagina }));
        }
        Ok(indice
            .guardar_continuacao(&self.escopo, &guardada)
            .map(|id| ProximaPagina { id, pagina }))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxima_pagina_conserva_o_id_vigente_e_omite_o_id_expirado() {
        const ORIGEM: &str = "https://sei.test/sei";
        let raiz = crate::indice_local::tests::pasta("publicar-continuacao");
        let caminho = raiz.join("indice.sqlite3");
        let inicial = IndiceLocal::em(caminho.clone()).com_relogio(|| 100.0);
        let nova = Continuacao {
            escopo: "processos".into(),
            retomada: None,
        };
        let sessao = (ORIGEM, "sessao", Some("100"));
        let filtros = FiltrosDaPesquisa::default();
        let mut busca = super::super::fluxo::BuscaRealizada {
            unidade: "TESTE".into(),
            resposta: (),
            proxima_pagina: Some(2),
            contato_resolvido: None,
            contato_avancado: None,
            requisicoes: 0,
            trabalho: None,
            oferta_paginacao: None,
        };
        let primeira = nova.publicar(&inicial, sessao, &busca, "termo", filtros);
        let id = primeira.unwrap().unwrap().id;
        let consulta = inicial.ler_continuacao(&nova.escopo, &id).unwrap();
        let retomada = Continuacao {
            escopo: nova.escopo,
            retomada: Some(Retomada {
                id: id.clone(),
                guardada: serde_json::from_str(&consulta).unwrap(),
                consulta,
            }),
        };
        busca.proxima_pagina = Some(3);
        let proxima = retomada.publicar(&inicial, sessao, &busca, "termo", filtros);
        assert_eq!(proxima.unwrap().unwrap().id, id);
        let concorrente = retomada.publicar(&inicial, sessao, &busca, "termo", filtros);
        assert_eq!(concorrente.unwrap().unwrap().id, id);

        let expirado = IndiceLocal::em(caminho).com_relogio(|| 86_500.0);
        let proxima = retomada.publicar(&expirado, sessao, &busca, "termo", filtros);
        assert!(proxima.unwrap().is_none());
        std::fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn retomadas_concorrentes_preservam_as_duas_paginas_seguinte_distintas() {
        const ORIGEM: &str = "https://sei.test/sei";
        let raiz = crate::indice_local::tests::pasta("continuacao-concorrente-paginas");
        let caminho = raiz.join("indice.sqlite3");
        let indice = IndiceLocal::em(caminho).com_relogio(|| 100.0);
        let inicial = Continuacao {
            escopo: "processos-concorrentes".into(),
            retomada: None,
        };
        let sessao = (ORIGEM, "sessao", Some("100"));
        let filtros = FiltrosDaPesquisa::default();
        let busca = |proxima| super::super::fluxo::BuscaRealizada {
            unidade: "TESTE".into(),
            resposta: (),
            proxima_pagina: Some(proxima),
            contato_resolvido: None,
            contato_avancado: None,
            requisicoes: 0,
            trabalho: None,
            oferta_paginacao: None,
        };
        let id_inicial = inicial
            .publicar(&indice, sessao, &busca(2), "termo", filtros)
            .unwrap()
            .unwrap()
            .id;
        let consulta_anterior = indice
            .ler_continuacao(&inicial.escopo, &id_inicial)
            .unwrap();
        let retomada = || Continuacao {
            escopo: inicial.escopo.clone(),
            retomada: Some(Retomada {
                id: id_inicial.clone(),
                guardada: serde_json::from_str(&consulta_anterior).unwrap(),
                consulta: consulta_anterior.clone(),
            }),
        };

        let id_a = retomada()
            .publicar(&indice, sessao, &busca(3), "termo", filtros)
            .unwrap()
            .unwrap()
            .id;
        let id_b = retomada()
            .publicar(&indice, sessao, &busca(4), "termo", filtros)
            .unwrap()
            .unwrap()
            .id;

        assert_eq!(id_a, id_inicial);
        assert_ne!(id_b, id_inicial);
        let cursor_a: Guardada =
            serde_json::from_str(&indice.ler_continuacao(&inicial.escopo, &id_a).unwrap()).unwrap();
        assert_eq!(cursor_a.primeira_pagina_seguinte, 3);

        let continuacao = |id: &str| {
            let consulta = indice.ler_continuacao(&inicial.escopo, id).unwrap();
            Continuacao {
                escopo: inicial.escopo.clone(),
                retomada: Some(Retomada {
                    id: id.into(),
                    guardada: serde_json::from_str(&consulta).unwrap(),
                    consulta,
                }),
            }
        };
        let pedido = || super::super::fluxo::PedidoDeBusca {
            termo: "ignorado",
            pagina: None,
            unidade: None,
        };
        assert_eq!(
            continuacao(&id_a)
                .parametros(pedido(), filtros)
                .unwrap()
                .0
                .pagina,
            Some(3)
        );
        assert_eq!(
            continuacao(&id_b)
                .parametros(pedido(), filtros)
                .unwrap()
                .0
                .pagina,
            Some(4)
        );
        std::fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn recusa_oferta_quando_a_unidade_no_controle_muda_na_mesma_sessao() {
        const ORIGEM: &str = "https://sei.test/sei";
        let oferta = serde_json::from_value(serde_json::json!({
            "pagina_emitida": 1,
            "pagina_seguinte": 2,
            "inicio": 2,
            "faixa": { "inicio": 3, "fim": 4 },
            "total": 5,
            "unidade": "TESTE",
            "submissao": { "url": "", "referer": "", "corpo": [] },
            "selecoes": [],
        }))
        .unwrap();
        let continuacao = Continuacao {
            escopo: String::new(),
            retomada: Some(Retomada {
                id: String::new(),
                consulta: String::new(),
                guardada: Guardada {
                    unidade: "TESTE".into(),
                    origem: ORIGEM.into(),
                    geracao: "sessao".into(),
                    unidade_id: Some("100".into()),
                    primeira_pagina_seguinte: 2,
                    pagina_emitida: 1,
                    criterios: Criterios::novos("", FiltrosDaPesquisa::default()),
                    oferta: Some(oferta),
                },
            }),
        };
        let consultar = |id| {
            let controle = format!(
                "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_unidade_atual={id}"
            );
            continuacao.oferta_paginacao(ORIGEM, "sessao", &controle, "TESTE", 2)
        };
        assert!(consultar(100).is_some());
        assert!(consultar(101).is_none());
    }
}
