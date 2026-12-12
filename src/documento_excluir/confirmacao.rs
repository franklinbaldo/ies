//! Confirma somente a exclusão que possui oferta ativa e releitura completa.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{
    ArvoreLida, EnderecoDaArvore, endereco::conferir_endereco_relativo_por, tela_do_no_do_documento,
};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::FalhaDoEnvio;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, pela_funcao};
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, SessaoDoProcesso, abrir_arvore_pelo_trabalho,
    reler_arvore_apos_escrita, reler_arvore_publicada, reler_arvore_publicada_com_unidade,
};
use crate::tela_html::{
    HtmlServido, arvore,
    javascript::{destinos_da_confirmacao_inline, variaveis_ativas_inline},
};
use anyhow::{Context, ensure};

pub(super) fn destino(
    instalacao: &Instalacao,
    tela_do_no: &str,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let funcoes = destinos_da_confirmacao_inline(&dom, "excluirDocumento")
        .context("FuncaoDeExclusaoDocumentalForaDaForma")?;
    let variaveis = variaveis_ativas_inline(&dom, "linkExcluirDocumento")
        .context("FuncaoDeExclusaoDocumentalForaDaForma")?;
    let href = match (funcoes.as_slice(), variaveis.as_slice()) {
        ([unica], []) | ([], [unica]) => unica,
        _ => anyhow::bail!("FuncaoDeExclusaoDocumentalAusenteOuAmbigua"),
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
    indice.esquecer_associacao_documental(&instalacao, &aberto.numero, processo, documento);
    let publicado = if let Some(endereco) = arvore_do_processo(aberto, processo) {
        let reler = if unidade_explicita {
            reler_arvore_publicada_com_unidade
        } else {
            reler_arvore_publicada
        };
        let unidade = aberto.unidade.as_deref().filter(|_| unidade_explicita);
        reler(
            sessao,
            &leitura(&nup, unidade, false),
            indice,
            rede,
            endereco,
            processo,
        )?
    } else {
        None
    };
    let pedido = leitura(&nup, aberto.unidade.as_deref(), true);
    let fresco = match publicado {
        Some(arvore) => arvore,
        None => {
            if let Some(trabalho) = aberto.trabalho_da_origem(sessao) {
                match abrir_arvore_pelo_trabalho(sessao, &pedido, indice, rede, trabalho, processo)?
                {
                    Some(arvore) => arvore,
                    None => reler_arvore_apos_escrita(sessao, &pedido, indice, rede)?,
                }
            } else {
                reler_arvore_apos_escrita(sessao, &pedido, indice, rede)?
            }
        }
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

fn arvore_do_processo<'a>(
    aberto: &'a DocumentoNaArvoreAberto,
    processo: &str,
) -> Option<&'a EnderecoDaArvore> {
    let endereco = aberto.arvore_publicada.as_ref()?;
    escopo_de_arvore_processual(endereco.as_str(), processo).then_some(endereco)
}

fn escopo_de_arvore_processual(url: &str, processo: &str) -> bool {
    let Ok(consulta) = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q)) else {
        return false;
    };
    let mut ids = consulta.valores("id_procedimento");
    let mut documentos = consulta.valores("id_documento");
    // A tela de processo pode publicar `id_documento=` como sentinela vazia.
    let documento_de_processo = matches!(
        (documentos.next(), documentos.next()),
        (None, None) | (Some(""), None)
    );
    consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(AcaoDoSei::ProcedimentoVisualizar.como_na_url())
        && ids.next() == Some(processo)
        && ids.next().is_none()
        && documento_de_processo
        && consulta.valores("id_protocolo").next().is_none()
}

pub(super) fn ausencia_comprovada(
    arvore: &ArvoreLida,
    processo: &str,
    documento: &str,
    numero: &str,
) -> bool {
    arvore.processo.id == processo
        && arvore.documentos_completos()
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

#[cfg(test)]
mod testes_arvore_processual {
    use super::escopo_de_arvore_processual;

    const BASE: &str = "https://sei.example/controlador.php?acao=procedimento_visualizar&id_procedimento=10&infra_sistema=1&infra_unidade_atual=2&infra_hash=ASSINADO";

    #[test]
    fn aceita_arvore_especifica_do_processo_e_recusa_vinculo_documental() {
        assert!(escopo_de_arvore_processual(BASE, "10"));
        assert!(!escopo_de_arvore_processual(BASE, "11"));
        assert!(!escopo_de_arvore_processual(
            &format!("{BASE}&id_documento=20"),
            "10"
        ));
        assert!(escopo_de_arvore_processual(
            &format!("{BASE}&id_documento="),
            "10"
        ));
        assert!(!escopo_de_arvore_processual(
            &format!("{BASE}&id_documento=&id_documento="),
            "10"
        ));
        assert!(!escopo_de_arvore_processual(
            &format!("{BASE}&id_procedimento=10"),
            "10"
        ));
        assert!(!escopo_de_arvore_processual(
            &BASE.replace(
                "acao=procedimento_visualizar",
                "acao=procedimento_trabalhar"
            ),
            "10"
        ));
    }
}
