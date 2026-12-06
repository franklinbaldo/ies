//! Exclusão sintética de grupo, sem atribuir formulário ao SEI real.
use super::{
    Connection, Escopo, Estado, HASH, Resposta, campo_unico, decodificar_formulario, escapar,
    grupos_envio, pares,
};
use std::fmt::Write as _;

// Hipótese sintética exclusiva da bancada; nenhum contrato de POST SEI real.
pub(super) fn tela_exclusao(banco: &Connection, escopo: Escopo<'_>, id: &str) -> Resposta {
    match grupos_envio::obter(banco, escopo, id) {
        Ok(Some((grupo, membros))) => {
            if !grupos_envio::texto_representavel(&grupo.nome, &grupo.descricao) {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            let foto = grupos_envio::foto_exclusao(escopo, &grupo, &membros);
            let mut html = format!(
                "<html><body><form id='frmGrupoCadastro' method='post' action='controlador.php?acao=grupo_unidade_excluir&amp;infra_hash={HASH}'>\
                 <input type='hidden' name='hdnIdGrupoUnidade' value='{}'>\
                 <input type='hidden' name='aiesFotoGrupoExclusao' value='{}'>\
                 <input disabled type='text' name='txtNome' value='{}'><textarea disabled name='txaDescricao'>\n{}</textarea>\
                 <select disabled name='selUnidades' multiple>",
                escapar(id),
                escapar(&foto),
                escapar(&grupo.nome),
                escapar(&grupo.descricao)
            );
            for membro in membros {
                write!(
                    html,
                    "<option value='{}'>{}</option>",
                    escapar(&membro.id),
                    escapar(&membro.nome)
                )
                .expect("String");
            }
            html.push_str(
                "</select><input disabled type='hidden' name='hdnUnidades' value=''>\
                <input type='submit' name='aiesExcluirGrupo' value='Excluir'></form></body></html>",
            );
            Resposta::html(html)
        }
        Ok(None) => Resposta::nova(Estado::NaoEncontrado),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

// A foto é recebida do GET e comparada dentro da transação R483.
pub(super) fn confirmar_exclusao(banco: &Connection, escopo: Escopo<'_>, corpo: &str) -> Resposta {
    let Some(campos) = pares(corpo).filter(|c| c.len() == 3) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let ler = |chave| campo_unico(&campos, chave).and_then(decodificar_formulario);
    let (Some(id), Some(foto)) = (ler("hdnIdGrupoUnidade"), ler("aiesFotoGrupoExclusao")) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if id.is_empty()
        || !foto.starts_with("excluir.v1.")
        || campo_unico(&campos, "aiesExcluirGrupo") != Some("Excluir")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match grupos_envio::excluir_com_foto(banco, escopo, &id, &foto) {
        Ok(()) => Resposta::redirecionar("controlador.php?acao=grupo_unidade_listar".into()),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
