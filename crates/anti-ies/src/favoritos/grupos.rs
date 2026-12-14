//! Simulador sintético de Grupos de Favoritos (`grupo_protocolo_modelo_*`).
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::favoritos::{self, GrupoFavoritoSimulado};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const LISTAR: &str = "grupo_protocolo_modelo_listar";
pub(crate) const CADASTRAR: &str = "grupo_protocolo_modelo_cadastrar";
pub(crate) const ALTERAR: &str = "grupo_protocolo_modelo_alterar";
pub(crate) const EXCLUIR: &str = "grupo_protocolo_modelo_excluir";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const TAMANHO_PAGINA: usize = 50;

pub(super) fn url_acao(acao: &str, extra: &str) -> String {
    format!("controlador.php?acao={acao}&{extra}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .ok()?
        .map(|c| c.unidade.as_str().to_owned())
}

fn redirecionar(destino: &str) -> Resposta {
    let mut resposta = Resposta::nova(Estado::Redirecionamento);
    resposta.localizacao = Some(destino.to_owned());
    resposta
}

fn nome_valido(nome: &str) -> Option<String> {
    let normalizado = nome.split_whitespace().collect::<Vec<_>>().join(" ");
    (!normalizado.is_empty()
        && normalizado.encode_utf16().count() <= 50
        && !normalizado.chars().any(char::is_control))
    .then_some(normalizado)
}

fn formulario_cadastro(unidade: &str, grupo: Option<&GrupoFavoritoSimulado>) -> Resposta {
    let (acao, botao, id, nome) = grupo.map_or(
        (CADASTRAR, "sbmCadastrarGrupoProtocoloModelo", "", ""),
        |g| {
            (
                ALTERAR,
                "sbmAlterarGrupoProtocoloModelo",
                g.id.as_str(),
                g.nome.as_str(),
            )
        },
    );
    let action = escapar(&url_acao(acao, &format!("acao_origem={acao}&")));
    Resposta::html(format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <form id='frmGrupoProtocoloModeloCadastro' method='post' action='{action}'>\
         <input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>\
         <button type='submit' name='{botao}' value='Salvar'>Salvar</button>\
         <input type='text' id='txtNome' name='txtNome' value='{}' maxlength='50'>\
         <input type='hidden' id='hdnIdGrupoProtocoloModelo' name='hdnIdGrupoProtocoloModelo' value='{}'>\
         </form></body></html>",
        escapar(unidade),
        escapar(nome),
        escapar(id),
    ))
}

fn ids_exclusao(corpo: &str) -> Option<Vec<String>> {
    let campos = pares(corpo)?;
    let unico = campo_unico(&campos, "hdnInfraItemId").unwrap_or_default();
    let multiplos = campo_unico(&campos, "hdnInfraItensSelecionados").unwrap_or_default();
    let mut ids = Vec::new();
    if !unico.is_empty() {
        ids.push(unico.to_owned());
    }
    for item in multiplos.split(',').filter(|s| !s.is_empty()) {
        if !ids.iter().any(|x| x == item) {
            ids.push(item.to_owned());
        }
    }
    (!ids.is_empty() && ids.iter().all(|id| id.bytes().all(|b| b.is_ascii_digit()))).then_some(ids)
}

