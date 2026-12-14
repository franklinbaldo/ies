//! Ações da barra do processo, derivadas da unidade e anotação no SQLite.
//! Links assinados aqui são estritamente sintéticos; não há credencial.
use iesei::ciencia_processo::Estado as Ciencia;
use iesei::processos::ProcessoSimulado;
use std::fmt::Write as _;

mod conclusao;
mod reabertura;
pub(crate) use conclusao::concluir;
pub(crate) use reabertura::{complementar_tela, reabrir};

/// Renderiza apenas ações oferecidas pelo estado conhecido da origem.
pub(crate) fn acoes_do_processo(
    processo: &ProcessoSimulado,
    unidade_atual: &str,
    atribuicao_observada: bool,
    prazo_observado: bool,
    ciencia: &Ciencia,
    sobrestamento: Option<&iesei::sobrestamentos::Sobrestamento>,
) -> String {
    let mut links = String::new();
    let id = &processo.id;
    let assinatura = crate::protocolo_sintetico::INFRA_HASH;
    if sobrestamento.is_none() && processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(links, r#"<a href="controlador.php?acao=procedimento_sobrestar&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Sobrestar Processo</a>"#)
            .expect("formatação String");
    }
    if sobrestamento.is_some_and(|s| s.unidade == unidade_atual) {
        links.push_str(
            r##"<a href="#" onclick="removerSobrestamentoProcesso();">Retomar Processo</a>"##,
        );
    }
    if processo
        .aberto_em
        .iter()
        .any(|unidade| unidade == unidade_atual)
    {
        write!(
            links,
            r#"<a href="controlador.php?acao=procedimento_enviar&amp;acao_origem=arvore_visualizar&amp;id_procedimento={id}&amp;arvore=1&amp;infra_hash={assinatura}">Enviar</a>"#
        )
        .expect("formatação de String");
    }
    if processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(links, r#"<a href="controlador.php?acao=procedimento_anexar&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Anexar Processo</a>"#)
            .expect("formatação String");
    }
    // Hipótese sintética: a ação de bloco é oferecida na unidade aberta.
    if processo.aberto_em.iter().any(|u| u == unidade_atual) {
        links.push_str(r##"<a href="#" onclick="incluirEmBloco();">Incluir em Bloco</a>"##);
    }
    if processo.pode_incluir_documento(unidade_atual) {
        write!(
            links,
            r#"<a href="controlador.php?acao=documento_escolher_tipo&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Incluir Documento</a>"#
        )
        .expect("formatação de String");
    }
    if matches!(ciencia, Ciencia::Pendente) && processo.aberto_em.iter().any(|u| u == unidade_atual)
    {
        links.push_str(r##"<a href="#" onclick="cienciaProcesso();" title="Ciência">Ciência</a>"##);
    }
    if atribuicao_observada && processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(
            links,
            r#"<a href="controlador.php?acao=procedimento_atribuicao_cadastrar&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Atribuir Processo</a>"#
        )
        .expect("formatação de String");
    }

    if prazo_observado && processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(
            links,
            r#"<a href="controlador.php?acao=controle_prazo_definir&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Controle de Prazo</a>"#
        )
        .expect("formatação de String");
    }
    // Forma `tela` (SEI 4.1/5.0, card GO): link da tela "Conclusão de Processo".
    if processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(
            links,
            r#"<a href="controlador.php?acao=procedimento_concluir&amp;acao_origem=arvore_visualizar&amp;acao_retorno=arvore_visualizar&amp;id_procedimento={id}&amp;arvore=1&amp;infra_hash={assinatura}">Concluir Processo</a>"#
        )
        .expect("formatação de String");
    }
    // Anotação publicada só na unidade de origem aberta: ausência de
    // observação no SQLite não autoriza inventar o link.
    if processo.anotacao_origem.is_some()
        && processo.unidade_origem == unidade_atual
        && processo.aberto_em.iter().any(|u| u == unidade_atual)
    {
        write!(
            links,
            r#"<a href="controlador.php?acao=anotacao_registrar&amp;id_procedimento={id}&amp;infra_hash={assinatura}">Anotações</a>"#
        )
        .expect("formatação de String");
    }
    if processo.aberto_em.iter().any(|u| u == unidade_atual) {
        write!(
            links,
            r#"<a href="controlador.php?acao=protocolo_modelo_gerenciar&amp;acao_origem=arvore_visualizar&amp;acao_retorno=arvore_visualizar&amp;id_protocolo={id}&amp;arvore=1&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={assinatura}">Adicionar aos Favoritos</a>"#
        )
        .expect("formatação de String");
    }
    links
}
