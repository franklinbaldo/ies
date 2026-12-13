//! Lista e cadastro de grupos de blocos na unidade ativa da bancada.
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::protocolo_sintetico::INFRA_HASH;
use crate::{Estado, Resposta, escapar};
use iesei::grupos_bloco::{self, Escopo, Grupo};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::fmt::Write as _;

pub(crate) const LISTA: &str = "grupo_bloco_listar";
pub(crate) const CADASTRO: &str = "grupo_bloco_cadastrar";
pub(crate) const ALTERAR: &str = "grupo_bloco_alterar";
pub(crate) const EXCLUIR: &str = "grupo_bloco_excluir";
const BLOCOS: &str = "bloco_assinatura_listar";
const ORIGEM: &str = "https://sei.test/sei";
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";

fn unidade(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<Option<String>, Estado> {
    iesei::banco_cassettes::ler(banco, instalacao, cenario)
        .map(|c| c.map(|controle| controle.unidade.as_str().to_owned()))
        .map_err(|_| Estado::DadosInsuficientes)
}

pub(crate) fn oferecido(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<bool, Estado> {
    let Some(unidade) = unidade(banco, instalacao, cenario)? else {
        return Ok(false);
    };
    grupos_bloco::catalogo_existe(
        banco,
        Escopo {
            instalacao,
            cenario,
            unidade: &unidade,
        },
    )
    .map_err(|_| Estado::DadosInsuficientes)
}

fn url(acao: &str, origem: &str, campos: &str) -> String {
    format!(
        "controlador.php?acao={acao}&acao_origem={origem}{campos}&infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}"
    )
}

pub(crate) fn botao_lista() -> String {
    let destino = escapar(&url(LISTA, BLOCOS, &format!("&acao_retorno={BLOCOS}")));
    format!(
        r#"<button type="button" id="btnGrupoBlocoListar" onclick="location.href='{destino}'">Grupos de Blocos</button>"#
    )
}

fn pagina_lista(unidade: &str, grupos: &[Grupo], indice: usize) -> Resposta {
    let novo = escapar(&url(CADASTRO, LISTA, &format!("&acao_retorno={LISTA}")));
    let action_lista = escapar(&url(LISTA, BLOCOS, &format!("&acao_retorno={BLOCOS}")));
    let unidade = escapar(unidade);
    let total = grupos.len();
    let mut pagina = format!(
        r#"<html><body><a id="lnkInfraUnidade">{unidade}</a>
        <form id="frmGrupoBlocoLista" method="post" action="{action_lista}">
        <button type="button" id="btnNovo" onclick="location.href='{novo}'">Novo</button>"#
    );
    if grupos.is_empty() {
        pagina.push_str(
            "<div id='divInfraAreaTabela'></div>\
            <input type='hidden' name='hdnInfraTipoPagina' value='1'>\
            <input type='hidden' name='hdnInfraNroItens' value='0'>\
            <input type='hidden' name='hdnInfraItens' value=''>\
            <input type='hidden' name='hdnInfraItensSelecionados' value=''>\
            <input type='hidden' name='hdnInfraItemId' value=''></form></body></html>",
        );
        return Resposta::html(pagina);
    }
    let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
    let tamanho = fim - inicio;
    let legenda = crate::infra_paginacao::legenda("Lista de Grupos de Blocos", total, inicio, fim);
    write!(
        pagina,
        "<table><caption>{legenda}</caption>\
        <tr><th></th><th>Nome</th><th>Ações</th></tr>"
    )
    .expect("escrever em String");
    for grupo in &grupos[inicio..fim] {
        let destino = escapar(&url(
            ALTERAR,
            LISTA,
            &format!("&acao_retorno={LISTA}&id_grupo_bloco={}", grupo.id),
        ));
        write!(pagina, r##"<tr><td><input type="checkbox" value="{id}"></td><td data-label="Nome"><a name="ID-{id}"></a>{nome}</td>
          <td><a href="{destino}" title="Alterar Grupo de Blocos">Alterar Grupo de Blocos</a>
          <a href="#ID-{id}" onclick="acaoExcluir('{id}','Grupo de Blocos');">Excluir</a></td></tr>"##,
             id = escapar(&grupo.id), nome = escapar(&grupo.nome)).expect("escrever em String");
    }
    let ids = ids_da_lista(&grupos[inicio..fim]);
    let excluir = url(EXCLUIR, LISTA, "");
    write!(
        pagina,
        r#"</table>
        <input type="hidden" name="hdnInfraTipoPagina" value="1">
        <input type="hidden" name="hdnInfraNroItens" value="{tamanho}">
        <input type="hidden" id="hdnInfraItemId" name="hdnInfraItemId" value="">
        <input type="hidden" name="hdnInfraItens" value="{ids}">
        <input type="hidden" name="hdnInfraItensHash" value="{INFRA_HASH}">
        <input type="hidden" name="hdnInfraItensSelecionados" value="">
        <input type="hidden" name="hdnInfraSelecoes" value="Infra">
        <input type="hidden" name="hdnInfraCampoOrd" value="Nome">
        <input type="hidden" name="hdnInfraTipoOrd" value="ASC">"#
    )
    .expect("escrever em String");
    crate::infra_paginacao::controles(&mut pagina, total, indice);
    write!(
        pagina,
        r#"</form>
        <script>function acaoExcluir(id,desc){{
            if (confirm(desc)){{
                document.getElementById('hdnInfraItemId').value=id;
                document.getElementById('frmGrupoBlocoLista').action='{excluir}';
                document.getElementById('frmGrupoBlocoLista').submit();
            }}
        }}</script></body></html>"#
    )
    .expect("escrever em String");
    Resposta::html(pagina)
}

fn ids_da_lista(grupos: &[Grupo]) -> String {
    grupos
        .iter()
        .map(|g| g.id.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn pagina_cadastro(unidade: &str, grupo: Option<&Grupo>) -> Resposta {
    let unidade = escapar(unidade);
    let (acao, titulo, botao) = if grupo.is_some() {
        (ALTERAR, "Alterar Grupo de Blocos", "sbmAlterarGrupoBloco")
    } else {
        (CADASTRO, "Novo Grupo de Blocos", "sbmCadastrarGrupoBloco")
    };
    let action = escapar(&url(acao, acao, ""));
    let nome = escapar(grupo.map_or("", |grupo| &grupo.nome));
    let id = escapar(grupo.map_or("", |grupo| &grupo.id));
    Resposta::html(format!(
        r#"<html><body><a id="lnkInfraUnidade">{unidade}</a>
        <div id="divInfraBarraLocalizacao">{titulo}</div>
        <form id="frmGrupoBlocoCadastro" method="post" action="{action}">
        <input type="hidden" name="hdnInfraTipoPagina" value="1">
        <button type="submit" name="{botao}" value="Salvar">Salvar</button>
        <label for="txtNome">Nome</label><input type="text" id="txtNome" name="txtNome" value="{nome}" maxlength="100">
        <input type="hidden" name="hdnIdGrupoBloco" value="{id}"></form></body></html>"#
    ))
}

enum Operacao<'a> {
    Lista(Option<&'a str>),
    Formulario(Option<&'a str>),
    Criar,
    Alterar,
    Excluir,
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn operacao<'a>(metodo: &str, alvo: &'a str) -> Option<Operacao<'a>> {
    let (_, q) = alvo.split_once('?')?;
    let pares = pares(q)?;
    let campo = |chave| campo_unico(&pares, chave);
    if campo("infra_sistema") != Some(SISTEMA)
        || campo("infra_unidade_atual") != Some(UNIDADE)
        || campo("infra_hash") != Some(INFRA_HASH)
    {
        return None;
    }
    match (metodo, campo("acao")?, campo("acao_origem")?, pares.len()) {
        ("GET" | "POST", LISTA, BLOCOS, 6) if campo("acao_retorno") == Some(BLOCOS) => {
            Some(Operacao::Lista(None))
        }
        ("GET", LISTA, CADASTRO, 6) => {
            let id = campo("id_grupo_bloco").filter(|v| decimal(v))?;
            Some(Operacao::Lista(Some(id)))
        }
        ("GET", LISTA, ALTERAR | EXCLUIR, 5) => Some(Operacao::Lista(None)),
        ("GET", CADASTRO, LISTA, 6) if campo("acao_retorno") == Some(LISTA) => {
            Some(Operacao::Formulario(None))
        }
        ("GET", ALTERAR, LISTA, 7) if campo("acao_retorno") == Some(LISTA) => {
            let id = campo("id_grupo_bloco").filter(|v| decimal(v))?;
            Some(Operacao::Formulario(Some(id)))
        }
        ("POST", CADASTRO, CADASTRO, 5) => Some(Operacao::Criar),
        ("POST", ALTERAR, ALTERAR, 5) => Some(Operacao::Alterar),
        ("POST", EXCLUIR, LISTA, 5) => Some(Operacao::Excluir),
        _ => None,
    }
}

fn dados(corpo: &str, alterar: bool) -> Option<(&str, String)> {
    let campos = pares(corpo)?;
    let campo = |chave| campo_unico(&campos, chave);
    let id = campo("hdnIdGrupoBloco")?;
    let botao = if alterar {
        "sbmAlterarGrupoBloco"
    } else {
        "sbmCadastrarGrupoBloco"
    };
    if campos.len() != 4
        || campo("hdnInfraTipoPagina") != Some("1")
        || campo(botao) != Some("Salvar")
        || if alterar {
            !decimal(id)
        } else {
            !id.is_empty()
        }
    {
        return None;
    }
    let nome = decodificar_formulario(campo("txtNome")?)?;
    grupos_bloco::nome_valido(&nome).then_some((id, nome))
}

fn id_de_exclusao<'a>(corpo: &'a str, grupos: &[Grupo]) -> Option<&'a str> {
    let campos = pares(corpo)?;
    let campo = |chave| campo_unico(&campos, chave);
    let id = campo("hdnInfraItemId").filter(|v| decimal(v))?;
    let pagina_grupos = if grupos.len() <= crate::infra_paginacao::TAMANHO_PAGINA {
        if campos.len() != 9 {
            return None;
        }
        grupos
    } else {
        if campos.len() != 10 {
            return None;
        }
        let indice = campo("hdnInfraPaginaAtual")?.parse::<usize>().ok()?;
        let (inicio, fim) = crate::infra_paginacao::intervalo(grupos.len(), indice);
        &grupos[inicio..fim]
    };
    let n = pagina_grupos.len().to_string();
    let ids = decodificar_formulario(campo("hdnInfraItens")?)?;
    (campo("hdnInfraTipoPagina") == Some("1")
        && campo("hdnInfraNroItens") == Some(n.as_str())
        && campo("hdnInfraItensHash") == Some(INFRA_HASH)
        && campo("hdnInfraItensSelecionados") == Some("")
        && campo("hdnInfraSelecoes") == Some("Infra")
        && campo("hdnInfraCampoOrd") == Some("Nome")
        && campo("hdnInfraTipoOrd") == Some("ASC")
        && ids == ids_da_lista(pagina_grupos))
    .then_some(id)
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if instalacao.url_base() != ORIGEM {
        return Resposta::nova(Estado::AcessoNegado);
    }
    if metodo != "GET"
        && (metodo != "POST"
            || !matches!(
                crate::parametro_unico(alvo, "acao"),
                Some(LISTA | CADASTRO | ALTERAR | EXCLUIR)
            ))
    {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(operacao) = operacao(metodo, alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let falha = Estado::DadosInsuficientes;
    let comportamento = if matches!(
        operacao,
        Operacao::Criar | Operacao::Alterar | Operacao::Excluir
    ) {
        TransactionBehavior::Immediate
    } else {
        TransactionBehavior::Deferred
    };
    let Ok(tx) = Transaction::new_unchecked(banco, comportamento) else {
        return Resposta::nova(falha);
    };
    let Ok(Some(unidade)) = unidade(&tx, instalacao, cenario) else {
        return Resposta::nova(falha);
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        unidade: &unidade,
    };
    if !matches!(grupos_bloco::catalogo_existe(&tx, escopo), Ok(true)) {
        return Resposta::nova(falha);
    }
    let resposta = match operacao {
        Operacao::Lista(id) => {
            let Ok(Some(grupos)) = grupos_bloco::listar(&tx, escopo) else {
                return Resposta::nova(falha);
            };
            if id.is_some_and(|id| !grupos.iter().any(|g| g.id == id)) {
                return Resposta::nova(Estado::NaoEncontrado);
            }
            match crate::infra_paginacao::pagina_do_pedido(metodo, corpo, grupos.len()) {
                Some(indice) => pagina_lista(&unidade, &grupos, indice),
                None => return Resposta::nova(Estado::RequisicaoInvalida),
            }
        }
        Operacao::Formulario(None) => pagina_cadastro(&unidade, None),
        Operacao::Formulario(Some(id)) => {
            let Ok(Some(grupos)) = grupos_bloco::listar(&tx, escopo) else {
                return Resposta::nova(falha);
            };
            let Some(grupo) = grupos.iter().find(|grupo| grupo.id == id) else {
                return Resposta::nova(Estado::NaoEncontrado);
            };
            pagina_cadastro(&unidade, Some(grupo))
        }
        Operacao::Criar => {
            let Some((_, nome)) = dados(corpo, false) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Ok(id) = grupos_bloco::criar_na_transacao(&tx, escopo, &nome) else {
                return Resposta::nova(falha);
            };
            let destino = url(LISTA, CADASTRO, &format!("&id_grupo_bloco={id}"));
            Resposta::redirecionar(format!("{destino}#ID-{id}"))
        }
        Operacao::Alterar => {
            let Some((id, nome)) = dados(corpo, true) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match grupos_bloco::alterar_na_transacao(&tx, escopo, id, &nome) {
                Ok(true) => {
                    let destino = url(LISTA, ALTERAR, "");
                    Resposta::redirecionar(format!("{destino}#ID-{id}"))
                }
                Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
                Err(_) => return Resposta::nova(falha),
            }
        }
        Operacao::Excluir => {
            let Ok(Some(grupos)) = grupos_bloco::listar(&tx, escopo) else {
                return Resposta::nova(falha);
            };
            let Some(id) = id_de_exclusao(corpo, &grupos) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match grupos_bloco::excluir_na_transacao(&tx, escopo, id) {
                Ok(true) => Resposta::redirecionar(url(LISTA, EXCLUIR, "")),
                Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
                Err(_) => return Resposta::nova(falha),
            }
        }
    };
    if tx.commit().is_err() {
        return Resposta::nova(falha);
    }
    resposta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusao_exige_catalogo_atual_e_selecao_singular() {
        let grupos = [Grupo {
            id: "007".into(),
            nome: "Grupo".into(),
        }];
        let corpo = format!(
            "hdnInfraTipoPagina=1&hdnInfraNroItens=1&hdnInfraItemId=007&hdnInfraItens=007&hdnInfraItensHash={INFRA_HASH}&hdnInfraItensSelecionados=&hdnInfraSelecoes=Infra&hdnInfraCampoOrd=Nome&hdnInfraTipoOrd=ASC"
        );
        assert_eq!(id_de_exclusao(&corpo, &grupos), Some("007"));
        assert_eq!(id_de_exclusao(&corpo, &[]), None);
        let multipla = corpo.replace(
            "hdnInfraItensSelecionados=",
            "hdnInfraItensSelecionados=007",
        );
        assert_eq!(id_de_exclusao(&multipla, &grupos), None);
    }
}
