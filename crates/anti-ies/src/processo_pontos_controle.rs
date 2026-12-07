//! Projeção e alteração sintética dos pontos de controle publicados na UFRJ.
use crate::processo_envio::{campo_unico, pares, unidade_da_sessao};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::instalacao::Instalacao;
use iesei::pontos_de_controle::{Observacao, alterar, ler};
use iesei::processos::{self, ProcessoSimulado};
use iesei::validacao_acesso::{self, Validacao};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "andamento_situacao_gerenciar";
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";
const TITULO_HISTORICO: &str = "Histórico de Pontos de Controle";

fn contexto(id: &str) -> String {
    format!(
        "id_procedimento={id}&arvore=1&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &ProcessoSimulado,
    unidade: &str,
) -> Result<String, Estado> {
    if !processo.aberto_em.iter().any(|aberta| aberta == unidade)
        || ler(banco, instalacao, cenario, &processo.id, unidade)
            .map_err(|_| Estado::DadosInsuficientes)?
            .is_none()
    {
        return Ok(String::new());
    }
    let href = format!(
        "controlador.php?acao={ACAO}&acao_origem=procedimento_visualizar&acao_retorno=arvore_visualizar&{}",
        contexto(&processo.id)
    );
    Ok(format!(
        r#"<a href="{}"><img title="Gerenciar Ponto de Controle"></a>"#,
        escapar(&href)
    ))
}

fn pagina(id: &str, foto: Observacao) -> Resposta {
    let action = escapar(&format!(
        "controlador.php?acao={ACAO}&acao_origem={ACAO}&{}",
        contexto(id)
    ));
    let vazio = if foto.ponto_atual.is_none() {
        " selected"
    } else {
        ""
    };
    let mut saida = format!(
        "<html><body><div id='divInfraBarraLocalizacao'>Gerenciar Ponto de Controle</div>\
         <form id='frmGerenciarSituacao' method='post' action='{action}'>\
         <input type='submit' id='sbmGerenciarSituacao' name='sbmGerenciarSituacao' value='Salvar'>\
         <label for='selSituacao'>Ponto de Controle:</label><select id='selSituacao' name='selSituacao'>\
         <option value='null'{vazio}>&nbsp;</option>"
    );
    for ponto in foto.opcoes {
        let atual = if foto.ponto_atual.as_deref() == Some(&ponto.id) {
            " selected"
        } else {
            ""
        };
        write!(
            saida,
            "<option value='{}'{atual}>{}</option>",
            ponto.id,
            escapar(&ponto.rotulo)
        )
        .expect("escrever em String");
    }
    write!(
        saida,
        "</select><input type='hidden' id='hdnIdProtocolo' name='hdnIdProtocolo' value='{id}'>"
    )
    .expect("escrever em String");
    if let Some(historico) = foto.historico {
        let total = historico.len();
        let unidade = if total == 1 { "registro" } else { "registros" };
        write!(
            saida,
            "<table id='tblHistorico' summary='{TITULO_HISTORICO}'>\
             <caption>{TITULO_HISTORICO} ({total} {unidade}):</caption>\
             <tr><th>Data/Hora</th><th>Usuário</th><th>Ponto de Controle</th></tr>"
        )
        .expect("escrever em String");
        for linha in historico {
            write!(
                saida,
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                escapar(&linha.data_hora),
                escapar(&linha.usuario),
                escapar(&linha.ponto_de_controle)
            )
            .expect("escrever em String");
        }
        saida.push_str("</table>");
    }
    saida.push_str("</form></body></html>");
    Resposta::html(saida)
}

fn id_da_consulta(alvo: &str, post: bool) -> Option<&str> {
    let (_, consulta) = alvo.split_once('?')?;
    let campos = pares(consulta)?;
    let campo = |nome| campo_unico(&campos, nome);
    let id = campo("id_procedimento")
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))?;
    let origem_confere = if post {
        campos.len() == 7 && campo("acao_origem") == Some(ACAO)
    } else {
        campos.len() == 8
            && campo("acao_origem") == Some("procedimento_visualizar")
            && campo("acao_retorno") == Some("arvore_visualizar")
    };
    (origem_confere
        && campo("acao") == Some(ACAO)
        && campo("arvore") == Some("1")
        && campo("infra_sistema") == Some(SISTEMA)
        && campo("infra_unidade_atual") == Some(UNIDADE)
        && campo("infra_hash") == Some(INFRA_HASH))
    .then_some(id)
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let post = metodo == "POST";
    let Some(id) = id_da_consulta(alvo, post).filter(|_| post || corpo.is_empty()) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let resposta = || {
        let processo = processos::ler(banco, instalacao, cenario, id)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::NaoEncontrado)?;
        let unidade = unidade_da_sessao(banco, instalacao, cenario, &processo)?;
        let validacao = validacao_acesso::ler(banco, instalacao, cenario, id)
            .map_err(|_| Estado::DadosInsuficientes)?;
        if !processo.aberto_em.contains(&unidade)
            || matches!(validacao, Some(Validacao::Exigida | Validacao::Recusada))
        {
            return Err(Estado::AcessoNegado);
        }
        let foto = ler(banco, instalacao, cenario, id, &unidade)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::NaoEncontrado)?;
        if !post {
            return Ok(pagina(id, foto));
        }
        let campos = pares(corpo).ok_or(Estado::RequisicaoInvalida)?;
        let selecao = campo_unico(&campos, "selSituacao").ok_or(Estado::RequisicaoInvalida)?;
        let selecionado = (selecao != "null").then_some(selecao);
        if campos.len() != 3
            || campo_unico(&campos, "hdnIdProtocolo") != Some(id)
            || campo_unico(&campos, "sbmGerenciarSituacao") != Some("Salvar")
            || selecionado.is_some_and(|pedido| !foto.opcoes.iter().any(|opcao| opcao.id == pedido))
        {
            return Err(Estado::RequisicaoInvalida);
        }
        alterar(banco, instalacao, cenario, id, &unidade, selecionado)
            .map_err(|_| Estado::DadosInsuficientes)?;
        Ok(Resposta::redirecionar(format!(
            "controlador.php?acao=arvore_visualizar&acao_origem={ACAO}&atualizar_arvore=1&{}#ID-{id}",
            contexto(id)
        )))
    };
    match resposta() {
        Ok(pagina) => pagina,
        Err(estado) => Resposta::nova(estado),
    }
}
