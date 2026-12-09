//! Confirma somente a exclusão que possui oferta ativa e releitura completa.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    ArvoreLida, endereco::conferir_endereco_relativo_por, tela_do_no_do_documento,
};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::FalhaDoEnvio;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, pela_funcao};
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, SessaoDoProcesso, reler_arvore_apos_escrita,
    reler_arvore_publicada,
};
use crate::tela_html::{HtmlServido, arvore, javascript::destinos_da_confirmacao_inline};
use anyhow::{Context, ensure};

pub(super) fn destino(
    instalacao: &Instalacao,
    tela_do_no: &str,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
) -> anyhow::Result<String> {
    let destinos = destinos_da_confirmacao_inline(&arvore(html), "excluirDocumento")
        .context("FuncaoDeExclusaoDocumentalForaDaForma")?;
    let [href] = destinos.as_slice() else {
        anyhow::bail!("FuncaoDeExclusaoDocumentalAusenteOuAmbigua");
    };
    let acao = AcaoDoSei::DocumentoExcluir;
    conferir_endereco_relativo_por(instalacao, href, acao, "id_procedimento", processo)?;
    let url = conferir_endereco_relativo_por(instalacao, href, acao, "id_documento", documento)?;
    let consulta = ConsultaDoControlador::da_url(href.split_once('?').map(|(_, q)| q))?;
    let origem = ConsultaDoControlador::da_url(tela_do_no.split_once('?').map(|(_, q)| q))?;
    ensure!(
        consulta.sem_chaves_repetidas()
            && consulta.acao_de_origem() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
            && ["infra_sistema", "infra_unidade_atual"]
                .iter()
                .all(|campo| {
                    origem.unico(campo).is_ok_and(|valor| {
                        !valor.is_empty()
                            && valor.bytes().all(|b| b.is_ascii_digit())
                            && consulta.unico(campo) == Ok(valor)
                    })
                }),
        "ContextoDaExclusaoDocumentalDivergente"
    );
    Ok(url)
}

pub(super) fn confirmar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    aberto: &DocumentoNaArvoreAberto,
    unidade_explicita: bool,
) -> anyhow::Result<()> {
    let nup = NumeroProcesso::novo(&aberto.processo.nup)?;
    let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
    let processo = &aberto.processo.id;
    let documento = &aberto.id_documento;
    let tela_do_no = tela_do_no_do_documento(&instalacao, &aberto.html, processo, documento)?;
    let (html, _) = obter_tela(rede, &aberto.cookie, &tela_do_no)?;
    let url = destino(&instalacao, &tela_do_no, &html, processo, documento)?;
    let envio = pela_funcao(
        rede,
        &aberto.cookie,
        &url,
        FalhaDoEnvio::RedirecionamentoNaFuncao,
    );
    indice.esquecer_documento_excluido(&instalacao, &aberto.numero, processo, documento);
    let pedido = leitura(&nup, aberto.unidade.as_deref(), true);
    let fresco = if !unidade_explicita
        && let (Some(endereco), Some(unidade)) =
            (&aberto.endereco_da_arvore, aberto.unidade.as_deref())
        && oferta_da_arvore_processual(sessao, endereco.as_str(), processo, unidade)
    {
        let mut pedido_publicado = pedido;
        pedido_publicado.unidade = None;
        pedido_publicado.unidade_exigida = false;
        match reler_arvore_publicada(sessao, &pedido_publicado, indice, rede, endereco, processo)? {
            Some(arvore) => arvore,
            None => reler_arvore_apos_escrita(sessao, &pedido, indice, rede)?,
        }
    } else {
        reler_arvore_apos_escrita(sessao, &pedido, indice, rede)?
    };
    ensure!(
        ausencia_comprovada(&fresco, processo, documento, &aberto.numero),
        "ExclusaoDocumentalNaoVerificada: confira antes de repetir"
    );
    if let Some(falha) = envio {
        return Err(falha).context("ExclusaoDocumentalIncerta: confira antes de repetir");
    }
    Ok(())
}

/// A unidade veio da tela `procedimento_trabalhar`; a árvore só é reutilizada
/// se a oferta literal também for do processo e da unidade desta sessão.
fn oferta_da_arvore_processual(
    sessao: &SessaoDoProcesso<'_>,
    url: &str,
    processo: &str,
    unidade: &str,
) -> bool {
    let Ok(consulta) = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q)) else {
        return false;
    };
    let (Ok(sistema), Ok(unidade_id)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return false;
    };
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(processo)
        && consulta.valores("id_documento").next().is_none()
        && consulta.valores("id_protocolo").next().is_none()
        && consulta.unico("infra_sistema") == Ok(sistema)
        && consulta.unico("infra_unidade_atual") == Ok(unidade_id)
        && !unidade.trim().is_empty()
}

pub(super) fn ausencia_comprovada(
    arvore: &ArvoreLida,
    processo: &str,
    documento: &str,
    numero: &str,
) -> bool {
    arvore.processo.id == processo
        && arvore.documentos_incluidos
        && !arvore.pastas_nao_carregadas
        && arvore.aviso_leitura_parcial.is_none()
        && !arvore
            .documentos
            .iter()
            .any(|no| no.id == documento || no.numero_sei.as_deref() == Some(numero))
        && !arvore.documentos_movidos.iter().any(|no| {
            no.id == documento
                || no.id.split_once('-').is_some_and(|(id, _)| id == documento)
                || no.numero_sei.as_deref() == Some(numero)
        })
}
