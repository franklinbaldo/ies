use super::{
    DocumentoOferecido, ErroIncluir, INCLUIR_DOCUMENTO, RespostaDaInclusao, caixa_do_documento,
    conferir_resultado_post, ler_tela_de_escolha, redirecionamento_da_inclusao,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ler_bloco_escolher_da_barra;
use crate::bloco::TipoBloco;
use crate::bloco_cli::{Leitura, ler_detalhe_da_lista_via, ler_detalhe_tipado_via};
use crate::bloco_estado::EstadoDoBloco;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento::NumeroDocumento;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDoProcesso, FalhaNaTentativa, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio,
    TelaServida, consulta_do_controlador, derivar_submissao, localizar_formulario,
    tentar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::Contador;
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso,
    abrir_documento_na_arvore,
};
use crate::tela_html::HtmlServido;
use crate::transporte::{FalhaTransporte, sessao::ReferenciasDaSessao};
use crate::visao_do_controle::EnvioDoControle as _;
use serde::Serialize;
use std::collections::BTreeSet;
use thiserror::Error;

pub(crate) struct PedidoEmLote<'a> {
    pub(crate) bloco: &'a str,
    pub(crate) documentos: &'a [NumeroDocumento],
    pub(crate) disponibilizar: bool,
    pub(crate) confirmar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct DocumentoNoLote {
    pub(crate) documento: String,
    pub(crate) presente_antes: bool,
    pub(crate) presente_depois: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreviaDocumentalEmLote {
    pub(crate) bloco: String,
    pub(crate) documentos: Vec<DocumentoNoLote>,
    pub(crate) disponibilizar: bool,
    pub(crate) disponibilizado_antes: bool,
    pub(crate) disponibilizado_depois: bool,
    pub(crate) presente_antes: bool,
    pub(crate) confirmado: bool,
    pub(crate) alterado: bool,
    pub(crate) presente_depois: bool,
    pub(crate) requisicoes: usize,
}

#[derive(Debug, Error)]
pub(crate) enum ErroLote {
    #[error(transparent)]
    Inclusao(#[from] ErroIncluir),
    #[error("Lista de documentos vazia no pedido")]
    ListaVazia,
    #[error("Documento repetido no pedido: {0}")]
    DocumentoRepetido(String),
    #[error(
        "Documentos pertencem a processos distintos ({esperado} e {encontrado} para {documento})"
    )]
    ProcessosDistintos {
        esperado: String,
        encontrado: String,
        documento: String,
    },
    #[error(
        "Todos os documentos já estão no bloco {0}; use `ies bloco disponibilizar {0}` para disponibilizá-lo"
    )]
    JaPresentesSemDisponibilizar(String),
    #[error(
        "Botão `Incluir e Disponibilizar` (`sbmIncluirDisponibilizar`) ausente ou desabilitado em `frmBlocoEscolher`"
    )]
    BotaoDisponibilizarAusente,
}

const INCLUIR_E_DISPONIBILIZAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::BlocoEscolher,
    formulario: "frmBlocoEscolher",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmIncluirDisponibilizar"),
    campos_ocultos_exigidos: &["hdnDocumentosItens", "hdnDocumentosItensSelecionados"],
    campos_ocultos_reescritos: &["hdnDocumentosItensSelecionados"],
    campos_usuario: &["selBloco", "chkDocumentosItem*"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::BlocoDisponibilizado,
    },
};

fn possui_botao_disponibilizar(html: &HtmlServido) -> bool {
    let dom = crate::tela_html::arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmBlocoEscolher") else {
        return false;
    };
    let mut botoes = form.elementos("button").filter(|b| {
        b.atributo("type") == Some("submit")
            && b.atributo("name") == Some("sbmIncluirDisponibilizar")
            && b.atributo("disabled").is_none()
            && b.atributo("value").is_some()
    });
    botoes.next().is_some() && botoes.next().is_none()
}

