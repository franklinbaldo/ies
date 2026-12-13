//! Forma PEN1 e estado sintético para a duplicação de um documento.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::{
    duplicacao_processo::{self, Oferecido},
    instalacao::Instalacao,
    processos::{self, ProcessoSimulado},
};
use rusqlite::Connection;
use std::{collections::BTreeMap, fmt::Write as _};

const ACAO: &str = "procedimento_duplicar";
const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";

fn url(id: &str, de: &str) -> String {
    format!(
        "controlador.php?acao={ACAO}&acao_origem={de}&acao_retorno=arvore_visualizar&arvore=1&id_procedimento={id}&{CONTEXTO}&infra_hash={HASH}"
    )
}

pub(crate) fn link_da_barra(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &ProcessoSimulado,
    unidade: &str,
) -> Result<String, Estado> {
    if !processo.pode_incluir_documento(unidade)
        || duplicacao_processo::oferta(banco, instalacao, cenario, &processo.id)
            .map_err(|_| Estado::DadosInsuficientes)?
            .is_empty()
    {
        return Ok(String::new());
    }
    Ok(format!(
        r#"<a href="{}">Duplicar Processo</a>"#,
        escapar(&url(&processo.id, "arvore_visualizar")),
    ))
}

struct Formulario<'a> {
    origem: &'a str,
    documentos: &'a [Oferecido],
    itens: String,
    total: String,
}

impl<'a> Formulario<'a> {
    fn novo(origem: &'a str, documentos: &'a [Oferecido]) -> Self {
        let itens = documentos
            .iter()
            .map(|doc| doc.id.as_str())
            .collect::<Vec<_>>()
            .join(",");
        Self {
            origem,
            documentos,
            itens,
            total: documentos.len().to_string(),
        }
    }

    fn fixos(&self) -> [(&str, &str); 8] {
        [
            ("hdnInfraTipoPagina", "2"),
            ("hdnIdProtocolo", self.origem),
            ("hdnIdInteressado", ""),
            ("hdnInfraNroItens", &self.total),
            ("hdnInfraItemId", ""),
            ("hdnInfraItens", &self.itens),
            ("hdnInfraItensHash", HASH),
            ("hdnInfraSelecoes", "false"),
        ]
    }

    fn html(&self, aceite: Option<(&[&str], &str)>) -> String {
        let action = escapar(&url(self.origem, ACAO));
        let aceite_joined = aceite.map(|(ids, _)| ids.join(","));
        let selecionados = aceite_joined.as_deref().unwrap_or(self.itens.as_str());
        let mut html = format!(
            r#"<html><body><form id="frmProcedimentoDuplicar" name="frmProcedimentoDuplicar" method="post" action="{action}">
            <button type="button" id="btnDuplicarProcesso" name="btnDuplicarProcesso" onclick="duplicar();">Duplicar</button>
            <input type="text" id="txtInteressado" name="txtInteressado" value=""/>
            <input type="checkbox" id="chkSinProcessosRelacionados" name="chkSinProcessosRelacionados" value=""/>
            <table id="tblDocumentos"><tr><th></th><th>Documento</th><th>Nº SEI</th></tr>"#
        );
        for (i, doc) in self.documentos.iter().enumerate() {
            let checked = if aceite.is_none_or(|(ids, _)| ids.contains(&doc.id.as_str())) {
                " checked"
            } else {
                ""
            };
            write!(
                html,
                r#"<tr><td><input type="checkbox" id="chkInfraItem{i}" name="chkInfraItem{i}" value="{}"{checked}/></td><td>{}</td><td>{}</td></tr>"#,
                escapar(&doc.id),
                escapar(&doc.tipo),
                escapar(&doc.numero),
            )
            .expect("formatação String");
        }
        html.push_str("</table>");
        for (nome, valor) in self.fixos().into_iter().chain([
            ("hdnFlagDuplicarProcesso", "0"),
            ("hdnInfraItensSelecionados", selecionados),
        ]) {
            write!(
                html,
                r#"<input type="hidden" id="{nome}" name="{nome}" value="{}"/>"#,
                escapar(valor)
            )
            .expect("formatação String");
        }
        html.push_str("</form>");
        if let Some((_, novo)) = aceite {
            write!(
                html,
                "<script>window.parent.parent.document.location.href = 'controlador.php?acao=procedimento_trabalhar&id_procedimento={novo}&montar_visualizacao=1&{CONTEXTO}&infra_hash={HASH}';</script>"
            )
            .expect("formatação String");
        }
        html.push_str("</body></html>");
        html
    }

