//! `documento DOC` pelo índice e por `--processo NUP` (Refs #60, fatia 2;
//! contracts/cli/documento-obter-web.md).
//!
//! - **Índice** (número SEI → processo `P` e documento `M`, aprendidos de
//!   toda árvore lida): link da árvore de `P` guardado nesta geração (2
//!   requisições), link `procedimento_trabalhar` guardado (3) e a entrada
//!   sem assinatura `procedimento_trabalhar&id_procedimento=P&id_documento=M`
//!   da lista branca (4). Palpite desmentido é esquecido e o comando cai
//!   **uma vez** na pesquisa rápida; nada se repete.
//! - **`--processo NUP`**: a abertura de `processo NUP` e o documento na
//!   árvore pelo número (a15), com as pastas abertas só se ele não estiver
//!   à vista.
use super::abertura::{ArvoreAberta, Contexto, Lida, Rede, fora_de_palpite};
use super::documento::{ErroDocumentoObter, FimDaLeitura, NoLido, localizar, pela_oferta_da_busca};
use super::fluxo::{abrir_processo, link_da_arvore, link_de_trabalho};
use super::login::{DestinoDoRedirecionamento, destino};
use super::{EnvioDoProcesso, ErroProcessoObter, ResolvidoPor, SessaoDoProcesso};
use crate::arvore_processo::{ErroTelaDoProcesso, ler_tela_do_documento};
use crate::indice_local::{
    AceiteDaEntrada, DocumentoGuardado, url_da_entrada_por_id_com_documento,
};
use crate::pesquisa_web::redirecionamento::{
    ErroRedirecionamentoDaPesquisa as Redir, OrigemDoTrabalho, conferir_trabalho,
};

type Aberto = (ArvoreAberta, Option<String>, ResolvidoPor);

/// `Ok(None)`: sem palpite no índice, ou palpite desmentido (esquecido).
pub(super) fn pelo_indice<V: EnvioDoProcesso, F: FimDaLeitura>(
    contexto: &Contexto<'_>,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
    leitura: F,
    unidade_exigida: bool,
) -> Result<Option<F::Lido>, ErroDocumentoObter> {
    let (indice, instalacao) = (contexto.indice, &contexto.instalacao);
    let Some(guardado) = indice.documento_por_numero(instalacao, numero) else {
        return pela_oferta_da_busca(contexto, sessao, rede, numero, leitura);
    };
    let Some(nup) = indice.nup_por_id(instalacao, &guardado.id_procedimento) else {
        return pela_oferta_da_busca(contexto, sessao, rede, numero, leitura);
    };
    let processo = contexto.com_nup(&nup);
    if let Some(lido) = leitura.pela_lista_guardada(
        &processo,
        rede,
        &guardado.id_procedimento,
        &guardado.id_documento,
        numero,
        &nup,
    )? {
        return Ok(Some(lido));
    }
    let arvore_guardada = if unidade_exigida {
        None
    } else {
        link_da_arvore(&processo, rede)?
    };
    let aberto = match arvore_guardada {
        Some(aberto) => Some(aberto),
        None => {
            if leitura.aceita_arvore_documental()
                && !unidade_exigida
                && contexto.unidade_pedida.is_none()
            {
                match pelo_link_documental(&processo, sessao, rede, numero, leitura)? {
                    ResultadoDoLinkDocumental::Lido(lido) => return Ok(Some(lido)),
                    ResultadoDoLinkDocumental::AssociacaoDesmentida => {
                        return pela_oferta_da_busca(contexto, sessao, rede, numero, leitura);
                    }
                    ResultadoDoLinkDocumental::SemOferta => {}
                }
            }
            match link_de_trabalho(&processo, sessao, rede)? {
                Some(aberto) => Some(aberto),
                None => {
                    if let Some(lido) =
                        pela_oferta_da_busca(contexto, sessao, rede, numero, leitura)?
                    {
                        return Ok(Some(lido));
                    }
                    entrada_com_documento(&processo, rede, &guardado, numero)?
                }
            }
        }
    };
    let Some((arvore_aberta, unidade, resolvido_por)) = aberto else {
        return Ok(None);
    };
    // A árvore contraditória invalida o palpite mesmo quando localizar
    // recusa o número repetido. Nenhuma URL de conteúdo será consultada.
    processo.aprender_documentos(&arvore_aberta.arvore, &arvore_aberta.html);
    let no = localizar(&arvore_aberta.arvore.documentos, numero)?;
    let Some(no) = no else {
        indice.esquecer_associacao_documental(
            instalacao,
            numero,
            &guardado.id_procedimento,
            &guardado.id_documento,
        );
        return pela_oferta_da_busca(contexto, sessao, rede, numero, leitura);
    };
    let lido = NoLido {
        html: &arvore_aberta.html,
        no,
        processo: &arvore_aberta.arvore.processo,
        unidade,
        resolvido_por,
        trabalho: None,
        trabalho_processual: None,
        arvore_publicada: arvore_aberta.endereco.as_ref(),
    };
    leitura.concluir(instalacao, rede, lido, numero).map(Some)
}

