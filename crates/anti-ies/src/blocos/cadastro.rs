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
        let Some(grupo) =
            campo("selGrupoBloco").and_then(crate::processo_envio::decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let hdn_presente = campo("hdnUnidades").is_some();
        let hdn_id_presente = campo("hdnIdUnidade").is_some();
        if campo("hdnIdUnidade").is_some_and(|v| !v.is_empty()) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        let unidades = match campo("hdnUnidades") {
            Some(valor) => match crate::processo_envio::decodificar_formulario(valor) {
                Some(u) => u,
                None => return Resposta::nova(Estado::RequisicaoInvalida),
            },
            None => String::new(),
        };
        let esperados = 3 + usize::from(hdn_presente) + usize::from(hdn_id_presente);
        if pares.len() != esperados
            || grupo.is_empty()
            || campo("sbmCadastrarBloco") != Some("Salvar")
            || descricao.trim().is_empty()
            || !crate::bloco_destino_sintetico::grupo_permitido(banco, instalacao, cenario, &grupo)
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        if tipo == Tipo::Interno && !unidades.is_empty() {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        let Some(destinos) = crate::bloco_destino_sintetico::parse_unidades(&unidades) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let catalogo = if destinos.is_empty() {
            Vec::new()
        } else {
            let Ok(Some(oferecidos)) =
                crate::bloco_destino_sintetico::catalogo(banco, instalacao, cenario)
            else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let cat: Vec<iesei::bloco_destino_sintetico::Destino> = oferecidos
                .into_iter()
                .map(|m| iesei::bloco_destino_sintetico::Destino {
                    id: m.id,
                    nome: m.nome,
                })
                .collect();
            for d in &destinos {
                if !cat.iter().any(|c| c == d) {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                }
            }
            cat
        };
        let Ok(id) = blocos::acrescentar(banco, instalacao, cenario, tipo, &descricao) else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        if grupo != "null" || !destinos.is_empty() {
            let pedido = iesei::bloco_destino_sintetico::Cadastro {
                descricao,
                grupo,
                destinos,
            };
            if !matches!(
                iesei::bloco_destino_sintetico::alterar_tipado(
                    banco, instalacao, cenario, tipo, &id, &pedido, &catalogo,
                ),
                Ok(iesei::bloco_destino_sintetico::Confirmacao::Acrescentado)
            ) {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
        }
        return Resposta::redirecionar(format!(
            "controlador.php?acao={}&id_bloco={id}",
            tipo.acao()
        ));
    }
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    match blocos::ler(banco, instalacao, cenario, tipo) {
        Ok(Some(_)) => {
            let opcoes =
                crate::bloco_destino_sintetico::opcoes_grupo(banco, instalacao, cenario, "null");
            let destinos_html = if instalacao.url_base() == crate::bloco_destino_sintetico::ORIGEM
                && tipo != Tipo::Interno
            {
                format!(
                    "<input type='hidden' name='hdnUnidades' id='hdnUnidades' value=''>\
                         <input type='text' id='txtUnidade' name='txtUnidade'>\
                         <input type='hidden' id='hdnIdUnidade' name='hdnIdUnidade' value=''>\
                         <script>objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_outras&infra_hash={HASH}');</script>"
                )
            } else {
                String::new()
            };
            let resposta = Resposta::html(format!(
                "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao={acao}&amp;infra_hash={HASH}'>\
            <textarea name='txtDescricao'></textarea>\
            <select name='selGrupoBloco'>{opcoes}</select>\
            {destinos_html}\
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
