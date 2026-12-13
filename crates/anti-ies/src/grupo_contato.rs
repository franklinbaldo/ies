//! Catálogo sintético de grupos de contatos da unidade ativa.
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::grupo_contato::{self, Escopo, Grupo, Linha};
use iesei::{banco_cassettes, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::fmt::Write as _;

mod cadastro;

pub(crate) const LISTAR: &str = "grupo_contato_listar";
pub(crate) const EXCLUIR: &str = "grupo_contato_excluir";
pub(crate) const CONSULTAR: &str = "grupo_contato_consultar";
pub(crate) const CADASTRAR: &str = "grupo_contato_cadastrar";
pub(crate) const ALTERAR: &str = "grupo_contato_alterar";
const ORIGEM: &str = "https://sei.test/sei";
const SISTEMA: &str = "100000100";
const UNIDADE: &str = "110000001";

fn url(acao: &str, contexto: &str) -> String {
    format!(
        "controlador.php?acao={acao}&{contexto}infra_sistema={SISTEMA}&infra_unidade_atual={UNIDADE}&infra_hash={INFRA_HASH}"
    )
}

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    let controle = banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    Some(controle.unidade.as_str().to_owned())
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && instalacao.url_base() == ORIGEM
        && let Some(unidade) = unidade(banco, instalacao, cenario)
        && grupo_contato::oferecido(
            banco,
            Escopo {
                instalacao,
                cenario,
                unidade: &unidade,
            },
        )
        .unwrap_or(false)
    {
        let destino = escapar(&url(LISTAR, ""));
        let link = format!("<a href='{destino}'>Grupos de Contatos</a></body>");
        resposta.corpo = resposta.corpo.replacen("</body>", &link, 1);
    }
    resposta
}