/// `--processo NUP`: o processo pelo caminho mais barato de `processo NUP`
/// e o único documento da árvore com o número pedido.
pub(super) fn pelo_processo<V: EnvioDoProcesso, F: FimDaLeitura>(
    contexto: &Contexto<'_>,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
    leitura: F,
    unidade_exigida: bool,
) -> Result<F::Lido, ErroDocumentoObter> {
    if !unidade_exigida
        && contexto.unidade_pedida.is_none()
        && let ResultadoDoLinkDocumental::Lido(lido) =
            pelo_link_documental(contexto, sessao, rede, numero, leitura)?
    {
        return Ok(lido);
    }
    let (aberta, unidade, resolvido_por) = abrir_processo(contexto, sessao, rede, unidade_exigida)?;
    let no = localizar(&aberta.arvore.documentos, numero)?
        .ok_or(ErroDocumentoObter::NumeroSeiAusenteDaArvoreDoProcesso)?;
    let lido = NoLido {
        html: &aberta.html,
        no,
        processo: &aberta.arvore.processo,
        unidade,
        resolvido_por,
        trabalho: None,
        trabalho_processual: aberta.trabalho_observado.as_deref(),
        arvore_publicada: aberta.endereco.as_ref(),
    };
    leitura.concluir(&contexto.instalacao, rede, lido, numero)
}

enum ResultadoDoLinkDocumental<T> {
    SemOferta,
    AssociacaoDesmentida,
    Lido(T),
}

fn pelo_link_documental<V: EnvioDoProcesso, F: FimDaLeitura>(
    contexto: &Contexto<'_>,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
    leitura: F,
) -> Result<ResultadoDoLinkDocumental<F::Lido>, ErroDocumentoObter> {
    let (indice, instalacao) = (contexto.indice, &contexto.instalacao);
    let Some(documento) = indice.documento_por_numero(instalacao, numero) else {
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    };
    if indice.id_por_nup(instalacao, contexto.nup).as_deref()
        != Some(documento.id_procedimento.as_str())
    {
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    }
    let alvo = crate::documento_mover::alvo_documental(
        &documento.id_procedimento,
        &documento.id_documento,
    );
    let Some(chave) = contexto.chave(crate::acao_do_sei::AcaoDoSei::ProcedimentoVisualizar, &alvo)
    else {
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    };
    let Some(url) = indice.link(instalacao, chave) else {
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    };
    let url = url.url();
    let sistema =
        crate::consulta_do_controlador::id_decimal(sessao.url_do_controle, "infra_sistema");
    let unidade = contexto.unidade_id.as_deref();
    if !sistema.is_ok_and(|sistema| {
        unidade.is_some_and(|unidade| {
            crate::documento_mover::url_de_arvore_documental(
                url,
                &documento.id_procedimento,
                &documento.id_documento,
                sistema,
                unidade,
            )
        })
    }) {
        indice.esquecer_link_lido(instalacao, chave, url);
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    }
    let html = match rede.get(url)? {
        Lida::Html { html, .. } => html,
        Lida::Redirecionamento(local)
            if destino(local.as_deref()) == DestinoDoRedirecionamento::Login =>
        {
            return Err(ErroDocumentoObter::Processo(
                ErroProcessoObter::SessaoEncerrada(crate::erro_publico::SessaoEncerrada),
            ));
        }
        Lida::Redirecionamento(_) => {
            indice.esquecer_link_lido(instalacao, chave, url);
            return Ok(ResultadoDoLinkDocumental::SemOferta);
        }
        Lida::Login => {
            return Err(ErroDocumentoObter::Processo(
                ErroProcessoObter::SessaoEncerrada(crate::erro_publico::SessaoEncerrada),
            ));
        }
        Lida::Falha(falha) if falha.status_http().is_some_and(|http| http.status == 404) => {
            indice.esquecer_link_lido(instalacao, chave, url);
            return Ok(ResultadoDoLinkDocumental::SemOferta);
        }
        Lida::Falha(falha) => {
            return Err(ErroDocumentoObter::Processo(ErroProcessoObter::Transporte(
                falha,
            )));
        }
    };
    let Ok(aberta) = super::abertura::ler_arvore_da_pagina(
        instalacao,
        contexto.nup,
        &html,
        &documento.id_procedimento,
    ) else {
        indice.esquecer_link_lido(instalacao, chave, url);
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    };
    if !aberta.arvore.documentos_incluidos || aberta.arvore.pastas_nao_carregadas {
        indice.esquecer_link_lido(instalacao, chave, url);
        return Ok(ResultadoDoLinkDocumental::SemOferta);
    }
    let documentos = &aberta.arvore.documentos;
    let no = localizar(documentos, numero)?;
    let selecionado = no.filter(|no| {
        no.id == documento.id_documento
            && documentos
                .iter()
                .filter(|d| d.id == documento.id_documento)
                .count()
                == 1
    });
    let Some(no) = selecionado else {
        indice.esquecer_link_lido(instalacao, chave, url);
        indice.esquecer_associacao_documental(
            instalacao,
            numero,
            &documento.id_procedimento,
            &documento.id_documento,
        );
        return Ok(ResultadoDoLinkDocumental::AssociacaoDesmentida);
    };
    let lido = NoLido {
        html: &html,
        no,
        processo: &aberta.arvore.processo,
        unidade: None,
        resolvido_por: ResolvidoPor::IndiceLink,
        trabalho: None,
        trabalho_processual: None,
        arvore_publicada: None,
    };
    leitura
        .concluir(instalacao, rede, lido, numero)
        .map(ResultadoDoLinkDocumental::Lido)
}

