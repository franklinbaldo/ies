//! Cadastro sintético de um grupo com o contato oferecido por RI1225.
use super::{
    CADASTRAR, Estado, INFRA_HASH, LISTAR, Resposta, SISTEMA, UNIDADE, campo_unico,
    decodificar_formulario, escapar, pares, url,
};
use crate::protocolo_sintetico::CONTATOS_RI1225;
use iesei::grupo_contato::{self, Escopo, Membro};
use rusqlite::Transaction;

pub(super) fn pagina(unidade: &str) -> Resposta {
    let unidade = escapar(unidade);
    let action = escapar(&url(CADASTRAR, &format!("acao_origem={CADASTRAR}&")));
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
        <div id="divInfraBarraLocalizacao">Novo Grupo de Contatos</div>
        <form id="frmGrupoContatoCadastro" method="post" onsubmit="return OnSubmitForm();" action="{action}">
          <input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="1">
          <button type="submit" name="sbmCadastrarGrupoContato" value="Salvar">Salvar</button>
          <input type="text" id="txtNome" name="txtNome" value="" maxlength="50">
          <textarea name="txaDescricao" onkeypress="return infraLimitarTexto(this,event,250);"></textarea>
          <input type="text" id="txtContato" name="txtContato">
          <input type="hidden" id="hdnIdContato" name="hdnIdContato" value="">
          <select id="selContatos" name="selContatos" multiple></select>
          <input type="hidden" id="hdnIdGrupoContato" name="hdnIdGrupoContato" value="">
          <input type="hidden" id="hdnContatos" name="hdnContatos" value="">
        </form></body></html>"#
    ))
}

fn dados(corpo: &str) -> Option<(String, String, Membro)> {
    let pares = pares(corpo)?;
    let campo = |chave| campo_unico(&pares, chave);
    if pares.len() != 8
        || campo("hdnInfraTipoPagina") != Some("1")
        || campo("sbmCadastrarGrupoContato") != Some("Salvar")
        || campo("txtContato") != Some("")
        || campo("hdnIdContato") != Some("")
        || campo("hdnIdGrupoContato") != Some("")
    {
        return None;
    }
    let nome = decodificar_formulario(campo("txtNome")?)?;
    let descricao = decodificar_formulario(campo("txaDescricao")?)?;
    if !grupo_contato::nome_valido(&nome) || !grupo_contato::descricao_valida(&descricao) {
        return None;
    }
    let contato = decodificar_formulario(campo("hdnContatos")?)?;
    let (id, rotulo) = contato.split_once('±')?;
    CONTATOS_RI1225.contains(&(id, rotulo)).then(|| {
        (
            nome,
            descricao,
            Membro {
                id: id.to_owned(),
                nome: rotulo.to_owned(),
            },
        )
    })
}

pub(super) fn criar(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    corpo: &str,
) -> Result<Resposta, Estado> {
    let (nome, descricao, membro) = dados(corpo).ok_or(Estado::RequisicaoInvalida)?;
    let id = grupo_contato::criar(tx, contexto, &nome, &descricao, membro)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let destino = url(
        LISTAR,
        &format!("acao_origem={CADASTRAR}&id_grupo_contato={id}&"),
    );
    Ok(Resposta::redirecionar(format!("{destino}#ID-{id}")))
}
