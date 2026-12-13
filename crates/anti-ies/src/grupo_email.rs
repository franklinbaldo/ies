//! Catálogo e cadastro sintético de grupos de e-mail.
use crate::{
    Estado, Resposta, eh_controlador_sei, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH,
};
use iesei::{banco_cassettes, instalacao::Instalacao};
use rusqlite::Connection;
use std::fmt::Write as _;

mod estado;
use estado::{Escopo, Grupo, Membro};

const LISTAR: &str = "grupo_email_listar";
const ALTERAR: &str = "grupo_email_alterar";
const CADASTRAR: &str = "grupo_email_cadastrar";
const EXCLUIR: &str = "grupo_email_excluir";
const CONSULTAR: &str = "grupo_email_consultar";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";

fn url(acao: &str, contexto: &str) -> String {
    format!("controlador.php?acao={acao}&{contexto}{CONTEXTO}&infra_hash={INFRA_HASH}")
}

fn html(corpo: String) -> Resposta {
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/html; charset=UTF-8",
        corpo,
        localizacao: None,
        corpo_binario: None,
    }
}

fn unidade(banco: &Connection, instalacao: &Instalacao, cenario: &str) -> Option<String> {
    let controle = banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    let unidade = controle.unidade.as_str();
    let escopo = Escopo {
        origem: &instalacao.url_base(),
        cenario,
        unidade,
    };
    estado::oferecido(banco, &escopo)
        .ok()?
        .then(|| unidade.to_owned())
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok && unidade(banco, instalacao, cenario).is_some() {
        let link = format!(
            "<a href='{}'>Grupos de E-mail</a></body>",
            escapar(&url(LISTAR, ""))
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &link, 1);
    }
    resposta
}

const TAMANHO_PAGINA: usize = 50;

