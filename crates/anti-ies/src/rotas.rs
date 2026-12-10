//! Rotas HTTP da simulação; um estado SQLite compartilhado entre capacidades.
use crate::{
    Resposta, controlar, documento_arvore, documento_cancelar, documento_ciencia,
    documento_versoes, documentos, editor_documento, eh_controlador_sei, nivel_de_detalhe,
    parametro_unico, pdf_externo, pesquisa_documento, prazo_processo, processo_andamento,
    processo_anexacao, processo_atribuicao, processo_ciencia, processo_criacao, processo_envio,
    processo_marcadores, processo_relacionar, processo_sobrestamento, retorno_programado,
    validacao_acesso,
};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

mod catalogos;
mod documentais;
mod navegacao;
mod sessao;
use navegacao::{trabalhar_protocolo, visualizar};
use sessao::RotaAjax;

/// Resolve uma única operação a partir do estado da instalação e do cenário.
#[expect(
    clippy::too_many_lines,
    reason = "Despachante de ações HTTP: cada capacidade permanece em módulo próprio"
)]
pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &[u8],
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if eh_controlador_sei(alvo)
        && let Some(id) = parametro_unico(alvo, "id_procedimento")
    {
        match iesei::processo_excluido::confirma_id(banco, instalacao, cenario, id) {
            Ok(true) => return Resposta::nova(crate::Estado::NaoEncontrado),
            Err(_) => return Resposta::nova(crate::Estado::DadosInsuficientes),
            Ok(false) => {}
        }
    }
    let ajax = RotaAjax::identificar(alvo);
    if let Some(recusa) = ajax.recusa_sessao(alvo, banco, instalacao, cenario) {
        return recusa;
    }
    if matches!(
        parametro_unico(alvo, "acao"),
        Some("documento_receber" | "documento_upload_anexo")
    ) && eh_controlador_sei(alvo)
    {
        return pdf_externo::atender(metodo, alvo, corpo, banco, instalacao, cenario)
            .unwrap_or_else(|| Resposta::nova(crate::Estado::NaoImplementado));
    }
    let Ok(corpo) = std::str::from_utf8(corpo) else {
        return Resposta::nova(crate::Estado::RequisicaoInvalida);
    };
    if let Some(resposta) =
        crate::grupo_email::rotear(metodo, alvo, corpo, banco, instalacao, cenario)
    {
        return resposta;
    }
    if ajax.pesquisa {
        return pesquisa_documento::avancada::autocompletar(
            metodo, alvo, corpo, banco, instalacao, cenario,
        );
    }
    if ajax.contato {
        return pesquisa_documento::contato::autocompletar(
            metodo, alvo, corpo, banco, instalacao, cenario,
        );
    }
    if let Some(resposta) = catalogos::rotear(metodo, alvo, corpo, banco, instalacao, cenario) {
        return resposta;
    }
    if let Some(acao) = ajax.acesso_externo {
        return crate::processo_acessos_externos::liberacao::consultar(
            metodo, alvo, corpo, banco, instalacao, cenario, acao,
        );
    }
    if let Some(resposta) = documentais::rotear(metodo, alvo, corpo, banco, instalacao, cenario) {
        return resposta;
    }
    match parametro_unico(alvo, "acao") {
        Some("usuario_validar_acesso") if eh_controlador_sei(alvo) => {
            validacao_acesso::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_enviar" | "anotacao_registrar") if eh_controlador_sei(alvo) => {
            processo_envio::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        None if ajax.hipotese => {
            processo_criacao::consultar_hipotese(metodo, alvo, corpo, instalacao)
        }
        None if ajax.assunto => {
            processo_criacao::autocompletar_assunto(metodo, alvo, corpo, instalacao)
        }
        None if ajax.interessado => {
            processo_criacao::autocompletar_interessado(metodo, alvo, corpo, instalacao)
        }
        None if ajax.bloco => crate::bloco_destino_sintetico::autocompletar(
            metodo, alvo, corpo, banco, instalacao, cenario,
        ),
        None if ajax.grupo => {
            crate::grupo_envio::autocompletar(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        None if parametro_unico(alvo, "acao_ajax")
            == Some("unidade_auto_completar_envio_processo") =>
        {
            processo_envio::autocompletar(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        None if ajax.texto_padrao => {
            documentos::autocompletar(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_configurar_detalhe") if eh_controlador_sei(alvo) => {
            nivel_de_detalhe::responder(metodo, corpo, banco, instalacao, cenario)
        }
        Some(crate::unidade_painel::ACAO) if eh_controlador_sei(alvo) => {
            crate::unidade_painel::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_controlar") if eh_controlador_sei(alvo) => {
            navegacao::controle_com_menus(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_escolher_tipo" | "procedimento_gerar") if eh_controlador_sei(alvo) => {
            processo_criacao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_duplicar") if eh_controlador_sei(alvo) => {
            crate::processo_duplicacao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_alterar" | "procedimento_consultar") if eh_controlador_sei(alvo) => {
            processo_criacao::propriedades(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::desempenho::ACAO) if eh_controlador_sei(alvo) => {
            crate::desempenho::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_consultar_historico" | "procedimento_atualizar_andamento")
            if eh_controlador_sei(alvo) =>
        {
            processo_andamento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(
            "acompanhamento_gerenciar" | "acompanhamento_cadastrar" | "acompanhamento_excluir",
        ) if eh_controlador_sei(alvo) => {
            crate::processo_acompanhar::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("comentario_listar" | "comentario_cadastrar") if eh_controlador_sei(alvo) => {
            crate::processo_comentarios::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(
            crate::processo_acessos_externos::ACAO
            | crate::processo_acessos_externos::ACAO_CANCELAR
            | crate::processo_acessos_externos::liberacao::ACAO,
        ) if eh_controlador_sei(alvo) => crate::processo_acessos_externos::responder(
            metodo, alvo, corpo, banco, instalacao, cenario,
        ),
        Some(crate::processo_pontos_controle::ACAO) if eh_controlador_sei(alvo) => {
            crate::processo_pontos_controle::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some("procedimento_concluir") if eh_controlador_sei(alvo) => {
            crate::processo_barra::concluir(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_reabrir") if eh_controlador_sei(alvo) => {
            crate::processo_barra::reabrir(metodo, alvo, banco, instalacao, cenario)
        }
        Some("procedimento_anexar") if eh_controlador_sei(alvo) => {
            processo_anexacao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        None if parametro_unico(alvo, "acao_ajax") == Some("procedimento_anexacao_verificar") => {
            processo_anexacao::consulta(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_sobrestar" | "procedimento_remover_sobrestamento")
            if eh_controlador_sei(alvo) =>
        {
            processo_sobrestamento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(
            "andamento_marcador_gerenciar"
            | "andamento_marcador_remover"
            | "andamento_marcador_cadastrar",
        ) if eh_controlador_sei(alvo) => {
            processo_marcadores::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_atribuicao_cadastrar") if eh_controlador_sei(alvo) => {
            processo_atribuicao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("controle_prazo_definir") if eh_controlador_sei(alvo) => {
            prazo_processo::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("controle_prazo_listar" | "controle_prazo_excluir") if eh_controlador_sei(alvo) => {
            prazo_processo::responder_lista(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_relacionar" | "procedimento_excluir_relacionamento")
            if eh_controlador_sei(alvo) =>
        {
            processo_relacionar::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_excluir") if eh_controlador_sei(alvo) => {
            crate::processo_excluir::responder(metodo, alvo, banco, instalacao, cenario)
        }
        None if parametro_unico(alvo, "acao_ajax") == Some("protocolo_RI1023") => {
            processo_anexacao::identificar(metodo, alvo, corpo, banco, instalacao, cenario)
                .unwrap_or_else(|| {
                    processo_relacionar::consulta(metodo, alvo, corpo, banco, instalacao, cenario)
                })
        }
        Some("protocolo_pesquisar") if eh_controlador_sei(alvo) => {
            pesquisa_documento::responder_pesquisa(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("protocolo_pesquisa_rapida") if eh_controlador_sei(alvo) => {
            pesquisa_documento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("bloco_assinatura_listar" | "bloco_interno_listar" | "bloco_reuniao_listar")
            if eh_controlador_sei(alvo) =>
        {
            crate::blocos::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::bloco_disponibilizar_sintetico::ACAO) if eh_controlador_sei(alvo) => {
            crate::bloco_disponibilizar_sintetico::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some(crate::blocos::excluir::ACAO) if eh_controlador_sei(alvo) => {
            crate::blocos::excluir::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::blocos::cancelar_disponibilizacao::ACAO) if eh_controlador_sei(alvo) => {
            crate::blocos::cancelar_disponibilizacao::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some(crate::blocos::concluir::ACAO) if eh_controlador_sei(alvo) => {
            crate::blocos::concluir::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::blocos::reabrir::ACAO) if eh_controlador_sei(alvo) => {
            crate::blocos::reabrir::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::blocos::devolver::ACAO) if eh_controlador_sei(alvo) => {
            crate::blocos::devolver::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("bloco_assinatura_alterar") if eh_controlador_sei(alvo) => {
            crate::bloco_destino_sintetico::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some("bloco_assinatura_cadastrar") if eh_controlador_sei(alvo) => {
            crate::blocos::cadastro(metodo, corpo, banco, instalacao, cenario)
        }
        Some("bloco_escolher") if eh_controlador_sei(alvo) => {
            crate::bloco_escolher::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("bloco_selecionar_processo" | "rel_bloco_protocolo_cadastrar")
            if eh_controlador_sei(alvo) =>
        {
            crate::bloco_detalhe::responder_inclusao_processual(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some(crate::bloco_detalhe::anotar::ACAO) if eh_controlador_sei(alvo) => {
            crate::bloco_detalhe::anotar::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::bloco_detalhe::retirar::ACAO) if eh_controlador_sei(alvo) => {
            crate::bloco_detalhe::retirar::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            )
        }
        Some("rel_bloco_protocolo_listar") if eh_controlador_sei(alvo) => {
            crate::bloco_detalhe::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Some("retorno_programado_listar") => {
            retorno_programado(metodo, alvo, banco, instalacao, cenario)
        }
        Some("documento_escolher_tipo") if eh_controlador_sei(alvo) => {
            pdf_externo::complementar_escolha(
                documentos::atender(metodo, alvo, corpo, banco, instalacao, cenario),
                alvo,
                banco,
                instalacao,
                cenario,
            )
        }
        Some("gerar_estatisticas_unidade") if eh_controlador_sei(alvo) => {
            crate::estatisticas_unidade::responder(metodo, corpo, banco, instalacao, cenario)
        }
        Some("documento_alterar") if eh_controlador_sei(alvo) => {
            crate::documento_alterar::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_gerar_multiplo") if eh_controlador_sei(alvo) => {
            crate::documento_incluir::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_gerar") if eh_controlador_sei(alvo) => {
            documentos::atender(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some(crate::documento_excluir::ACAO) if eh_controlador_sei(alvo) => {
            crate::documento_excluir::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("arvore_visualizar") if eh_controlador_sei(alvo) => {
            let redirecionada_da_alteracao =
                parametro_unico(alvo, "acao_origem") == Some("procedimento_alterar");
            let resposta = redirecionada_da_alteracao
                .then(|| processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario))
                .flatten()
                .or_else(|| processo_sobrestamento::tela(metodo, alvo, banco, instalacao, cenario))
                .or_else(|| processo_ciencia::tela(metodo, alvo, banco, instalacao, cenario))
                .or_else(|| documento_ciencia::tela(metodo, alvo, banco, instalacao, cenario))
                .or_else(|| processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario))
                .unwrap_or_else(|| {
                    pdf_externo::complementar_arvore(
                        documentos::atender(metodo, alvo, corpo, banco, instalacao, cenario),
                        alvo,
                        banco,
                        instalacao,
                        cenario,
                    )
                });
            let resposta = crate::bloco_detalhe::complementar_tela_processual(
                resposta, metodo, alvo, banco, instalacao, cenario,
            );
            let resposta = crate::processo_barra::complementar_tela(
                resposta, metodo, alvo, banco, instalacao, cenario,
            );
            let resposta = crate::documento_email::complementar_no(
                resposta, metodo, alvo, banco, instalacao, cenario,
            );
            let resposta = crate::documento_excluir::complementar_no(
                resposta, metodo, alvo, banco, instalacao, cenario,
            );
            crate::processo_excluir::complementar_tela(
                resposta, metodo, alvo, banco, instalacao, cenario,
            )
        }
        Some("procedimento_trabalhar")
            if eh_controlador_sei(alvo)
                // Duplicacao ou vazio de protocolo/processo nao equivalem a ausencia.
                // Validar antes de qualquer ramo que possa escolher outra rota.
                && ["id_protocolo", "id_procedimento"]
                    .iter()
                    .any(|nome| documento_versoes::parametro(alvo, nome).is_err()) =>
        {
            Resposta::nova(crate::Estado::RequisicaoInvalida)
        }
        Some("procedimento_trabalhar")
            if eh_controlador_sei(alvo)
                // Identidade documental inválida também deve chegar ao
                // validador, nunca cair silenciosamente na rota de processo.
                && !matches!(
                    documento_arvore::identidade_documental(alvo, true),
                    Ok(None)
                ) =>
        {
            documento_arvore::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Some("procedimento_trabalhar")
            if eh_controlador_sei(alvo) && parametro_unico(alvo, "id_procedimento").is_some() =>
        {
            processo_envio::navegacao(metodo, alvo, banco, instalacao, cenario).unwrap_or_else(
                || documentos::atender(metodo, alvo, corpo, banco, instalacao, cenario),
            )
        }
        Some("procedimento_visualizar") if eh_controlador_sei(alvo) => {
            visualizar(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_trabalhar")
            if eh_controlador_sei(alvo) && parametro_unico(alvo, "id_protocolo").is_some() =>
        {
            trabalhar_protocolo(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_ciencia") if eh_controlador_sei(alvo) => {
            processo_ciencia::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Some("protocolo_ciencia_listar")
            if eh_controlador_sei(alvo) && parametro_unico(alvo, "id_documento").is_none() =>
        {
            processo_ciencia::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Some("documento_ciencia" | "protocolo_ciencia_listar") if eh_controlador_sei(alvo) => {
            documento_ciencia::responder(metodo, alvo, banco, instalacao, cenario)
        }
        Some("documento_enviar_email" | "procedimento_enviar_email")
            if eh_controlador_sei(alvo) =>
        {
            crate::documento_email::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_mover") if eh_controlador_sei(alvo) => {
            crate::documento_mover::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_cancelar") if eh_controlador_sei(alvo) => {
            documento_cancelar::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("procedimento_gerar_zip" | "procedimento_gerar_pdf" | "exibir_arquivo")
            if eh_controlador_sei(alvo) =>
        {
            crate::processo_exportacao::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_download_anexo") if eh_controlador_sei(alvo) => {
            pdf_externo::baixar(metodo, alvo, banco, instalacao, cenario)
        }
        None if parametro_unico(alvo, "acao_ajax") == Some("documento_verificar_assinatura") => {
            editor_documento::consulta_assinatura(metodo, alvo, banco, instalacao, cenario)
        }
        Some("documento_editar" | "editor_montar") if eh_controlador_sei(alvo) => {
            editor_documento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("editor_salvar") => {
            editor_documento::responder(metodo, alvo, corpo, banco, instalacao, cenario)
        }
        Some("documento_versao_listar" | "documento_visualizar") if eh_controlador_sei(alvo) => {
            documento_versoes::responder(metodo, alvo, banco, instalacao, cenario)
        }
        _ => controlar(metodo, alvo, banco, instalacao, cenario),
    }
}
