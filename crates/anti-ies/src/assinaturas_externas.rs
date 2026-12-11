//! Oferta e gravação de assinatura externa no SEI simulado.
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::assinaturas_externas::{self, Escopo, Liberacao, Oferta};
use iesei::cancelamento_documento::Situacao;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

mod cancelamento;

pub(crate) const GERENCIAR: &str = "assinatura_externa_gerenciar";
pub(crate) const LIBERAR: &str = "assinatura_externa_liberar";
pub(crate) const AUTOCOMPLETE: &str = "usuario_externo_auto_completar";

fn url(acao: &str, origem: &str, processo: &str, documento: &str) -> String {
    format!(
        "controlador.php?acao={acao}&acao_origem={origem}&arvore=1&id_procedimento={processo}&id_documento={documento}&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn url_gerenciar(processo: &str, documento: &str) -> String {
    format!(
        "{}&acao_retorno=arvore_visualizar&infra_sistema=100000100&infra_unidade_atual=110000001",
        url(GERENCIAR, "arvore_visualizar", processo, documento)
    )
}

fn url_liberar(processo: &str, documento: &str) -> String {
    format!(
        "{}&acao_retorno={GERENCIAR}&infra_sistema=100000100&infra_unidade_atual=110000001",
        url(LIBERAR, GERENCIAR, processo, documento)
    )
}

fn url_ajax(processo: &str, documento: &str) -> String {
    format!(
        "controlador_ajax.php?acao_ajax={AUTOCOMPLETE}&id_procedimento={processo}&id_documento={documento}&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn contexto(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> Result<String, Estado> {
    let observado = iesei::processos::ler(banco, instalacao, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::NaoEncontrado)?;
    let unidade = crate::processo_envio::unidade_da_sessao(banco, instalacao, cenario, &observado)?;
    if !observado.aberto_em.contains(&unidade)
        || !matches!(
            crate::documento_cancelar::estado(banco, instalacao, cenario, documento, processo)?,
            Some(Situacao::Disponivel)
        )
    {
        return Err(Estado::NaoEncontrado);
    }
    Ok(unidade)
}

pub(crate) fn botao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> Result<String, Estado> {
    let unidade = match contexto(banco, instalacao, cenario, processo, documento) {
        Ok(unidade) => unidade,
        Err(Estado::NaoEncontrado) => return Ok(String::new()),
        Err(estado) => return Err(estado),
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        processo,
        documento,
        unidade: &unidade,
    };
    let oferta =
        assinaturas_externas::oferta(banco, &escopo).map_err(|_| Estado::DadosInsuficientes)?;
    Ok(oferta.map_or_else(String::new, |_| {
        format!(
            "<a href=\"{}\">Gerenciar Assinaturas Externas</a>",
            escapar(&url_gerenciar(processo, documento)),
        )
    }))
}

fn renderizar_linha(html: &mut String, escopo: &Escopo<'_>, linha: &Liberacao) {
    let id = escapar(&linha.id);
    let _ = write!(
        html,
        "<tr><td><a name=\"ID-{id}\" id=\"lnkInfraID-{id}\"></a></td>"
    );
    for valor in [
        &linha.usuario,
        &linha.unidade,
        &linha.liberacao,
        &linha.validade,
        &linha.visualizacao,
        &linha.utilizacao,
        &linha.cancelamento,
    ] {
        let _ = write!(html, "<td>{}</td>", escapar(valor));
    }
    html.push_str("<td>");
    if linha.cancelamento.is_empty() && linha.utilizacao.is_empty() {
        html.push_str(&cancelamento::acao_da_linha(
            escopo.processo,
            escopo.documento,
            &linha.id,
        ));
    }
    html.push_str("</td></tr>");
}

fn gerenciar(escopo: &Escopo<'_>, oferta: &Oferta, linhas: &[Liberacao]) -> Resposta {
    let (processo, documento) = (escopo.processo, escopo.documento);
    let gerenciar = escapar(&url_gerenciar(processo, documento));
    let liberar = url_liberar(processo, documento);
    let ajax = url_ajax(processo, documento);
    let remetente = escapar(&oferta.remetente);
    let mut html = format!(
        r#"<html><head><meta charset="utf-8"><script>
function liberar(){{
  document.getElementById('frmGerenciarAssinaturaExterna').action = '{liberar}';
  document.getElementById('frmGerenciarAssinaturaExterna').submit();
}}
objAutoCompletarUsuario = new infraAjaxAutoCompletar('hdnIdUsuario','txtUsuario','{ajax}');
</script></head><body><form id="frmGerenciarAssinaturaExterna" method="post" action="{gerenciar}">
<input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="2">
<select id="selEmailUnidade" name="selEmailUnidade"><option value="null"></option>
<option value="1">{remetente}</option></select>
<input type="text" id="txtUsuario" name="txtUsuario">
<input type="hidden" id="hdnIdUsuario" name="hdnIdUsuario" value="">
<input type="checkbox" id="chkSinProcesso" name="chkSinProcesso">
<select id="selProtocolos" name="selProtocolos" multiple></select>
<input type="hidden" id="hdnProtocolos" name="hdnProtocolos" value="">
<input type="checkbox" id="chkSinInclusao" name="chkSinInclusao">
<select id="selSeries" name="selSeries" multiple></select>
<input type="hidden" id="hdnSeries" name="hdnSeries" value="">
<input type="text" id="txtDias" name="txtDias" maxlength="4">
<input type="password" id="pwdSenha" name="pwdSenha">
<button type="button" id="btnLiberar" name="btnLiberar" onclick="liberar();">Liberar</button>
<div id="divInfraAreaTabela">"#
    );
    if !linhas.is_empty() {
        let total = linhas.len();
        let palavra = if total == 1 { "registro" } else { "registros" };
        let _ = write!(html, "<table><caption>Lista de Liberações de Assinatura Externa ({total} {palavra}):</caption>
<tr><th></th><th>Usuário</th><th>Unidade</th><th>Liberação</th><th>Validade</th><th>Visualização</th><th>Utilização</th><th>Cancelamento</th><th>Ações</th></tr>");
        for linha in linhas {
            renderizar_linha(&mut html, escopo, linha);
        }
        let _ = write!(
            html,
            "</table><input type=\"hidden\" id=\"hdnInfraNroItens\" name=\"hdnInfraNroItens\" value=\"{total}\">"
        );
    }
    html.push_str("</div><input type=\"hidden\" id=\"hdnInfraSelecoes\" name=\"hdnInfraSelecoes\" value=\"Infra\"></form></body></html>");
    Resposta::html(html)
}

fn id<'a>(origem: &'a str, nome: &str) -> Option<&'a str> {
    parametro_unico(origem, nome).filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

fn identidade<'a>(alvo: &'a str, acao: &str) -> Option<(&'a str, &'a str)> {
    if acao == GERENCIAR && parametro_unico(alvo, "acao_origem") == Some(cancelamento::ACAO) {
        return cancelamento::identidade_do_retorno(alvo);
    }
    let (caminho, consulta) = alvo.split_once('?')?;
    let processo = id(alvo, "id_procedimento")?;
    let documento = id(alvo, "id_documento")?;
    let (arquivo, esperado) = match acao {
        GERENCIAR if parametro_unico(alvo, "acao_origem") == Some(LIBERAR) => (
            "controlador.php",
            url(GERENCIAR, LIBERAR, processo, documento),
        ),
        GERENCIAR => ("controlador.php", url_gerenciar(processo, documento)),
        LIBERAR => ("controlador.php", url_liberar(processo, documento)),
        AUTOCOMPLETE => ("controlador_ajax.php", url_ajax(processo, documento)),
        _ => return None,
    };
    let (_, consulta_esperada) = esperado.split_once('?')?;
    let campos = pares(consulta)?;
    let esperados = pares(consulta_esperada)?;
    (caminho.rsplit('/').next() == Some(arquivo)
        && campos.len() == esperados.len()
        && esperados
            .iter()
            .all(|(chave, valor)| campo_unico(&campos, chave) == Some(*valor)))
    .then_some((processo, documento))
}

fn autocompletar(corpo: &str, oferta: &Oferta) -> Result<Resposta, Estado> {
    let campos = pares(corpo).ok_or(Estado::RequisicaoInvalida)?;
    let [("palavras_pesquisa", texto)] = campos.as_slice() else {
        return Err(Estado::RequisicaoInvalida);
    };
    let termo = decodificar_formulario(texto)
        .filter(|v| !v.trim().is_empty())
        .ok_or(Estado::RequisicaoInvalida)?
        .to_lowercase();
    let mut xml = String::from("<itens>");
    for usuario in oferta.usuarios.iter().filter(|u| {
        u.email.to_lowercase().contains(&termo) || u.nome.to_lowercase().contains(&termo)
    }) {
        let _ = write!(
            xml,
            "<item id='{}' descricao='{}'/>",
            escapar(&usuario.id),
            escapar(&usuario.rotulo())
        );
    }
    xml.push_str("</itens>");
    Ok(Resposta {
        tipo_conteudo: "text/xml; charset=utf-8",
        corpo: xml,
        ..Resposta::nova(Estado::Ok)
    })
}

fn liberar(
    banco: &Connection,
    escopo: &Escopo<'_>,
    corpo: &str,
    oferta: &Oferta,
) -> Result<Resposta, Estado> {
    let campos = pares(corpo).ok_or(Estado::RequisicaoInvalida)?;
    let campo = |nome| campo_unico(&campos, nome);
    let texto = |nome| campo(nome).and_then(decodificar_formulario);
    let usuario = oferta
        .usuarios
        .iter()
        .find(|u| campo("hdnIdUsuario") == Some(u.id.as_str()))
        .ok_or(Estado::RequisicaoInvalida)?;
    let dias: u16 = campo("txtDias")
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=9999).contains(n))
        .ok_or(Estado::RequisicaoInvalida)?;
    let linhas =
        assinaturas_externas::listar(banco, escopo).map_err(|_| Estado::DadosInsuficientes)?;
    let total = (!linhas.is_empty()).then(|| linhas.len().to_string());
    if campos.len() != 9 + usize::from(total.is_some())
        || campo("hdnInfraTipoPagina") != Some("2")
        || campo("hdnInfraSelecoes") != Some("Infra")
        || campo("selEmailUnidade") != Some("1")
        || campo("hdnProtocolos") != Some("")
        || campo("hdnSeries") != Some("")
        || campo("hdnInfraNroItens") != total.as_deref()
        || texto("txtUsuario").as_deref() != Some(usuario.rotulo().as_str())
        || texto("pwdSenha").is_none_or(|senha| senha.is_empty())
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let id = assinaturas_externas::liberar(banco, escopo, &usuario.id, dias)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::RequisicaoInvalida)?;
    let destino = url(GERENCIAR, LIBERAR, escopo.processo, escopo.documento);
    Ok(Resposta::redirecionar(format!("{destino}#ID-{id}")))
}

