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

fn extrair_destinos(
    pares: &[(&str, &str)],
    tipo: Tipo,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<Vec<iesei::bloco_destino_sintetico::Destino>, Estado> {
    use iesei::bloco_destino_sintetico::Destino;
    for (nome, _) in pares {
        if !matches!(
            *nome,
            "txtDescricao"
                | "txaDescricao"
                | "selGrupoBloco"
                | "sbmCadastrarBloco"
                | "txtUnidade"
                | "hdnIdUnidade"
                | "hdnUnidades"
                | "selUnidades"
                | "hdnIdBloco"
                | "txtIdBloco"
                | "hdnInfraTipoPagina"
        ) {
            return Err(Estado::RequisicaoInvalida);
        }
    }
    let hdn = crate::processo_envio::campo_unico(pares, "hdnUnidades")
        .and_then(crate::processo_envio::decodificar_formulario);
    let sel_unidades: Vec<String> = pares
        .iter()
        .filter(|(k, _)| *k == "selUnidades")
        .map(|(_, v)| {
            crate::processo_envio::decodificar_formulario(v).ok_or(Estado::RequisicaoInvalida)
        })
        .collect::<Result<_, _>>()?;
    let hdn_str = hdn.as_deref().unwrap_or("");
    if tipo == Tipo::Interno && (!hdn_str.is_empty() || !sel_unidades.is_empty()) {
        return Err(Estado::RequisicaoInvalida);
    }
    let mut destinos = Vec::new();
    if !hdn_str.is_empty() {
        for item in hdn_str.split('¥') {
            let Some((id, nome)) = item.split_once('±') else {
                return Err(Estado::RequisicaoInvalida);
            };
            if id.is_empty()
                || !id.bytes().all(|b| b.is_ascii_digit())
                || nome.is_empty()
                || nome.contains('±')
                || destinos.iter().any(|d: &Destino| d.id == id)
            {
                return Err(Estado::RequisicaoInvalida);
            }
            destinos.push(Destino {
                id: id.to_owned(),
                nome: nome.to_owned(),
            });
        }
    }
    if !sel_unidades.is_empty() {
        let ids: Vec<&str> = destinos.iter().map(|d| d.id.as_str()).collect();
        let sel_refs: Vec<&str> = sel_unidades.iter().map(String::as_str).collect();
        if ids != sel_refs {
            return Err(Estado::RequisicaoInvalida);
        }
    }
    if !destinos.is_empty() {
        let Ok(Some(catalogo)) =
            crate::bloco_destino_sintetico::catalogo(banco, instalacao, cenario)
        else {
            return Err(Estado::DadosInsuficientes);
        };
        for d in &destinos {
            let valido = catalogo
                .iter()
                .filter(|c| c.id == d.id && c.nome == d.nome)
                .count()
                == 1;
            if !valido {
                return Err(Estado::RequisicaoInvalida);
            }
        }
    }
    Ok(destinos)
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
        let Some(descricao) = campo("txtDescricao")
            .or_else(|| campo("txaDescricao"))
            .and_then(crate::processo_envio::decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let Some(grupo) =
            campo("selGrupoBloco").and_then(crate::processo_envio::decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if campo("sbmCadastrarBloco") != Some("Salvar")
            || descricao.trim().is_empty()
            || grupo.trim().is_empty()
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        if grupo != "null" {
            let Ok(grupos) =
                crate::bloco_destino_sintetico::grupos_unidade(banco, instalacao, cenario)
            else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            if !grupos.iter().any(|g| g.id == grupo) {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
        }
        let destinos = match extrair_destinos(&pares, tipo, banco, instalacao, cenario) {
            Ok(d) => d,
            Err(estado) => return Resposta::nova(estado),
        };
        return match blocos::acrescentar_com_opcoes(
            banco, instalacao, cenario, tipo, &descricao, &grupo, &destinos,
        ) {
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
            let grupos =
                match crate::bloco_destino_sintetico::grupos_unidade(banco, instalacao, cenario) {
                    Ok(g) => g,
                    Err(estado) => return Resposta::nova(estado),
                };
            let sel_grupo = crate::bloco_destino_sintetico::select_grupo_html("null", &grupos);
            let resposta = Resposta::html(format!(
                "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao={acao}&amp;infra_hash={HASH}'>\
            <textarea name='txtDescricao'></textarea>\
            {sel_grupo}\
            <input type='text' name='txtUnidade' id='txtUnidade'>\
            <input type='hidden' name='hdnIdUnidade' id='hdnIdUnidade' value=''>\
            <select name='selUnidades' id='selUnidades' multiple></select>\
            <input type='hidden' name='hdnUnidades' id='hdnUnidades' value=''>\
            <button type='submit' name='sbmCadastrarBloco' value='Salvar'>Salvar</button></form>\
            <script>objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_outras&infra_hash={HASH}');</script>\
            </body></html>"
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
