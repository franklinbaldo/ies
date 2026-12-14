//! Alteração sintética da descrição de documento interno (Goiás, passos 37–40).
use crate::{Estado, Resposta, documentos::campo_formulario_unico, escapar, parametro_unico};
use iesei::{cancelamento_documento::Situacao, documentos_simulados, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior};

mod participantes;

pub(crate) fn link(processo: &str, documento: &str) -> String {
    format!(
        "<a href=\"controlador.php?acao=documento_alterar&acao_origem=arvore_visualizar&acao_retorno=arvore_visualizar&id_procedimento={processo}&id_documento={documento}&arvore=1&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}\">Alterar Documento</a>",
        crate::protocolo_sintetico::INFRA_HASH,
    )
}

fn alvo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> Result<documentos_simulados::Documento, Estado> {
    documentos_simulados::conferir_abertura(banco, origem, cenario, processo)
        .map_err(|erro| crate::documentos::erros_de_modelo(&erro).estado)?;
    if !matches!(
        crate::documento_cancelar::estado(banco, origem, cenario, documento, processo)?,
        Some(Situacao::Disponivel)
    ) {
        return Err(Estado::NaoEncontrado);
    }
    documentos_simulados::documentos(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .into_iter()
        .find(|doc| doc.id.to_string() == documento)
        .ok_or(Estado::NaoEncontrado)
}

fn formulario(
    processo: &str,
    documento: &documentos_simulados::Documento,
    cadastro: &documentos_simulados::CadastroDocumento,
    nivel: Option<&iesei::documento_nivel::NivelSimulado>,
    participantes: &iesei::documentos_simulados::participantes::ParticipantesDocumento,
) -> Resposta {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let id = documento.id;
    let tipo = escapar(&documento.tipo);
    let descricao = escapar(&documento.descricao);
    let nome_arvore = escapar(&cadastro.nome_na_arvore);
    let observacoes = escapar(&cadastro.observacoes);
    let numero_doc = escapar(&cadastro.numero_documento);
    let data_doc = escapar(&cadastro.data_elaboracao);
    let int_opt = participantes::renderizar_opcoes(&participantes.interessados);
    let dest_opt = participantes::renderizar_opcoes(&participantes.destinatarios);
    let ass_opt = participantes::renderizar_opcoes(&participantes.assuntos);
    let (pub_chk, res_chk, hipotese_opt) = match nivel {
        Some(n) if n.nivel == 1 => {
            let h_id = escapar(n.hipotese_id.as_deref().unwrap_or_default());
            let h_nome = escapar(n.hipotese_nome.as_deref().unwrap_or_default());
            (
                "",
                " checked=\"checked\"",
                format!(
                    "<option value=\"null\">&nbsp;</option><option value=\"{h_id}\" selected=\"selected\">{h_nome}</option>"
                ),
            )
        }
        _ => (
            " checked",
            "",
            "<option value=\"null\" selected=\"selected\">&nbsp;</option>".to_owned(),
        ),
    };
    Resposta::html(format!(
        r#"<html><head><style>
#divRemetente {{display:none;}}
</style><script>
function confirmarDados() {{
    document.getElementById('hdnFlagDocumentoCadastro').value = '2';
    document.getElementById('frmDocumentoCadastro').submit();
}}
</script></head><body>
<form id="frmDocumentoCadastro" method="post" action="controlador.php?acao=documento_alterar&amp;acao_origem=documento_alterar&amp;arvore=1&amp;id_procedimento={processo}&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={hash}">
<button type="button" id="btnSalvar" name="btnSalvar" onclick="confirmarDados()" value="Salvar">Salvar</button>
<label id="lblSerieTitulo">{tipo}</label>
<input type="text" id="txtDataElaboracao" name="txtDataElaboracao" value="{data_doc}">
<input type="text" id="txtNumero" name="txtNumero" maxlength="50" value="{numero_doc}">
<input type="text" id="txtDescricao" name="txtDescricao" maxlength="250" value="{descricao}">
<input type="text" id="txtNomeArvore" name="txtNomeArvore" maxlength="50" value="{nome_arvore}">
<div id="divRemetente"><input type="text" id="txtRemetente" name="txtRemetente" value=""><input type="hidden" id="hdnIdRemetente" name="hdnIdRemetente" value=""></div>
<div id="divInteressados"><input type="text" id="txtInteressado" name="txtInteressado" value=""><input type="hidden" id="hdnIdInteressado" name="hdnIdInteressado" value=""><select id="selInteressados" name="selInteressados" multiple="multiple">{int_opt}</select><input type="hidden" id="hdnInteressados" name="hdnInteressados" value=""></div>
<div id="divDestinatarios"><input type="text" id="txtDestinatario" name="txtDestinatario" value=""><input type="hidden" id="hdnIdDestinatario" name="hdnIdDestinatario" value=""><select id="selDestinatarios" name="selDestinatarios" multiple="multiple">{dest_opt}</select><input type="hidden" id="hdnDestinatarios" name="hdnDestinatarios" value=""></div>
<div id="divAssuntos"><input type="text" id="txtAssunto" name="txtAssunto" value=""><input type="hidden" id="hdnIdAssunto" name="hdnIdAssunto" value=""><select id="selAssuntos" name="selAssuntos" multiple="multiple">{ass_opt}</select><input type="hidden" id="hdnAssuntos" name="hdnAssuntos" value=""></div>
<textarea id="txaObservacoes" name="txaObservacoes">{observacoes}</textarea>
<input disabled="disabled" type="radio" id="optSigiloso" name="rdoNivelAcesso" value="2">
<input type="radio" id="optPublico" name="rdoNivelAcesso" value="0"{pub_chk}>
<input type="radio" id="optRestrito" name="rdoNivelAcesso" value="1"{res_chk}>
<select id="selHipoteseLegal" name="selHipoteseLegal">{hipotese_opt}</select>
<input type="hidden" id="hdnFlagDocumentoCadastro" name="hdnFlagDocumentoCadastro" value="1">
<input type="hidden" id="hdnIdDocumento" name="hdnIdDocumento" value="{id}">
<input type="hidden" id="hdnIdProcedimento" name="hdnIdProcedimento" value="{processo}">
</form><script>
objAjaxHipoteseLegal = new infraAjaxMontarSelect('selHipoteseLegal','controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal&infra_hash={hash}');
objAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223&arvore=1&id_procedimento={processo}&infra_hash={hash}');
objAutoCompletarInteressado = new infraAjaxAutoCompletar('hdnIdInteressado','txtInteressado','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&arvore=1&id_procedimento={processo}&infra_hash={hash}');
objAutoCompletarDestinatario = new infraAjaxAutoCompletar('hdnIdDestinatario','txtDestinatario','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&arvore=1&id_procedimento={processo}&infra_hash={hash}');
objAutoCompletarRemetente = new infraAjaxAutoCompletar('hdnIdRemetente','txtRemetente','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&arvore=1&id_procedimento={processo}&infra_hash={hash}');
</script>
</body></html>"#
    ))
}

pub(crate) fn responder(
    metodo: &str,
    url: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let resposta = (|| {
        let decimal = |id: &&str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
        let processo = parametro_unico(url, "id_procedimento")
            .filter(decimal)
            .ok_or(Estado::RequisicaoInvalida)?;
        if metodo == "GET" {
            let doc = parametro_unico(url, "id_documento")
                .filter(decimal)
                .ok_or(Estado::RequisicaoInvalida)?;
            let doc_lido = alvo(banco, origem, cenario, processo, doc)?;
            let cadastro =
                documentos_simulados::ler_cadastro(banco, origem, cenario, processo, doc_lido.id)
                    .map_err(|_| Estado::DadosInsuficientes)?
                    .ok_or(Estado::NaoEncontrado)?;
            let nivel = iesei::documento_nivel::ler(banco, origem, cenario, 'I', doc_lido.id)
                .map_err(|_| Estado::DadosInsuficientes)?;
            let part = iesei::documentos_simulados::participantes::ler(
                banco,
                origem,
                cenario,
                'I',
                doc_lido.id,
            )
            .map_err(|_| Estado::DadosInsuficientes)?;
            return Ok(formulario(
                processo,
                &doc_lido,
                &cadastro,
                nivel.as_ref(),
                &part,
            ));
        }
        if metodo != "POST" {
            return Err(Estado::MetodoNaoPermitido);
        }
        let campo = |nome: &str| campo_formulario_unico(corpo, nome);
        let doc = campo("hdnIdDocumento").ok_or(Estado::RequisicaoInvalida)?;
        if !decimal(&doc.as_str())
            || campo("hdnIdProcedimento").as_deref() != Some(processo)
            || campo("hdnFlagDocumentoCadastro").as_deref() != Some("2")
        {
            return Err(Estado::RequisicaoInvalida);
        }
        let descricao = campo("txtDescricao")
            .filter(|d| d.encode_utf16().count() <= 250 && !d.contains('\0'))
            .ok_or(Estado::RequisicaoInvalida)?;
        let nome_arvore = campo("txtNomeArvore")
            .filter(|n| n.encode_utf16().count() <= 50 && !n.contains('\0'))
            .ok_or(Estado::RequisicaoInvalida)?;
        let observacoes = campo("txaObservacoes")
            .filter(|o| o.encode_utf16().count() <= 1000 && !o.contains('\0'))
            .map(|o| o.replace("\r\n", "\n").replace('\r', "\n"))
            .ok_or(Estado::RequisicaoInvalida)?;
        let numero_documento = campo("txtNumero")
            .filter(|n| n.encode_utf16().count() <= 50 && !n.contains('\0'))
            .ok_or(Estado::RequisicaoInvalida)?;
        let data_elaboracao = campo("txtDataElaboracao")
            .filter(|d| {
                !d.contains('\0')
                    && (d.is_empty() || iesei::calendario::DataCivil::ler(d).is_some())
            })
            .ok_or(Estado::RequisicaoInvalida)?;
        let (nivel_num, hipotese): (u8, Option<(String, &'static str)>) =
            match campo("rdoNivelAcesso").as_deref() {
                Some("0") => {
                    if !matches!(
                        campo("selHipoteseLegal").as_deref(),
                        None | Some("" | "null")
                    ) {
                        return Err(Estado::RequisicaoInvalida);
                    }
                    (0, None)
                }
                Some("1") => {
                    let id_hip = campo("selHipoteseLegal").ok_or(Estado::RequisicaoInvalida)?;
                    let nome_hip = crate::processo_criacao::nome_hipotese(&id_hip)
                        .ok_or(Estado::RequisicaoInvalida)?;
                    (1, Some((id_hip, nome_hip)))
                }
                _ => return Err(Estado::RequisicaoInvalida),
            };
        let novo_cadastro = documentos_simulados::CadastroDocumento {
            nome_na_arvore: nome_arvore,
            observacoes,
            numero_documento,
            data_elaboracao,
        };
        let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)
            .map_err(|_| Estado::DadosInsuficientes)?;
        let atual = alvo(&tx, origem, cenario, processo, &doc)?;
        let antes_part =
            iesei::documentos_simulados::participantes::ler(&tx, origem, cenario, 'I', atual.id)
                .map_err(|_| Estado::DadosInsuficientes)?;
        let novos_part = participantes::ler_enviados(origem, &campo, &antes_part)?;
        documentos_simulados::alterar_cadastro(
            &tx,
            origem,
            cenario,
            processo,
            atual.id,
            &descricao,
            &novo_cadastro,
        )
        .map_err(|erro| crate::documentos::erros_de_modelo(&erro).estado)?;
        let hip_ref = hipotese.as_ref().map(|(id, nome)| (id.as_str(), *nome));
        iesei::documento_nivel::gravar(&tx, origem, cenario, 'I', atual.id, nivel_num, hip_ref)
            .map_err(|_| Estado::DadosInsuficientes)?;
        iesei::documentos_simulados::participantes::gravar(
            &tx,
            origem,
            cenario,
            'I',
            atual.id,
            &novos_part,
        )
        .map_err(|_| Estado::DadosInsuficientes)?;
        tx.commit().map_err(|_| Estado::DadosInsuficientes)?;
        Ok(Resposta::redirecionar(format!(
            "controlador.php?acao=arvore_visualizar&acao_origem=documento_alterar&id_procedimento={processo}&id_documento={doc}&atualizar_arvore=1&infra_hash={}",
            crate::protocolo_sintetico::INFRA_HASH,
        )))
    })();
    resposta.unwrap_or_else(Resposta::nova)
}
