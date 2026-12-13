use super::HASH;
use crate::{Estado, Resposta, parametro_unico};
use iesei::blocos::{self, Tipo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

fn tipo_do_cadastro(alvo: &str) -> Option<(Tipo, &'static str)> {
    match parametro_unico(alvo, "acao") {
        Some("bloco_assinatura_cadastrar") => {
            Some((Tipo::Assinatura, "bloco_assinatura_cadastrar"))
        }
        Some("bloco_interno_cadastrar") => Some((Tipo::Interno, "bloco_interno_cadastrar")),
        Some("bloco_reuniao_cadastrar") => Some((Tipo::Reuniao, "bloco_reuniao_cadastrar")),
        _ => None,
    }
}

pub(crate) fn acao_cadastrar(tipo: Tipo) -> &'static str {
    match tipo {
        Tipo::Assinatura => "bloco_assinatura_cadastrar",
        Tipo::Interno => "bloco_interno_cadastrar",
        Tipo::Reuniao => "bloco_reuniao_cadastrar",
    }
}

pub(crate) fn cadastro(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Some((tipo, acao)) = tipo_do_cadastro(alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if metodo == "POST" {
        let Some(pares) = crate::processo_envio::pares(corpo) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
        let Some(descricao) =
            campo("txtDescricao").and_then(crate::processo_envio::decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if pares.len() != 3
            || campo("selGrupoBloco") != Some("null")
            || campo("sbmCadastrarBloco") != Some("Salvar")
            || descricao.trim().is_empty()
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return match blocos::acrescentar(banco, instalacao, cenario, tipo, &descricao) {
            Ok(id) => Resposta::redirecionar(format!(
                "controlador.php?acao={}&id_bloco={id}",
                tipo.acao()
            )),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        };
    }
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    match blocos::ler(banco, instalacao, cenario, tipo) {
        Ok(Some(_)) => {
            let resposta = Resposta::html(format!(
                "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao={acao}&amp;infra_hash={HASH}'>\
            <textarea name='txtDescricao'></textarea>\
            <select name='selGrupoBloco'><option value='null'>Nenhum</option></select>\
            <button type='submit' name='sbmCadastrarBloco' value='Salvar'>Salvar</button></form></body></html>"
            ));
            let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
                return resposta;
            };
            crate::lupa_unidades::oferecer(
                resposta,
                banco,
                iesei::grupos_envio::Escopo {
                    instalacao,
                    cenario,
                    unidade: controle.unidade.as_str(),
                },
                crate::lupa_unidades::ACAO_BLOCO,
            )
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}
