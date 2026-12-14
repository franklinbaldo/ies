//! Lista sintética de Favoritos (`protocolo_modelo_listar`).
use crate::processo_envio::{campo_unico, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::banco_cassettes;
use iesei::favoritos::{self, FavoritoSimulado};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

mod escrita;
pub(crate) mod grupos;

pub(crate) const LISTAR: &str = "protocolo_modelo_listar";
pub(crate) const GERENCIAR: &str = "protocolo_modelo_gerenciar";
pub(crate) const CADASTRAR: &str = "protocolo_modelo_cadastrar";
pub(crate) const ALTERAR: &str = "protocolo_modelo_alterar";
pub(crate) const EXCLUIR: &str = "protocolo_modelo_excluir";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const TAMANHO_PAGINA: usize = 50;

fn url_acao(acao: &str, extra: &str) -> String {
    format!("controlador.php?acao={acao}&{extra}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    banco_cassettes::ler(banco, instalacao, cenario)
        .ok()?
        .map(|c| c.unidade.as_str().to_owned())
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok && unidade(banco, instalacao, cenario).is_some() {
        let link = format!(
            "<a href='{}'>Favoritos</a></body>",
            escapar(&url_acao(LISTAR, ""))
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &link, 1);
    }
    resposta
}

fn indice_post(corpo: &str) -> Option<usize> {
    let campos = pares(corpo)?;
    if let Some(grupo) = campo_unico(&campos, "selGrupoProtocoloModelo")
        && grupo != "null"
        && !grupo.is_empty()
    {
        return None;
    }
    campo_unico(&campos, "hdnInfraPaginaAtual")?.parse().ok()
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    match parametro_unico(alvo, "acao") {
        Some(LISTAR) => {}
        Some(GERENCIAR | CADASTRAR | ALTERAR | EXCLUIR) => {
            let Some(sigla) = unidade(banco, instalacao, cenario) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            return escrita::responder_escrita(
                metodo, alvo, corpo, banco, instalacao, cenario, &sigla,
            );
        }
        _ => return Resposta::nova(Estado::NaoEncontrado),
    }
    let indice = match metodo {
        "GET" => 0,
        "POST" => match indice_post(corpo) {
            Some(i) => i,
            None => return Resposta::nova(Estado::RequisicaoInvalida),
        },
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    let Some(sigla) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(linhas) = favoritos::listar(banco, instalacao, cenario, &sigla) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if indice >= linhas.len().div_ceil(TAMANHO_PAGINA).max(1) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    Resposta::html(renderizar(&sigla, &linhas, indice))
}

fn renderizar(unidade: &str, linhas: &[FavoritoSimulado], indice: usize) -> String {
    let total = linhas.len();
    let inicio = indice * TAMANHO_PAGINA;
    let fim = (inicio + TAMANHO_PAGINA).min(total);
    let tamanho = fim - inicio;
    let action = escapar(&url_acao(LISTAR, &format!("acao_origem={LISTAR}&")));
    let grupos_url = escapar(&url_acao(
        grupos::LISTAR,
        &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&"),
    ));
    let excluir_action = url_acao(EXCLUIR, &format!("acao_origem={LISTAR}&"));
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>\
         <form id='frmProtocoloModeloLista' method='post' action='{action}'>\
         <button id='btnGrupo' type='button' value='Grupos' onclick=\"location.href='{grupos_url}'\">Grupos</button>\
         <select id='selGrupoProtocoloModelo' name='selGrupoProtocoloModelo'>\
         <option value='null' selected>Todos</option></select>",
        escapar(unidade)
    );
    html.push_str("<div id='divInfraAreaTabela'>");
    if total > 0 {
        let contagem = match total {
            1 => "1 registro".to_owned(),
            2..=TAMANHO_PAGINA => format!("{total} registros"),
            _ => format!("{total} registros - {} a {fim}", inicio + 1),
        };
        write!(
            html,
            "<table summary='Tabela de Favoritos.'><caption class='infraCaption'>Lista de Favoritos ({contagem}):</caption>\
             <tr><th></th><th>Protocolo</th><th>Tipo</th><th>Usuário</th><th>Data</th><th>Descrição</th><th>Grupo</th><th>Ações</th></tr>"
        )
        .expect("formatação String");
        for fav in &linhas[inicio..fim] {
            let id = escapar(&fav.id);
            let protocolo = escapar(&fav.protocolo);
            let tipo = escapar(&fav.tipo);
            let usuario = escapar(&fav.usuario);
            let data = escapar(&fav.data);
            let descricao = escapar(&fav.descricao);
            let grupo = escapar(&fav.grupo);
            let editar = escapar(&url_acao(
                ALTERAR,
                &format!(
                    "acao_origem={LISTAR}&acao_retorno={LISTAR}&id_protocolo_modelo={}&",
                    fav.id
                ),
            ));
            write!(
                html,
                "<tr><td><input class='infraCheckbox' type='checkbox' value='{id}'></td>\
                 <td data-label='Protocolo'>{protocolo}</td>\
                 <td data-label='Tipo'>{tipo}</td>\
                 <td data-label='Usuário'>{usuario}</td>\
                 <td data-label='Data'>{data}</td>\
                 <td data-label='Descrição'>{descricao}</td>\
                 <td data-label='Grupo'>{grupo}</td>\
                 <td data-label='Ações'><a href='{editar}'>Alterar</a>\
                 <a href='#ID-{id}' onclick=\"acaoExcluir('{id}','{protocolo}');\">Excluir</a></td></tr>"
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
         document.getElementById('frmProtocoloModeloLista').action='{excluir_action}';\
         document.getElementById('frmProtocoloModeloLista').submit();}}</script>"
    )
    .expect("formatação String");
    if indice > 0 {
        html.push_str(r#"<a id='lnkInfraPaginaAnteriorSuperior' onclick="infraAcaoPaginar('-',0,'Infra', null);">Anterior</a>"#);
    }
    if fim < total {
        html.push_str(r#"<a id='lnkInfraProximaPaginaSuperior' onclick="infraAcaoPaginar('+',0,'Infra', null);">Próxima</a>"#);
    }
    html.push_str("</form></body></html>");
    html
}
