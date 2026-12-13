//! Sobrestar e retomar no anti-IES, com estado SQLite e HTML derivado.
use crate::{
    Estado, Resposta, eh_controlador_sei, escapar, escopo_da_unidade as escopo, parametro_unico,
};
use iesei::instalacao::Instalacao;
use iesei::processos;
use iesei::sobrestamentos::{self, ErroSobrestamentos};
use rusqlite::Connection;
use std::fmt::Write as _;

fn ambiente<'a>(
    alvo: &'a str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<(&'a str, String), Estado> {
    let id = parametro_unico(alvo, "id_procedimento")
        .filter(|v| v.bytes().all(|c| c.is_ascii_digit()))
        .ok_or(Estado::RequisicaoInvalida)?;
    let processo = processos::ler(banco, instalacao, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::DadosInsuficientes)?;
    let unidade = crate::processo_envio::unidade_da_sessao(banco, instalacao, cenario, &processo)?;
    Ok((id, unidade))
}

fn pagina(id: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        r#"<html><head><script>
objAjaxProtocoloRI1023 = new infraAjaxComplementar('txtProcedimentoDestino','controlador_ajax.php?acao_ajax=protocolo_RI1023&infra_hash={hash}');
</script></head><body>
<form id="frmDesentranharDocumento" method="post" action="controlador.php?acao=procedimento_sobrestar&amp;acao_origem=procedimento_sobrestar&amp;id_procedimento={id}&amp;infra_hash={hash}">
<input type="hidden" name="hdnInfraTipoPagina" value="2" />
<button type="submit" name="sbmSalvar" id="sbmSalvar" value="Salvar">Salvar</button>
<button type="button" name="btnCancelar" value="Cancelar">Cancelar</button>
<select id="selProcedimentos" name="selProcedimentos" multiple="multiple"><option value="{id}">Sintético</option></select>
<input type="radio" name="rdoSobrestar" id="optSomenteSobrestar" value="S" />
<input type="radio" name="rdoSobrestar" id="optSobrestarVincular" value="V" />
<input type="text" name="txtProcedimentoDestino" value="" />
<button type="button" name="btnPesquisar">Pesquisar</button>
<input type="text" name="txtIdentificacaoProcedimentoDestino" readonly="readonly" value="" />
<textarea id="txaMotivo" name="txaMotivo"></textarea>
<input type="hidden" name="hdnIdProtocolos" value="{id}" />
<input type="hidden" name="hdnIdProcedimentoDestino" value="" />
</form></body></html>"#
    )
}

fn erro(erro: &ErroSobrestamentos) -> Estado {
    match erro {
        ErroSobrestamentos::ProcessoNaoEncontrado
        | ErroSobrestamentos::Sqlite(_)
        | ErroSobrestamentos::Processo(_) => Estado::DadosInsuficientes,
        ErroSobrestamentos::UnidadeNaoAberta
        | ErroSobrestamentos::JaSobrestado
        | ErroSobrestamentos::NaoSobrestado
        | ErroSobrestamentos::OutraUnidade
        | ErroSobrestamentos::DadoInvalido => Estado::RequisicaoInvalida,
    }
}

pub(crate) fn anexar_menu(html: String, alvo: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let contexto = escopo::do_alvo(alvo).map_or_else(String::new, escopo::Escopo::query_html);
    let link = format!(
        "<a href='controlador.php?acao=procedimento_sobrestado_listar{contexto}&amp;infra_hash={hash}'>Processos Sobrestados</a>"
    );
    html.replacen("</body>", &format!("{link}</body>"), 1)
}

/// O GET da tela do nó publica a URL da função de retomada, sem mutar.
pub(crate) fn tela(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    if !eh_controlador_sei(alvo)
        || parametro_unico(alvo, "acao") != Some("arvore_visualizar")
        || parametro_unico(alvo, "id_documento").is_some()
    {
        return None;
    }
    let id = parametro_unico(alvo, "id_procedimento")?;
    let estado = match sobrestamentos::consultar(banco, instalacao, cenario, id) {
        Ok(Some(s)) => s,
        Ok(None) => return None,
        Err(_) => return Some(Resposta::nova(Estado::DadosInsuficientes)),
    };
    if metodo != "GET" {
        return Some(Resposta::nova(Estado::MetodoNaoPermitido));
    }
    let Ok((_, unidade)) = ambiente(alvo, banco, instalacao, cenario) else {
        return Some(Resposta::nova(Estado::DadosInsuficientes));
    };
    if estado.unidade != unidade {
        return Some(Resposta::nova(Estado::RequisicaoInvalida));
    }
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    Some(Resposta::html(format!(
        "<html><head><script>\nvar linkRemoverSobrestamentoProcesso = 'controlador.php?acao=procedimento_remover_sobrestamento&id_procedimento={id}&infra_hash={hash}';\n</script></head><body></body></html>"
    )))
}

