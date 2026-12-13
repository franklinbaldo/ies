//! Formulários de grupo com seleção de um contato oferecido por RI1225.
use super::{
    ALTERAR, CADASTRAR, Estado, INFRA_HASH, LISTAR, Resposta, SISTEMA, UNIDADE, campo_unico,
    decodificar_formulario, escapar, pares, url,
};
use crate::protocolo_sintetico::CONTATOS_RI1225;
use iesei::grupo_contato::{self, Escopo, Grupo, Membro};
use rusqlite::Transaction;
use std::fmt::Write as _;

pub(super) fn pagina(unidade: &str, grupo: Option<&Grupo>) -> Resposta {
    let unidade = escapar(unidade);
    let (acao, botao, titulo) = if grupo.is_some() {
        (
            ALTERAR,
            "sbmAlterarGrupoContato",
            "Alterar Grupo de Contatos",
        )
    } else {
        (
            CADASTRAR,
            "sbmCadastrarGrupoContato",
            "Novo Grupo de Contatos",
        )
    };
    let action = escapar(&url(acao, &format!("acao_origem={acao}&")));
    let (id, nome, descricao) = grupo.map_or_else(
        || (String::new(), String::new(), String::new()),
        |g| (escapar(&g.id), escapar(&g.nome), escapar(&g.descricao)),
    );
    let mut contatos = String::new();
    for membro in grupo.into_iter().flat_map(|g| &g.membros) {
        write!(
            contatos,
            "<option value='{}'>{}</option>",
            escapar(&membro.id),
            escapar(&membro.nome),
        )
        .expect("String");
    }
    Resposta::html(format!(
        r#"<html><head><script>
        function inicializar() {{
            objLupaContatos = new infraLupaSelect('selContatos','hdnContatos','controlador.php?acao=contato_selecionar');
            objAutoCompletarContato = new infraAjaxAutoCompletar('hdnIdContato','txtContato','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}');
            objAutoCompletarContato.prepararExecucao = function(){{
                return 'palavras_pesquisa='+encodeURIComponent(document.getElementById('txtContato').value);
            }};
            objAutoCompletarContato.processarResultado = function(id,descricao){{
                objLupaContatos.adicionar(id,descricao,document.getElementById('txtContato'));
            }};
        }}
        function OnSubmitForm() {{ return document.getElementById('txtNome').value.trim() !== ''; }}
        </script></head><body><a id="lnkInfraUnidade">{unidade}</a>
        <div id="divInfraBarraLocalizacao">{titulo}</div>
        <form id="frmGrupoContatoCadastro" method="post" onsubmit="return OnSubmitForm();" action="{action}">
          <input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="1">
          <button type="submit" name="{botao}" value="Salvar">Salvar</button>
          <input type="text" id="txtNome" name="txtNome" value="{nome}" maxlength="50">
          <textarea name="txaDescricao" onkeypress="return infraLimitarTexto(this,event,250);">{descricao}</textarea>
          <input type="text" id="txtContato" name="txtContato">
          <input type="hidden" id="hdnIdContato" name="hdnIdContato" value="">
          <select id="selContatos" name="selContatos" multiple>{contatos}</select>
          <input type="hidden" id="hdnIdGrupoContato" name="hdnIdGrupoContato" value="{id}">
          <input type="hidden" id="hdnContatos" name="hdnContatos" value="">
        </form></body></html>"#
    ))
}

fn dados<'a>(corpo: &'a str, botao: &str) -> Option<(&'a str, String, String, Vec<Membro>)> {
    let pares = pares(corpo)?;
    let campo = |chave| campo_unico(&pares, chave);
    if pares.len() != 8
        || campo("hdnInfraTipoPagina") != Some("1")
        || campo(botao) != Some("Salvar")
        || campo("txtContato") != Some("")
        || campo("hdnIdContato") != Some("")
    {
        return None;
    }
    let grupo = campo("hdnIdGrupoContato")?;
    let nome = decodificar_formulario(campo("txtNome")?)?;
    let descricao = decodificar_formulario(campo("txaDescricao")?)?;
    if !grupo_contato::descricao_valida(&descricao) {
        return None;
    }
    let contatos = decodificar_formulario(campo("hdnContatos")?)?;
    if contatos.is_empty() {
        return None;
    }
    let mut ids = std::collections::HashSet::new();
    let mut membros = Vec::new();
    for item in contatos.split('¥') {
        let (id, rotulo) = item.split_once('±')?;
        if !CONTATOS_RI1225.contains(&(id, rotulo)) || !ids.insert(id) {
            return None;
        }
        membros.push(Membro {
            id: id.to_owned(),
            nome: rotulo.to_owned(),
        });
    }
    (!membros.is_empty()).then_some((grupo, nome, descricao, membros))
}

pub(super) fn criar(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    corpo: &str,
) -> Result<Resposta, Estado> {
    let ("", nome, descricao, membros) = dados(corpo, "sbmCadastrarGrupoContato")
        .filter(|(_, nome, _, _)| grupo_contato::nome_valido(nome))
        .ok_or(Estado::RequisicaoInvalida)?
    else {
        return Err(Estado::RequisicaoInvalida);
    };
    let id = grupo_contato::criar_varios(tx, contexto, &nome, &descricao, &membros)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let destino = url(
        LISTAR,
        &format!("acao_origem={CADASTRAR}&id_grupo_contato={id}&"),
    );
    Ok(Resposta::redirecionar(format!("{destino}#ID-{id}")))
}

pub(super) fn alterar(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    corpo: &str,
) -> Result<Resposta, Estado> {
    let (id, nome, descricao, membros) = dados(corpo, "sbmAlterarGrupoContato")
        .filter(|(_, nome, _, _)| grupo_contato::nome_valido(nome))
        .ok_or(Estado::RequisicaoInvalida)?;
    match grupo_contato::alterar_varios(tx, contexto, id, &nome, &descricao, &membros) {
        Ok(true) => {
            let destino = url(LISTAR, &format!("acao_origem={ALTERAR}&"));
            Ok(Resposta::redirecionar(format!("{destino}#ID-{id}")))
        }
        Ok(false) => Err(Estado::NaoEncontrado),
        Err(rusqlite::Error::InvalidQuery) => Err(Estado::RequisicaoInvalida),
        Err(_) => Err(Estado::DadosInsuficientes),
    }
}
