use super::{Contexto, ErroDocumentoObter, FimDaLeitura, NoLido, Rede, fora_do_html, localizar};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    ErroArvore, ErroTelaDoProcesso, ler_tela_do_documento, nup_declarado_na_arvore,
};
use crate::dominio::IdProcedimento;
use crate::pesquisa_web::documentos::alvo_do_trabalho_documental;
use crate::pesquisa_web::redirecionamento::{
    OrigemDoTrabalho, ProcessoRedirecionado, conferir_trabalho, documento_do_trabalho,
};
use crate::processo_obter::abertura::{Lida, concluir, ler_arvore_aberta};
use crate::processo_obter::{EnvioDoProcesso, ErroProcessoObter, ResolvidoPor, SessaoDoProcesso};

pub(in crate::processo_obter) fn pela_oferta_da_busca<V: EnvioDoProcesso, F: FimDaLeitura>(
    contexto: &Contexto<'_>,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
    leitura: F,
) -> Result<Option<F::Lido>, ErroDocumentoObter> {
    let acao = AcaoDoSei::ProcedimentoTrabalhar;
    let alvo = alvo_do_trabalho_documental(numero);
    let Some(url) = contexto
        .chave(acao, &alvo)
        .and_then(|chave| contexto.indice.link(&contexto.instalacao, chave))
    else {
        return Ok(None);
    };
    let conferir = || {
        let oferta = conferir_trabalho(
            Some(url.url()),
            sessao.url_do_controle,
            &contexto.instalacao,
            OrigemDoTrabalho::Pesquisa,
        )
        .ok()?;
        let documento =
            IdProcedimento::novo(&documento_do_trabalho(&oferta.trabalho).ok()?).ok()?;
        Some((
            oferta.id,
            ProcessoRedirecionado {
                id: documento,
                trabalho: oferta.trabalho,
            },
        ))
    };
    let Some((processo, oferta)) = conferir() else {
        contexto.esquecer_link_lido(acao, &alvo, url.url());
        return Ok(None);
    };
    match ler_pelo_trabalho(
        contexto,
        rede,
        numero,
        leitura,
        oferta,
        Some(processo.as_str()),
    ) {
        Ok(lido) => Ok(Some(lido)),
        Err(
            ErroDocumentoObter::DocumentoAusenteDaArvore
            | ErroDocumentoObter::NumeroSeiDaArvoreDiferenteDoPedido
            | ErroDocumentoObter::Processo(
                ErroProcessoObter::RedirecionamentoNaoReconhecido
                | ErroProcessoObter::Tela(
                    ErroTelaDoProcesso::EnderecoDaArvoreDeOutroProcesso
                    | ErroTelaDoProcesso::EnderecoDaArvoreDeOutroDocumento
                    | ErroTelaDoProcesso::ArvoreAusenteNaTelaDoProcesso
                    | ErroTelaDoProcesso::IdentificacaoDaUnidadeAusenteNaTelaDoProcesso,
                )
                | ErroProcessoObter::Arvore(
                    ErroArvore::NoDoProcessoAusenteNaArvore
                    | ErroArvore::IdDoProcessoNaArvoreDiferenteDoAberto,
                ),
            ),
        ) => {
            contexto.esquecer_link_lido(acao, &alvo, url.url());
            Ok(None)
        }
        Err(erro) => Err(erro),
    }
}

pub(super) fn ler_pelo_trabalho<V: EnvioDoProcesso, F: FimDaLeitura>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
    leitura: F,
    redirecionado: ProcessoRedirecionado,
    processo_esperado: Option<&str>,
) -> Result<F::Lido, ErroDocumentoObter> {
    let processo = |erro| ErroDocumentoObter::Processo(erro);
    let id_documento = redirecionado.id.as_str();
    let trabalho = redirecionado.trabalho.as_str();
    let (html, mime) = match rede.get(trabalho).map_err(processo)? {
        Lida::Html { html, mime } => (html, mime),
        outra @ (Lida::Redirecionamento(_) | Lida::Login | Lida::Falha(_)) => {
            return Err(ErroDocumentoObter::Processo(fora_do_html(outra)));
        }
    };
    let (tela, id_procedimento) = ler_tela_do_documento(
        &contexto.instalacao,
        &html,
        id_documento,
        contexto.unidade_pedida,
    )
    .map_err(|e| ErroDocumentoObter::Processo(ErroProcessoObter::Tela(e)))?;
    if processo_esperado.is_some_and(|id| id != id_procedimento) {
        return Err(processo(ErroProcessoObter::Tela(
            ErroTelaDoProcesso::EnderecoDaArvoreDeOutroProcesso,
        )));
    }
    contexto.aprender_pesquisa_rapida(trabalho, &html, &mime, &tela.unidade);
    let html = match rede.get(tela.arvore.as_str()).map_err(processo)? {
        Lida::Html { html, .. } => html,
        outra @ (Lida::Redirecionamento(_) | Lida::Login | Lida::Falha(_)) => {
            return Err(ErroDocumentoObter::Processo(fora_do_html(outra)));
        }
    };
    let arvore_erro = |e| ErroDocumentoObter::Processo(ErroProcessoObter::Arvore(e));
    let nup = nup_declarado_na_arvore(&html)
        .ok_or(arvore_erro(ErroArvore::NoDoProcessoAusenteNaArvore))?;
    let contexto = contexto.com_nup(&nup);
    let aberta = ler_arvore_aberta(&contexto, &html, &id_procedimento).map_err(arvore_erro)?;
    if processo_esperado.is_none() {
        concluir(
            &contexto,
            &aberta.arvore,
            Some(trabalho),
            tela.arvore.as_str(),
        );
    }
    let aberta = crate::processo_obter::pastas::completar(&contexto, rede, &html, aberta)
        .map_err(processo)?;
    if processo_esperado.is_none() {
        contexto.aprender_documentos(&aberta.arvore, &aberta.html);
    }
    let Some(no) = aberta
        .arvore
        .documentos
        .iter()
        .find(|d| d.id == id_documento)
    else {
        return Err(ErroDocumentoObter::DocumentoAusenteDaArvore);
    };
    if no.numero_sei.as_deref() != Some(numero) {
        return Err(ErroDocumentoObter::NumeroSeiDaArvoreDiferenteDoPedido);
    }
    localizar(&aberta.arvore.documentos, numero)?;
    if processo_esperado.is_some() {
        // A oferta da busca referencia o documento. Só a árvore conferida
        // entra no índice de processo, depois de comprovar o número SEI.
        concluir(&contexto, &aberta.arvore, None, tela.arvore.as_str());
        contexto.aprender_documentos(&aberta.arvore, &aberta.html);
    }
    let lido = NoLido {
        html: &aberta.html,
        no,
        processo: &aberta.arvore.processo,
        unidade: Some(tela.unidade),
        resolvido_por: if processo_esperado.is_some() {
            ResolvidoPor::IndiceTrabalhar
        } else {
            ResolvidoPor::PesquisaRapida
        },
        trabalho: Some(redirecionado.trabalho),
        trabalho_processual: None,
        arvore_publicada: Some(&tela.arvore),
    };
    leitura.concluir(&contexto.instalacao, rede, lido, numero)
}