/// Lista de Processos Sobrestados (`procedimento_sobrestado_listar`) no anti-IES.
pub(crate) fn responder_lista(
    metodo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = controle.unidade.as_str();
    let Ok(itens) = sobrestamentos::listar_unidade(banco, instalacao, cenario, unidade) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let total = itens.len();
    let area = if total == 0 {
        "<label class='infraLabelTabelaNenhumRegistro'>Nenhum registro encontrado.</label>"
            .to_owned()
    } else {
        let sufixo = if total == 1 { "registro" } else { "registros" };
        let mut t = format!(
            "<table summary='Tabela de Processos.'><caption>Lista de Processos ({total} {sufixo}):</caption>\
             <tr><th></th><th>Processo</th><th>Usuário</th><th>Data de Sobrestamento</th><th>Motivo</th><th>Vinculação</th><th>Ações</th></tr>"
        );
        for item in &itens {
            let id = escapar(&item.id);
            let num = escapar(&item.numero);
            let motivo = escapar(&item.motivo);
            let vinc = match &item.vinculo {
                Some(v) => format!(
                    "<a onclick=\"abrirProcesso('controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_sobrestado_listar&amp;id_procedimento={}');\">{}</a>",
                    escapar(&v.id_destino),
                    escapar(&v.nup_destino),
                ),
                None => "&nbsp;".to_owned(),
            };
            write!(
                t,
                "<tr><td><input type='checkbox' value='{id}'></td>\
                 <td><a onclick=\"abrirProcesso('controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_sobrestado_listar&amp;id_procedimento={id}');\">{num}</a></td>\
                 <td>teste</td><td>13/12/2026 10:00:00</td><td>{motivo}</td><td>{vinc}</td><td></td></tr>"
            )
            .expect("String");
        }
        t.push_str("</table>");
        t
    };
    Resposta::html(format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <div id='divInfraBarraLocalizacao'><h1>Processos Sobrestados</h1></div>\
         <form id='frmProcedimentoSobrestar'>\
         <input id='hdnInfraPaginaAtual' value='0'>\
         <input id='hdnInfraNroItens' value='{total}'>\
         <div id='divInfraAreaPaginacaoSuperior'></div>\
         <div id='divInfraAreaTabela'>{area}</div>\
         <div id='divInfraAreaPaginacaoInferior'></div></form></body></html>",
        escapar(unidade)
    ))
}

/// Uma única escrita por POST sobrestar ou GET remover, sem retry.
pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !eh_controlador_sei(alvo) {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    let Some(acao @ ("procedimento_sobrestar" | "procedimento_remover_sobrestamento")) =
        parametro_unico(alvo, "acao")
    else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    let (id, unidade) = match ambiente(alvo, banco, instalacao, cenario) {
        Ok(v) => v,
        Err(estado) => return Resposta::nova(estado),
    };
    if acao == "procedimento_remover_sobrestamento" {
        if metodo != "GET" {
            return Resposta::nova(Estado::MetodoNaoPermitido);
        }
        return match sobrestamentos::retomar(banco, instalacao, cenario, id, &unidade) {
            Ok(()) => Resposta::html("<html><body>Retomado</body></html>".to_owned()),
            Err(e) => Resposta::nova(erro(&e)),
        };
    }
    if metodo == "GET" {
        return match sobrestamentos::consultar(banco, instalacao, cenario, id) {
            Ok(None) => Resposta::html(pagina(id)),
            Ok(Some(_)) => Resposta::nova(Estado::RequisicaoInvalida),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        };
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(pares) = crate::processo_envio::pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    let Some(motivo) = campo("txaMotivo").and_then(crate::processo_envio::decodificar_formulario)
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campo("hdnIdProtocolos") != Some(id)
        || campo("hdnInfraTipoPagina") != Some("2")
        || campo("sbmSalvar") != Some("Salvar")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let destino = match campo("rdoSobrestar") {
        Some("S") => {
            if campo("hdnIdProcedimentoDestino") != Some("")
                || campo("txtProcedimentoDestino") != Some("")
                || campo("txtIdentificacaoProcedimentoDestino") != Some("")
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            None
        }
        Some("V") => {
            let (Some(id_dest), Some(nup_dest), Some(tipo_dest)) = (
                campo("hdnIdProcedimentoDestino")
                    .and_then(crate::processo_envio::decodificar_formulario),
                campo("txtProcedimentoDestino")
                    .and_then(crate::processo_envio::decodificar_formulario),
                campo("txtIdentificacaoProcedimentoDestino")
                    .and_then(crate::processo_envio::decodificar_formulario),
            ) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if id_dest.is_empty() || nup_dest.is_empty() || tipo_dest.is_empty() || id_dest == id {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            Some((id_dest, nup_dest))
        }
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    let resultado = match destino {
        None => sobrestamentos::sobrestar(banco, instalacao, cenario, id, &unidade, &motivo),
        Some((id_destino, nup_destino)) => sobrestamentos::sobrestar_vinculado(
            banco,
            instalacao,
            cenario,
            id,
            &unidade,
            &motivo,
            &sobrestamentos::VinculoSobrestado {
                id_destino,
                nup_destino,
            },
        ),
    };
    match resultado {
        Ok(()) => Resposta::redirecionar(format!(
            "controlador.php?acao=arvore_visualizar&acao_origem=procedimento_sobrestar&id_procedimento={id}"
        )),
        Err(e) => Resposta::nova(erro(&e)),
    }
}