fn renderizar_lista(unidade: &str, grupos: &[GrupoFavoritoSimulado], indice: usize) -> String {
    let total = grupos.len();
    let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
    let tamanho = fim - inicio;
    let legenda =
        crate::infra_paginacao::legenda("Lista de Grupos de Favoritos", total, inicio, fim);
    let action = escapar(&url_acao(LISTAR, &format!("acao_origem={LISTAR}&")));
    let novo = escapar(&url_acao(
        CADASTRAR,
        &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&"),
    ));
    let excluir_action = url_acao(EXCLUIR, &format!("acao_origem={LISTAR}&"));
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <form id='frmGrupoProtocoloModeloLista' method='post' action='{action}'>\
         <button id='btnNovo' type='button' onclick=\"location.href='{novo}'\">Novo</button>\
         <div id='divInfraAreaTabela'>",
        escapar(unidade),
    );
    if total > 0 {
        write!(
            html,
            "<table class='infraTableResponsiva infraTable' summary='Tabela de Grupos de Favoritos.'>\
             <caption class='infraCaption'>{legenda}</caption>\
             <tr><th></th><th>Nome</th><th>Ações</th></tr>"
        )
        .expect("formatação String");
        for g in &grupos[inicio..fim] {
            let id = escapar(&g.id);
            let nome = escapar(&g.nome);
            let editar = escapar(&url_acao(
                ALTERAR,
                &format!(
                    "acao_origem={LISTAR}&acao_retorno={LISTAR}&id_grupo_protocolo_modelo={}&",
                    g.id
                ),
            ));
            write!(
                html,
                "<tr class='infraTrClara'>\
                 <td><input class='infraCheckbox' type='checkbox' value='{id}'></td>\
                 <td>{nome}</td>\
                 <td><a href='{editar}'>Alterar</a>\
                 <a href='#ID-{id}' onclick=\"acaoExcluir('{id}','{nome}');\">Excluir</a></td></tr>"
            )
            .expect("formatação String");
        }
        html.push_str("</table>");
    } else {
        html.push_str(
            "<label class='infraLabelTabelaNenhumRegistro'>Nenhum registro encontrado.</label>",
        );
    }
    html.push_str("</div>");
    write!(
        html,
        "<input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>\
         <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'>\
         <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>\
         <input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value=''>\
         <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>\
         <script>function acaoExcluir(id,desc){{document.getElementById('hdnInfraItemId').value=id;\
         document.getElementById('frmGrupoProtocoloModeloLista').action='{excluir_action}';\
         document.getElementById('frmGrupoProtocoloModeloLista').submit();}}</script>"
    )
    .expect("formatação String");
    crate::infra_paginacao::controles(&mut html, total, indice);
    html.push_str("</form></body></html>");
    let _ = TAMANHO_PAGINA;
    html
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(sigla) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match parametro_unico(alvo, "acao") {
        Some(LISTAR) => {
            let Ok(grupos) = favoritos::listar_grupos(banco, instalacao, cenario, &sigla) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let Some(indice) =
                crate::infra_paginacao::pagina_do_pedido(metodo, corpo, grupos.len())
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            Resposta::html(renderizar_lista(&sigla, &grupos, indice))
        }
        Some(CADASTRAR) => match metodo {
            "GET" => formulario_cadastro(&sigla, None),
            "POST" => {
                let Some(campos) = pares(corpo) else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                if campo_unico(&campos, "hdnInfraTipoPagina") != Some("1")
                    || campo_unico(&campos, "hdnIdGrupoProtocoloModelo") != Some("")
                    || campo_unico(&campos, "sbmCadastrarGrupoProtocoloModelo") != Some("Salvar")
                {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                }
                let Some(nome) = campo_unico(&campos, "txtNome")
                    .and_then(decodificar_formulario)
                    .and_then(|v| nome_valido(&v))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                match favoritos::criar_grupo(banco, instalacao, cenario, &sigla, &nome) {
                    Ok(g) => redirecionar(&format!(
                        "{}#ID-{}",
                        url_acao(LISTAR, &format!("acao_origem={CADASTRAR}&")),
                        g.id
                    )),
                    Err(_) => Resposta::html("<html><body><script>alert('Já existe Grupo de Favorito com este Nome.');</script></body></html>".to_owned()),
                }
            }
            _ => Resposta::nova(Estado::MetodoNaoPermitido),
        },
        Some(ALTERAR) => match metodo {
            "GET" => {
                let Some(id) = parametro_unico(alvo, "id_grupo_protocolo_modelo") else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Ok(grupos) = favoritos::listar_grupos(banco, instalacao, cenario, &sigla)
                else {
                    return Resposta::nova(Estado::DadosInsuficientes);
                };
                let Some(grupo) = grupos.into_iter().find(|g| g.id == id) else {
                    return Resposta::nova(Estado::NaoEncontrado);
                };
                formulario_cadastro(&sigla, Some(&grupo))
            }
            "POST" => {
                let Some(campos) = pares(corpo) else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Some(id) = campo_unico(&campos, "hdnIdGrupoProtocoloModelo")
                    .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                if campo_unico(&campos, "hdnInfraTipoPagina") != Some("1")
                    || campo_unico(&campos, "sbmAlterarGrupoProtocoloModelo") != Some("Salvar")
                {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                }
                let Some(nome) = campo_unico(&campos, "txtNome")
                    .and_then(decodificar_formulario)
                    .and_then(|v| nome_valido(&v))
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                match favoritos::alterar_grupo(banco, instalacao, cenario, &sigla, id, &nome) {
                    Ok(true) => redirecionar(&format!(
                        "{}#ID-{id}",
                        url_acao(LISTAR, &format!("acao_origem={ALTERAR}&"))
                    )),
                    Ok(false) => Resposta::nova(Estado::NaoEncontrado),
                    Err(_) => Resposta::html("<html><body><script>alert('Já existe Grupo de Favorito com este Nome.');</script></body></html>".to_owned()),
                }
            }
            _ => Resposta::nova(Estado::MetodoNaoPermitido),
        },
        Some(EXCLUIR) => {
            if metodo != "POST" {
                return Resposta::nova(Estado::MetodoNaoPermitido);
            }
            let Some(ids) = ids_exclusao(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            for id in ids {
                match favoritos::excluir_grupo(banco, instalacao, cenario, &sigla, &id) {
                    Ok(true) => {}
                    Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
                    Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                }
            }
            redirecionar(&url_acao(LISTAR, &format!("acao_origem={EXCLUIR}&")))
        }
        _ => Resposta::nova(Estado::NaoEncontrado),
    }
}