fn redirecionamento_da_inclusao_ou_disponibilizacao(
    location: Option<&str>,
    url_do_envio: &str,
    id_procedimento: &str,
    id_documento: &str,
    bloco: &str,
) -> bool {
    if redirecionamento_da_inclusao(location, url_do_envio, id_procedimento, id_documento) {
        return true;
    }
    let Some(consulta) = location.and_then(|loc| consulta_do_controlador(loc, url_do_envio)) else {
        return false;
    };
    ConsultaDoControlador::ler(consulta).is_ok_and(|q| {
        let acao = q.acao().ok();
        acao == Some(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            || (acao == Some(AcaoDoSei::RelBlocoProtocoloListar.como_na_url())
                && q.unico("id_bloco") == Ok(bloco))
    })
}

pub(crate) fn prever_lote<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    referencias: &ReferenciasDaSessao,
    unidade: Option<&str>,
    pedido: &PedidoEmLote<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<PreviaDocumentalEmLote, ErroLote> {
    if pedido.documentos.is_empty() {
        return Err(ErroLote::ListaVazia);
    }
    let mut vistos = BTreeSet::new();
    for doc in pedido.documentos {
        if !vistos.insert(doc.as_str()) {
            return Err(ErroLote::DocumentoRepetido(doc.as_str().to_owned()));
        }
    }
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroIncluir::Transporte(
        FalhaTransporte::OrigemNaoAutorizada,
    ))?;
    let mut rede = Contador::novo(envio);
    let mut abertos: Vec<DocumentoNaArvoreAberto> = Vec::with_capacity(pedido.documentos.len());
    for doc in pedido.documentos {
        let aberto = abrir_documento_na_arvore(
            sessao,
            &PedidoDoDocumento {
                numero: doc,
                unidade,
                processo: None,
                anexo: PedidoDoAnexo::default(),
            },
            indice,
            &mut rede,
        )
        .map_err(ErroIncluir::from)?;
        if let Some(primeiro) = abertos.first()
            && aberto.processo.id != primeiro.processo.id
        {
            return Err(ErroLote::ProcessosDistintos {
                esperado: primeiro.processo.nup.clone(),
                encontrado: aberto.processo.nup,
                documento: aberto.numero,
            });
        }
        abertos.push(aberto);
    }

    let colheita = Colheita::das_referencias(indice, referencias);
    let lido = ler_detalhe_tipado_via(
        referencias,
        unidade,
        TipoBloco::Assinatura,
        pedido.bloco,
        &colheita,
        &mut rede,
    )
    .map_err(ErroIncluir::from)?;
    let Leitura::Detalhe(ref detalhe) = lido.leitura else {
        unreachable!("com número, a leitura é o detalhe do bloco");
    };
    let disponibilizado_antes = detalhe.estado == EstadoDoBloco::Disponibilizado;
    let completo = detalhe.itens.len() == detalhe.total_declarado;
    let mut antes = Vec::with_capacity(abertos.len());
    let mut faltantes = Vec::new();
    for aberto in &abertos {
        let presente = detalhe
            .itens
            .iter()
            .any(|item| item.documento.as_deref() == Some(aberto.numero.as_str()));
        if !presente && !completo {
            return Err(ErroIncluir::DetalheIncompletoSemDocumento {
                lidos: detalhe.itens.len(),
                declarados: detalhe.total_declarado,
            }
            .into());
        }
        antes.push(presente);
        if !presente {
            faltantes.push(aberto);
        }
    }

    if faltantes.is_empty() {
        if pedido.disponibilizar && !disponibilizado_antes {
            return Err(ErroLote::JaPresentesSemDisponibilizar(
                pedido.bloco.to_owned(),
            ));
        }
        let documentos = abertos
            .into_iter()
            .zip(antes)
            .map(|(a, p)| DocumentoNoLote {
                documento: a.numero,
                presente_antes: p,
                presente_depois: p,
            })
            .collect();
        return Ok(PreviaDocumentalEmLote {
            bloco: pedido.bloco.to_owned(),
            documentos,
            disponibilizar: pedido.disponibilizar,
            disponibilizado_antes,
            disponibilizado_depois: disponibilizado_antes,
            presente_antes: true,
            confirmado: pedido.confirmar,
            alterado: false,
            presente_depois: true,
            requisicoes: usize::from(rede.feitas()),
        });
    }

    let mut alvo_barra = None;
    for aberto in &faltantes {
        if let Some(link) = ler_bloco_escolher_da_barra(
            &instalacao,
            &aberto.html,
            &aberto.id_documento,
            &aberto.processo.id,
        )
        .map_err(ErroIncluir::from)?
        {
            alvo_barra = Some((*aberto, link));
            break;
        }
    }
    let (aberto_tela, link) = alvo_barra.ok_or(ErroIncluir::AcaoNaoOferecidaNaBarra)?;
    let (html, mime) = super::obter_tela(&mut rede, &aberto_tela.cookie, link.as_str())
        .map_err(ErroIncluir::from)?;
    let tela = ler_tela_de_escolha(&html)?;
    if pedido.disponibilizar && !possui_botao_disponibilizar(&html) {
        return Err(ErroLote::BotaoDisponibilizarAusente);
    }

    let mut selecionados_pares: Vec<(&DocumentoOferecido, &str)> = Vec::new();
    for aberto in &faltantes {
        let caixa = caixa_do_documento(&tela, pedido.bloco, aberto)?;
        selecionados_pares.push((caixa, aberto.id_documento.as_str()));
    }
    // Preserva a ordem das linhas publicada por `frmBlocoEscolher`.
    let mut selecionados_ordenados: Vec<(&str, &str)> = Vec::new();
    let mut ids_ordenados: Vec<&str> = Vec::new();
    for item_tela in &tela.documentos {
        if let Some((caixa, id)) = selecionados_pares
            .iter()
            .find(|(_, id)| *id == item_tela.id)
        {
            selecionados_ordenados.push((caixa.nome.as_str(), *id));
            ids_ordenados.push(*id);
        }
    }
    let hdn_selecionados = ids_ordenados.join(",");

    let alterado = if pedido.confirmar {
        let codificacao = codificacao_da_tela(&mime).ok_or(ErroIncluir::CharsetNaoSuportado)?;
        let servida = TelaServida {
            url: link.as_str(),
            html: &html,
            codificacao,
        };
        let mut campos: Vec<(&str, &str)> = Vec::with_capacity(2 + selecionados_ordenados.len());
        campos.push(("selBloco", pedido.bloco));
        campos.extend(selecionados_ordenados.iter().copied());
        campos.push(("hdnDocumentosItensSelecionados", &hdn_selecionados));
        let operacao = if pedido.disponibilizar {
            &INCLUIR_E_DISPONIBILIZAR
        } else {
            &INCLUIR_DOCUMENTO
        };
        let submissao = derivar_submissao(operacao, &instalacao, &servida, None, &campos)
            .map_err(ErroIncluir::from)?;
        let resposta = tentar_submissao_via(submissao, referencias.cookie(), |sub, cookie| {
            rede.post(sub, cookie)
        });
        let resposta = match resposta {
            Ok(RespostaDoEnvio::Redirecionamento(r))
                if if pedido.disponibilizar {
                    redirecionamento_da_inclusao_ou_disponibilizacao(
                        r.localizacao(),
                        r.url_do_envio(),
                        &aberto_tela.processo.id,
                        &aberto_tela.id_documento,
                        pedido.bloco,
                    )
                } else {
                    redirecionamento_da_inclusao(
                        r.localizacao(),
                        r.url_do_envio(),
                        &aberto_tela.processo.id,
                        &aberto_tela.id_documento,
                    )
                } =>
            {
                RespostaDaInclusao::Aceita
            }
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => RespostaDaInclusao::Recusada(
                ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
            ),
            _ => RespostaDaInclusao::SemAceiteComprovado,
        };

        let relido = if let Some(url) = lido.url_lista.as_deref() {
            match ler_detalhe_da_lista_via(
                referencias,
                &lido.unidade,
                TipoBloco::Assinatura,
                pedido.bloco,
                url,
                &colheita,
                &mut rede,
            ) {
                Err(crate::bloco_cli::FalhaLeitura::UnidadeInesperada) => ler_detalhe_tipado_via(
                    referencias,
                    Some(&lido.unidade),
                    TipoBloco::Assinatura,
                    pedido.bloco,
                    &colheita,
                    &mut rede,
                ),
                resultado => resultado,
            }
        } else {
            ler_detalhe_tipado_via(
                referencias,
                Some(&lido.unidade),
                TipoBloco::Assinatura,
                pedido.bloco,
                &colheita,
                &mut rede,
            )
        };
        let conferido = relido.map(|lido_apos| {
            let Leitura::Detalhe(detalhe_apos) = lido_apos.leitura else {
                return false;
            };
            let docs_ok = abertos.iter().all(|a| {
                detalhe_apos
                    .itens
                    .iter()
                    .any(|item| item.documento.as_deref() == Some(a.numero.as_str()))
            });
            let estado_ok =
                !pedido.disponibilizar || detalhe_apos.estado == EstadoDoBloco::Disponibilizado;
            docs_ok && estado_ok
        });
        conferir_resultado_post(resposta, conferido)?;
        true
    } else {
        false
    };

    let disponibilizado_depois = if alterado && pedido.disponibilizar {
        true
    } else {
        disponibilizado_antes
    };
    let documentos = abertos
        .into_iter()
        .zip(antes)
        .map(|(a, antes_i)| DocumentoNoLote {
            documento: a.numero,
            presente_antes: antes_i,
            presente_depois: antes_i || alterado,
        })
        .collect();
    Ok(PreviaDocumentalEmLote {
        bloco: pedido.bloco.to_owned(),
        documentos,
        disponibilizar: pedido.disponibilizar,
        disponibilizado_antes,
        disponibilizado_depois,
        presente_antes: false,
        confirmado: pedido.confirmar,
        alterado,
        presente_depois: alterado,
        requisicoes: usize::from(rede.feitas()),
    })
}