pub(crate) fn rotear(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    let acao = match parametro_unico(alvo, "acao") {
        Some(cancelamento::ACAO) => {
            return Some(cancelamento::responder(
                metodo, alvo, corpo, banco, instalacao, cenario,
            ));
        }
        Some(acao @ (GERENCIAR | LIBERAR)) => acao,
        None if parametro_unico(alvo, "acao_ajax") == Some(AUTOCOMPLETE) => AUTOCOMPLETE,
        _ => return None,
    };
    let atender = || {
        let (processo, documento) = identidade(alvo, acao).ok_or(Estado::RequisicaoInvalida)?;
        let unidade = contexto(banco, instalacao, cenario, processo, documento)?;
        let escopo = Escopo {
            instalacao,
            cenario,
            processo,
            documento,
            unidade: &unidade,
        };
        let oferta = assinaturas_externas::oferta(banco, &escopo)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::NaoEncontrado)?;
        match (metodo, acao) {
            ("GET", GERENCIAR) => {
                let linhas = assinaturas_externas::listar(banco, &escopo)
                    .map_err(|_| Estado::DadosInsuficientes)?;
                Ok(gerenciar(&escopo, &oferta, &linhas))
            }
            ("POST", AUTOCOMPLETE) => autocompletar(corpo, &oferta),
            ("POST", LIBERAR) => liberar(banco, &escopo, corpo, &oferta),
            _ => Err(Estado::MetodoNaoPermitido),
        }
    };
    Some(atender().unwrap_or_else(Resposta::nova))
}