/// A entrada sem assinatura com documento (ADR 0003, lista branca): 302
/// para a mesma ação assinada com os dois ids, tela que seleciona `M` no
/// processo `P`, árvore. Só onde nenhuma das formas foi recusada; o aceite
/// e a recusa característica desta forma são registrados à parte.
fn entrada_com_documento<V: EnvioDoProcesso>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
    guardado: &DocumentoGuardado,
    numero: &str,
) -> Result<Option<Aberto>, ErroProcessoObter> {
    let (indice, instalacao) = (contexto.indice, &contexto.instalacao);
    let (id, documento) = (&guardado.id_procedimento, &guardado.id_documento);
    let recusada = indice.entrada_por_id(instalacao) == Some(AceiteDaEntrada::Recusada)
        || indice.entrada_por_id_com_documento(instalacao) == Some(AceiteDaEntrada::Recusada);
    // Um passo anterior desmentiu o par NUP ↔ P: o palpite não vale mais.
    if recusada || indice.id_por_nup(instalacao, contexto.nup).as_ref() != Some(id) {
        return Ok(None);
    }
    // Atalho por id é melhor esforço: id guardado fora da forma cai no caminho comum.
    let Ok(url) = url_da_entrada_por_id_com_documento(instalacao, id, documento) else {
        return Ok(None);
    };
    let localizacao = match rede.get(&url)? {
        Lida::Redirecionamento(localizacao) => localizacao,
        Lida::Login => {
            return Err(ErroProcessoObter::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        Lida::Html { .. } => return Err(ErroProcessoObter::RespostaDaEntradaPorIdNaoReconhecida),
        Lida::Falha(falha) => return Err(ErroProcessoObter::Transporte(falha)),
    };
    match destino(localizacao.as_deref()) {
        DestinoDoRedirecionamento::RecusaSemAssinatura => {
            // A recusa derrubou a sessão: registrar e parar, sem relogin.
            indice.registrar_entrada_por_id_com_documento(instalacao, false);
            return Err(ErroProcessoObter::EntradaPorIdRecusada);
        }
        DestinoDoRedirecionamento::Login => {
            return Err(ErroProcessoObter::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        DestinoDoRedirecionamento::Outro => {}
    }
    let origem = OrigemDoTrabalho::EntradaPorIdComDocumento { id, documento };
    let esquecer = || indice.esquecer_associacao_documental(instalacao, numero, id, documento);
    let trabalho = match conferir_trabalho(localizacao.as_deref(), &url, instalacao, origem) {
        Ok(redirecionado) => redirecionado.trabalho,
        Err(
            Redir::IdProcedimentoDoRedirecionamentoDiferenteDoPedido
            | Redir::IdDocumentoDoRedirecionamentoDiferenteDoPedido,
        ) => {
            indice.registrar_entrada_por_id_com_documento(instalacao, true);
            esquecer();
            return Ok(None);
        }
        Err(erro) => return Err(ErroProcessoObter::Redirecionamento(erro)),
    };
    indice.registrar_entrada_por_id_com_documento(instalacao, true);
    let (html, mime) = match rede.get(trabalho.as_str())? {
        Lida::Html { html, mime } => (html, mime),
        Lida::Redirecionamento(local) => return Err(fora_de_palpite(local.as_deref())),
        Lida::Login => {
            return Err(ErroProcessoObter::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        Lida::Falha(falha) => return Err(ErroProcessoObter::Transporte(falha)),
    };
    let tela = match ler_tela_do_documento(instalacao, &html, documento, contexto.unidade_pedida) {
        Ok((tela, processo)) if processo == *id => tela,
        Ok(_) | Err(ErroTelaDoProcesso::EnderecoDaArvoreDeOutroDocumento) => {
            esquecer();
            return Ok(None);
        }
        Err(erro) => return Err(ErroProcessoObter::Tela(erro)),
    };
    match rede.abrir_da_tela(contexto, trabalho.as_str(), (&html, &mime), tela, id) {
        Ok((aberta, unidade)) => Ok(Some((
            aberta,
            Some(unidade),
            ResolvidoPor::IndiceEntradaDocumento,
        ))),
        Err(ErroProcessoObter::Arvore(erro)) if erro.diverge_do_pedido() => {
            indice.esquecer_processo(instalacao, contexto.nup, id);
            esquecer();
            Ok(None)
        }
        Err(erro) => Err(erro),
    }
}

#[cfg(test)]
mod tests {
    use crate::acao_do_sei::AcaoDoSei;
    use crate::arvore_processo::tests::{NUP, arvore, no_documento, no_processo};
    use crate::documento::NumeroDocumento;

    use crate::processo_obter::tests_apoio::*;
    use crate::processo_obter::{
        ErroDocumentoObter, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso, obter_documento,
    };
    use crate::transporte::sessao::CookieDaSessao;

    #[test]
    fn bdd_60_05_indice_ambiguo_nao_preserva_palpite_antigo() {
        // Teste tecnico do BDD-60-05: leitura pelo indice com numeros duplicados.
        let amb = ambiente();
        let inst = instalacao();
        amb.indice.registrar_processo(&inst, NUP, ID);
        amb.indice
            .registrar_documentos(&inst, ID, &[("0000101", "99")]);
        let geracao = geracao();
        amb.indice
            .registrar_link(
                &inst,
                chave(&geracao, AcaoDoSei::ProcedimentoVisualizar, ID),
                &url_arvore(ID),
            )
            .unwrap();
        let duplicado = arvore(&[
            no_processo(0, ID, NUP),
            no_documento(1, "21", ID, "0000101"),
            no_documento(2, "23", ID, "0000101"),
        ]);
        let numero = NumeroDocumento::novo("0000101").unwrap();
        let url = url_controle();
        let sessao = SessaoDoProcesso {
            url_do_controle: &url,
            origem: ORIGEM,
            cookie: &CookieDaSessao::ler(&amb.cookie),
        };
        let pedido = PedidoDoDocumento {
            numero: &numero,
            unidade: None,
            processo: None,
            anexo: PedidoDoAnexo::default(),
        };
        let mut rede = Roteiro::novo(vec![ok(duplicado)]);
        let resultado = obter_documento(&sessao, &pedido, &amb.indice, &mut rede);
        assert_eq!(
            resultado.unwrap_err(),
            ErroDocumentoObter::NumeroSeiRepetidoNaArvore
        );
        assert_eq!(rede.pedidos, [get(&url_arvore(ID))]);
        assert!(amb.indice.documento_por_numero(&inst, "0000101").is_none());
    }
}
