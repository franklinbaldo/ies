//! Oferta e exclusão sintéticas do catálogo SQLite.
use super::criacao::{LISTAR, SISTEMA, UNIDADE, contexto};
use super::{Estado, Resposta, parametro_unico};
use crate::processo_envio::{campo_unico, pares};
use iesei::{acompanhamentos, instalacao::Instalacao};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(super) const EXCLUIR: &str = "grupo_acompanhamento_excluir";

pub(super) fn publicar_script(html: &mut String) {
    write!(
        html,
        r#"<script>
        function acaoExcluir(id,desc){{
          if(confirm('Excluir grupo?')){{
            document.getElementById('hdnInfraItemId').value=id;
            document.getElementById('frmGrupoAcompanhamentoLista').action='controlador.php?acao={EXCLUIR}&acao_origem={LISTAR}&{}';
            document.getElementById('frmGrupoAcompanhamentoLista').submit();
          }}
        }}
        </script>"#,
        contexto(),
    ).expect("formatação String");
}

fn id_individual(corpo: &str) -> Option<&str> {
    let campos = pares(corpo)?;
    let total = campo_unico(&campos, "hdnInfraNroItens")?
        .parse::<usize>()
        .ok()?;
    let ok_campos = campos.len() == 4
        || (campos.len() == 5 && campo_unico(&campos, "hdnInfraPaginaAtual").is_some());
    if !ok_campos
        || total == 0
        || campo_unico(&campos, "hdnInfraTipoPagina") != Some("1")
        || campo_unico(&campos, "hdnInfraItensSelecionados") != Some("")
    {
        return None;
    }
    let id = campo_unico(&campos, "hdnInfraItemId")?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    if parametro_unico(alvo, "infra_sistema") != Some(SISTEMA)
        || parametro_unico(alvo, "infra_unidade_atual") != Some(UNIDADE)
        || parametro_unico(alvo, "acao_origem") != Some(LISTAR)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(id) = id_individual(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some((unidade, _)) = super::grupos(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match acompanhamentos::excluir_grupo(banco, instalacao, cenario, &unidade, id) {
        Ok(true) => Resposta::redirecionar(format!(
            "controlador.php?acao={LISTAR}&acao_origem={EXCLUIR}&{}",
            contexto()
        )),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}