    fn validar(&self, corpo: &str) -> Option<Vec<&Oferecido>> {
        use crate::processo_envio::decodificar_formulario;

        let mut campos = BTreeMap::new();
        for campo in corpo.split('&') {
            let (nome, valor) = campo.split_once('=')?;
            let nome = decodificar_formulario(nome)?;
            let valor = decodificar_formulario(valor)?;
            if campos.insert(nome, valor).is_some() {
                return None;
            }
        }
        if campos.remove("hdnFlagDuplicarProcesso").as_deref() != Some("1")
            || campos
                .remove("txtInteressado")
                .is_some_and(|v| !v.is_empty())
            || self
                .fixos()
                .into_iter()
                .any(|(nome, valor)| campos.remove(nome).as_deref() != Some(valor))
        {
            return None;
        }
        let selecao = campos.remove("hdnInfraItensSelecionados")?;
        if selecao.is_empty() {
            return None;
        }
        let mut escolhidos = Vec::new();
        let mut vistos = std::collections::BTreeSet::new();
        for id in selecao.split(',') {
            if id.is_empty() || !vistos.insert(id.to_owned()) {
                return None;
            }
            let (indice, documento) = self
                .documentos
                .iter()
                .enumerate()
                .find(|(_, doc)| doc.id == id)?;
            if campos.remove(&format!("chkInfraItem{indice}")).as_deref() != Some(id) {
                return None;
            }
            escolhidos.push(documento);
        }
        campos.is_empty().then_some(escolhidos)
    }
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let resultado = atender(metodo, alvo, corpo, banco, instalacao, cenario);
    resultado.map_or_else(Resposta::nova, Resposta::html)
}

fn atender(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<String, Estado> {
    let acao_origem = match metodo {
        "GET" => "arvore_visualizar",
        "POST" => ACAO,
        _ => return Err(Estado::MetodoNaoPermitido),
    };
    let campo = |nome| parametro_unico(alvo, nome);
    let id = campo("id_procedimento").ok_or(Estado::RequisicaoInvalida)?;
    if campo("acao_origem") != Some(acao_origem)
        || campo("acao_retorno") != Some("arvore_visualizar")
        || campo("arvore") != Some("1")
        || campo("infra_hash") != Some(HASH)
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let controle = iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::DadosInsuficientes)?;
    let unidade = controle.unidade.as_str();
    let processo = processos::ler(banco, instalacao, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?
        .filter(|processo| processo.pode_incluir_documento(unidade))
        .ok_or(Estado::DadosInsuficientes)?;
    let documentos = duplicacao_processo::oferta(banco, instalacao, cenario, &processo.id)
        .map_err(|_| Estado::DadosInsuficientes)?;
    if documentos.is_empty() {
        return Err(Estado::DadosInsuficientes);
    }
    let formulario = Formulario::novo(id, &documentos);
    if metodo == "GET" {
        return Ok(formulario.html(None));
    }
    let escolhidos = formulario
        .validar(corpo)
        .ok_or(Estado::RequisicaoInvalida)?;
    let ids: Vec<&str> = escolhidos.iter().map(|d| d.id.as_str()).collect();
    let novo = duplicacao_processo::duplicar_varios(
        banco,
        instalacao,
        cenario,
        duplicacao_processo::PedidoVarios {
            origem: id,
            unidade,
            documentos: &ids,
            oferecidos: &documentos,
        },
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    Ok(formulario.html(Some((&ids, &novo))))
}