fn lista(unidade: &str, grupos: &[Linha], indice: usize) -> Resposta {
    let unidade = escapar(unidade);
    let origem_lista = format!("acao_origem={LISTAR}&");
    let voltar = format!("{origem_lista}acao_retorno={LISTAR}&");
    let novo = escapar(&url(CADASTRAR, &voltar));
    let fechar = escapar(&url("principal", &origem_lista));
    let listar = escapar(&url(LISTAR, &origem_lista));
    let excluir = url(EXCLUIR, &origem_lista);
    let mut html = format!(
        r#"<html><body><a id="lnkInfraUnidade">{unidade}</a>
        <div id="divInfraBarraLocalizacao">Grupos de Contatos</div>
        <form id="frmGrupoContatoLista" method="post" action="{listar}">
        <input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="1">
        <div id="divInfraBarraComandosSuperior">
        <button type="button" id="btnNovo" value="Novo" onclick="location.href='{novo}'">Novo</button>
        <button type="button" id="btnFechar" value="Fechar" onclick="location.href='{fechar}'">Fechar</button>
        </div><div id="divInfraAreaTabela">"#
    );
    let total = grupos.len();
    if total != 0 {
        let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
        let tamanho = fim - inicio;
        let legenda =
            crate::infra_paginacao::legenda("Lista de Grupos de Contatos.", total, inicio, fim);
        write!(
            html,
            r#"<table summary="Tabela de Grupos de Contatos.">
            <caption>{legenda}</caption>
            <tr><th></th><th>Nome</th><th>Ações</th></tr>"#
        )
        .expect("String");
        for grupo in &grupos[inicio..fim] {
            let id = escapar(&grupo.id);
            let nome = escapar(&grupo.nome);
            let consulta = escapar(&url(CONSULTAR, &format!("{voltar}id_grupo_contato={id}&")));
            let editar = escapar(&url(ALTERAR, &format!("{voltar}id_grupo_contato={id}&")));
            write!(html, r##"<tr><td><input type="checkbox" value="{id}"></td><td>{nome}</td>
                <td><a href="{consulta}">Consultar</a>
                <a href="{editar}">Alterar</a>
                <a href="#ID-{id}" onclick="acaoExcluir('{id}','Grupo de Contatos');">Excluir</a></td></tr>"##)
                .expect("String");
        }
        let ids = ids(&grupos[inicio..fim]);
        write!(html, r#"</table></div>
            <input type="hidden" id="hdnInfraNroItens" name="hdnInfraNroItens" value="{tamanho}">
            <input type="hidden" id="hdnInfraItemId" name="hdnInfraItemId" value="">
            <input type="hidden" id="hdnInfraItens" name="hdnInfraItens" value="{ids}">
            <input type="hidden" id="hdnInfraItensHash" name="hdnInfraItensHash" value="{INFRA_HASH}">
            <input type="hidden" id="hdnInfraItensSelecionados" name="hdnInfraItensSelecionados" value="">"#)
            .expect("String");
        crate::infra_paginacao::controles(&mut html, total, indice);
    } else {
        html.push_str("</div>");
    }
    write!(
        html,
        r#"<input type="hidden" id="hdnInfraSelecoes" name="hdnInfraSelecoes" value="Infra">
        </form>
        <script>function acaoExcluir(id,desc){{
            if(confirm(desc)){{
                document.getElementById('hdnInfraItemId').value=id;
                document.getElementById('frmGrupoContatoLista').action='{excluir}';
                document.getElementById('frmGrupoContatoLista').submit();
            }}
        }}</script></body></html>"#
    )
    .expect("String");
    Resposta::html(html)
}

fn detalhe(unidade: &str, grupo: &Grupo) -> Resposta {
    let unidade = escapar(unidade);
    let id = escapar(&grupo.id);
    let nome = escapar(&grupo.nome);
    let descricao = escapar(&grupo.descricao);
    let mut html = format!(
        r#"<html><body><a id="lnkInfraUnidade">{unidade}</a>
        <div id="divInfraBarraLocalizacao">Consultar Grupo de Contatos</div>
        <form id="frmGrupoContatoCadastro">
        <input type="hidden" name="hdnIdGrupoContato" value="{id}">
        <input type="text" name="txtNome" value="{nome}" readonly>
        <textarea name="txaDescricao" readonly>{descricao}</textarea>
        <select name="selContatos" multiple>"#
    );
    for membro in &grupo.membros {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(&membro.id),
            escapar(&membro.nome)
        )
        .expect("String");
    }
    html.push_str("</select></form></body></html>");
    Resposta::html(html)
}

fn decimal(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

fn ids(linhas: &[Linha]) -> String {
    linhas
        .iter()
        .map(|g| g.id.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

enum Operacao<'a> {
    Listar,
    Consultar(&'a str),
    Excluir,
    FormularioNovo,
    FormularioAlteracao(&'a str),
    Criar,
    Alterar,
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
    match (metodo, campo("acao")?, campo("acao_origem"), pares.len()) {
        ("GET", LISTAR, None, 4)
        | ("GET", LISTAR, Some(EXCLUIR | LISTAR | ALTERAR), 5)
        | ("POST", LISTAR, Some(LISTAR), 5) => Some(Operacao::Listar),
        ("GET", CONSULTAR, Some(LISTAR), 7) if campo("acao_retorno") == Some(LISTAR) => Some(
            Operacao::Consultar(campo("id_grupo_contato").filter(|id| decimal(id))?),
        ),
        ("GET", ALTERAR, Some(LISTAR), 7) if campo("acao_retorno") == Some(LISTAR) => Some(
            Operacao::FormularioAlteracao(campo("id_grupo_contato").filter(|id| decimal(id))?),
        ),
        ("POST", EXCLUIR, Some(LISTAR), 5) => Some(Operacao::Excluir),
        ("GET", CADASTRAR, Some(LISTAR), 6) if campo("acao_retorno") == Some(LISTAR) => {
            Some(Operacao::FormularioNovo)
        }
        ("GET", LISTAR, Some(CADASTRAR), 6) if campo("id_grupo_contato").is_some_and(decimal) => {
            Some(Operacao::Listar)
        }
        ("POST", CADASTRAR, Some(CADASTRAR), 5) => Some(Operacao::Criar),
        ("POST", ALTERAR, Some(ALTERAR), 5) => Some(Operacao::Alterar),
        _ => None,
    }
}

fn selecao<'a>(corpo: &'a str, grupos: &[Linha]) -> Option<&'a str> {
    let pares = pares(corpo)?;
    let campo = |chave| campo_unico(&pares, chave);
    let id = campo("hdnInfraItemId").filter(|id| decimal(id))?;
    let total = grupos.len();
    let pagina_grupos = if total <= crate::infra_paginacao::TAMANHO_PAGINA {
        if pares.len() != 7 {
            return None;
        }
        grupos
    } else {
        if pares.len() != 8 {
            return None;
        }
        let indice = campo("hdnInfraPaginaAtual")?.parse::<usize>().ok()?;
        let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
        &grupos[inicio..fim]
    };
    let n = pagina_grupos.len().to_string();
    (campo("hdnInfraTipoPagina") == Some("1")
        && campo("hdnInfraNroItens") == Some(n.as_str())
        && decodificar_formulario(campo("hdnInfraItens")?)? == ids(pagina_grupos)
        && campo("hdnInfraItensHash") == Some(INFRA_HASH)
        && campo("hdnInfraItensSelecionados") == Some("")
        && campo("hdnInfraSelecoes") == Some("Infra"))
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
    let Some(operacao) = operacao(metodo, alvo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let falha = Estado::DadosInsuficientes;
    let comportamento = if matches!(
        operacao,
        Operacao::Excluir | Operacao::Criar | Operacao::Alterar
    ) {
        TransactionBehavior::Immediate
    } else {
        TransactionBehavior::Deferred
    };
    let Ok(tx) = Transaction::new_unchecked(banco, comportamento) else {
        return Resposta::nova(falha);
    };
    let Some(unidade) = unidade(&tx, instalacao, cenario) else {
        return Resposta::nova(falha);
    };
    let contexto = Escopo {
        instalacao,
        cenario,
        unidade: &unidade,
    };
    let Ok(Some(grupos)) = grupo_contato::listar(&tx, contexto) else {
        return Resposta::nova(falha);
    };
    let resposta = match operacao {
        Operacao::Listar => {
            match crate::infra_paginacao::pagina_do_pedido(metodo, corpo, grupos.len()) {
                Some(indice) => lista(&unidade, &grupos, indice),
                None => return Resposta::nova(Estado::RequisicaoInvalida),
            }
        }
        Operacao::FormularioNovo => cadastro::pagina(&unidade, None),
        Operacao::FormularioAlteracao(id) => match grupo_contato::obter(&tx, contexto, id) {
            Ok(Some(grupo)) => cadastro::pagina(&unidade, Some(&grupo)),
            Ok(None) => Resposta::nova(Estado::NaoEncontrado),
            Err(_) => Resposta::nova(falha),
        },
        Operacao::Criar => match cadastro::criar(&tx, contexto, corpo) {
            Ok(resposta) => resposta,
            Err(estado) => return Resposta::nova(estado),
        },
        Operacao::Alterar => match cadastro::alterar(&tx, contexto, corpo) {
            Ok(resposta) => resposta,
            Err(estado) => return Resposta::nova(estado),
        },
        Operacao::Consultar(id) => match grupo_contato::obter(&tx, contexto, id) {
            Ok(Some(grupo)) => detalhe(&unidade, &grupo),
            Ok(None) => Resposta::nova(Estado::NaoEncontrado),
            Err(_) => Resposta::nova(falha),
        },
        Operacao::Excluir => {
            let Some(id) = selecao(corpo, &grupos) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match grupo_contato::excluir(&tx, contexto, id) {
                Ok(true) => Resposta::redirecionar(url(LISTAR, &format!("acao_origem={EXCLUIR}&"))),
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