fn lista(unidade: &str, grupos: &[Grupo], indice: usize) -> Resposta {
    if indice >= grupos.len().div_ceil(TAMANHO_PAGINA).max(1) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let novo = escapar(&url(
        CADASTRAR,
        &format!("acao_origem={LISTAR}&acao_retorno={LISTAR}&"),
    ));
    let listar = escapar(&url(LISTAR, ""));
    let excluir = url(EXCLUIR, &format!("acao_origem={LISTAR}&"));
    let mut corpo = format!(
        r#"<html><head><script>
        function acaoExcluir(id,desc){{
          if(confirm(desc)){{
            document.getElementById('hdnInfraItemId').value=id;
            document.getElementById('frmGrupoEmailLista').action='{excluir}';
            document.getElementById('frmGrupoEmailLista').submit();
          }}
        }}
        </script></head><body><a id='lnkInfraUnidade'>{}</a>
        <button type='button' id='btnNovo' onclick="location.href='{novo}'">Novo</button>
        <form id='frmGrupoEmailLista' method='post' action='{listar}'>"#,
        escapar(unidade)
    );
    let n = grupos.len();
    let inicio = indice * TAMANHO_PAGINA;
    let fim = (inicio + TAMANHO_PAGINA).min(n);
    if n == 0 {
        corpo.push_str("<div id='divInfraAreaTabela'>Nenhum registro encontrado.</div>");
    } else {
        let legenda = match n {
            1 => "1 registro".to_owned(),
            2..=TAMANHO_PAGINA => format!("{n} registros"),
            _ => format!("{n} registros - {} a {fim}", inicio + 1),
        };
        write!(
            corpo,
            "<table summary='Tabela de Grupos de E-mail.'>
            <caption>Lista de Grupos de E-mail. ({legenda}):</caption>
            <tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>"
        )
        .expect("String");
        for grupo in &grupos[inicio..fim] {
            let href = escapar(&url(
                CONSULTAR,
                &format!(
                    "acao_origem={LISTAR}&acao_retorno={LISTAR}&id_grupo_email={}&",
                    grupo.id
                ),
            ));
            let alterar = escapar(&url(
                ALTERAR,
                &format!(
                    "acao_origem={LISTAR}&acao_retorno={LISTAR}&id_grupo_email={}&",
                    grupo.id
                ),
            ));
            let id = escapar(&grupo.id);
            let remover = if !grupo.id.is_empty() && grupo.id.bytes().all(|b| b.is_ascii_digit()) {
                format!(
                    r##"<a href="#ID-{id}" onclick="acaoExcluir('{id}','Grupo sintético');">Excluir</a>"##
                )
            } else {
                String::new()
            };
            write!(
                corpo,
                "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td>{}</td>
                <td><a href='{href}'>Consultar</a><a href='{alterar}'>Alterar</a>{remover}</td></tr>",
                grupo.id,
                escapar(&grupo.nome),
                escapar(&grupo.descricao)
            )
            .expect("String");
        }
        corpo.push_str("</table>");
    }
    write!(
        corpo,
        "<input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>
        <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>
        <input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value=''>
        <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>"
    )
    .expect("String");
    if indice > 0 {
        corpo.push_str(r#"<a id='lnkInfraPaginaAnteriorSuperior' onclick="infraAcaoPaginar('-',0,'Infra', null);">Anterior</a>"#);
    }
    if fim < n {
        corpo.push_str(r#"<a id='lnkInfraProximaPaginaSuperior' onclick="infraAcaoPaginar('+',0,'Infra', null);">Próxima</a>"#);
    }
    corpo.push_str("</form></body></html>");
    html(corpo)
}

fn formulario(unidade: &str, acao: &str, grupo: Option<(&Grupo, &[Membro])>) -> Resposta {
    let (titulo, botao) = match acao {
        ALTERAR => ("Alterar Grupo de E-mail", "sbmAlterarGrupoEmail"),
        CADASTRAR => ("Novo Grupo de E-mail", "sbmCadastrarGrupoEmail"),
        _ => ("Consultar Grupo de E-mail", ""),
    };
    let (id, nome, descricao, membros) =
        grupo.map_or(("", "", "", String::new()), |(g, membros)| {
            let valores = membros
                .iter()
                .enumerate()
                .map(|(i, m)| format!("{}±{}±{}", i + 1, m.email, m.descricao))
                .collect::<Vec<_>>()
                .join("¥");
            (
                g.id.as_str(),
                g.nome.as_str(),
                g.descricao.as_str(),
                valores,
            )
        });
    let action = escapar(&url(acao, &format!("acao_origem={acao}&")));
    html(format!(
        r#"<html><head><script>
        function inicializar(){{
            var objTabelaEnderecosEletronicos = new infraTabelaDinamica('tblEnderecosEletronicos','hdnEnderecosEletronicos', true, true);
        }}
        function transportarEmail(){{
            var id = 'NOVO' + (new Date()).getTime();
            objTabelaEnderecosEletronicos.adicionar([id, email, descricaoEmail]);
        }}
        </script></head><body><a id='lnkInfraUnidade'>{}</a>
        <div id='divInfraBarraLocalizacao'>{titulo}</div>
        <form id='frmGrupoCadastro' method='post' onsubmit='return OnSubmitForm();' action='{action}'>
        <input type='hidden' name='hdnInfraTipoPagina' value='1'>
        <button type='submit' name='{botao}' value='Salvar'>Salvar</button>
        <input type='text' name='txtNome' maxlength='50' value='{}'>
        <textarea name='txaDescricao' onkeypress='return infraLimitarTexto(this,event,300);'>{}</textarea>
        <input type='text' name='txtEmail' maxlength='50' value=''>
        <input type='text' name='txtDescricaoEmail' maxlength='50' value=''>
        <input type='hidden' name='hdnIdGrupoEmail' value='{id}'>
        <input type='hidden' name='hdnIdEmail' value=''>
        <input type='hidden' name='hdnEnderecosEletronicos' value='{}'>
        </form></body></html>"#,
        escapar(unidade),
        escapar(nome),
        escapar(descricao),
        escapar(&membros)
    ))
}

fn corpo_do_cadastro(corpo: &str, acao: &str) -> Option<(String, String, String, Vec<Membro>)> {
    use crate::processo_envio::decodificar_formulario;
    let mut campos = std::collections::BTreeMap::new();
    for par in corpo.split('&') {
        let (nome, valor) = par.split_once('=')?;
        if campos
            .insert(
                decodificar_formulario(nome)?,
                decodificar_formulario(valor)?,
            )
            .is_some()
        {
            return None;
        }
    }
    let id = campos.remove("hdnIdGrupoEmail")?;
    if (acao == CADASTRAR && !id.is_empty())
        || (acao == ALTERAR && (id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit())))
    {
        return None;
    }
    let botao = if acao == ALTERAR {
        "sbmAlterarGrupoEmail"
    } else {
        "sbmCadastrarGrupoEmail"
    };
    for (nome, esperado) in [
        ("hdnInfraTipoPagina", "1"),
        (botao, "Salvar"),
        ("txtEmail", ""),
        ("txtDescricaoEmail", ""),
        ("hdnIdEmail", ""),
    ] {
        if campos.remove(nome).as_deref() != Some(esperado) {
            return None;
        }
    }
    let nome = campos.remove("txtNome")?;
    let descricao = campos.remove("txaDescricao")?;
    let membros = campos.remove("hdnEnderecosEletronicos")?;
    if !campos.is_empty()
        || nome.trim().is_empty()
        || nome.encode_utf16().count() > 50
        || descricao.encode_utf16().count() > 300
    {
        return None;
    }
    let mut ids = std::collections::HashSet::new();
    let membros = membros
        .split('¥')
        .filter(|item| !item.is_empty())
        .map(|item| {
            let partes: Vec<_> = item.split('±').collect();
            let [id, email, descricao] = partes.as_slice() else {
                return None;
            };
            let numero = id.strip_prefix("NOVO")?;
            if !ids.insert(*id)
                || numero.is_empty()
                || !numero.bytes().all(|b| b.is_ascii_digit())
                || email.trim().is_empty()
                || email.encode_utf16().count() > 50
                || descricao.trim().is_empty()
                || descricao.encode_utf16().count() > 50
            {
                return None;
            }
            Some(Membro {
                email: (*email).into(),
                descricao: (*descricao).into(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((id, nome, descricao, membros))
}

fn alvo_da_exclusao(corpo: &str) -> Option<&str> {
    let campo = |nome| {
        let mut valores = corpo
            .split('&')
            .filter_map(|p| p.split_once('='))
            .filter(|(chave, _)| *chave == nome);
        let (_, valor) = valores.next()?;
        valores.next().is_none().then_some(valor)
    };
    if campo("hdnInfraItensSelecionados") != Some("") || campo("hdnInfraTipoPagina") != Some("1") {
        return None;
    }
    campo("hdnInfraItemId").filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn rotear(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<Resposta> {
    let acao = parametro_unico(alvo, "acao")?;
    if !eh_controlador_sei(alvo)
        || !matches!(acao, LISTAR | CADASTRAR | ALTERAR | EXCLUIR | CONSULTAR)
    {
        return None;
    }
    Some(responder(
        metodo, acao, alvo, corpo, banco, instalacao, cenario,
    ))
}

fn responder(
    metodo: &str,
    acao: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_unidade_atual") != Some("110000001")
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(unidade) = unidade(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let e = Escopo {
        origem: &instalacao.url_base(),
        cenario,
        unidade: &unidade,
    };
    let insuficiente = |_| Resposta::nova(Estado::DadosInsuficientes);
    match (metodo, acao) {
        ("GET", LISTAR) => {
            estado::listar(banco, &e).map_or_else(insuficiente, |g| lista(&unidade, &g, 0))
        }
        ("POST", LISTAR) => {
            let Some(campos) = crate::processo_envio::pares(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let Some(indice) = crate::processo_envio::campo_unico(&campos, "hdnInfraPaginaAtual")
                .and_then(|v| v.parse::<usize>().ok())
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            estado::listar(banco, &e).map_or_else(insuficiente, |g| lista(&unidade, &g, indice))
        }
        ("GET", CADASTRAR) => formulario(&unidade, CADASTRAR, None),
        ("POST", EXCLUIR) => {
            let Some(id) = alvo_da_exclusao(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            estado::excluir(banco, &e, id).map_or_else(insuficiente, |()| {
                Resposta::redirecionar(url(LISTAR, &format!("acao_origem={EXCLUIR}&")))
            })
        }
        ("POST", CADASTRAR | ALTERAR) => {
            let Some((id, nome, descricao, membros)) = corpo_do_cadastro(corpo, acao) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            estado::gravar(
                banco,
                &e,
                (acao == ALTERAR).then_some(id.as_str()),
                &nome,
                &descricao,
                &membros,
            )
            .map_or_else(insuficiente, |id| {
                Resposta::redirecionar(format!(
                    "{}#ID-{id}",
                    url(LISTAR, &format!("acao_origem={acao}&"))
                ))
            })
        }
        ("GET", CONSULTAR | ALTERAR) => {
            let Some(id) = parametro_unico(alvo, "id_grupo_email") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            estado::obter(banco, &e, id).map_or_else(insuficiente, |(g, membros)| {
                formulario(&unidade, acao, Some((&g, &membros)))
            })
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
