//! #880/R444, hipótese HTTP privada; não compilada nem conectada às rotas.
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico::INFRA_HASH};
use iesei::{
    cadastro_marcadores_sintetico::{self as cadastro, Escopo, Item},
    instalacao::Instalacao,
};
use rusqlite::Connection;
use std::fmt::Write as _;

mod catalogo_sn;

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    alvo: &str,
    b: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok || origem.url_base() != cadastro::ORIGEM {
        return resposta;
    }
    if let Ok(Some(controle)) = iesei::banco_cassettes::ler(b, origem, cenario) {
        let e = Escopo {
            origem: cadastro::ORIGEM,
            cenario,
            unidade: controle.unidade.as_str(),
        };
        if matches!(cadastro::listar(b, e), Ok(Some(_))) {
            let escopo = parametros_de_escopo(alvo).unwrap_or_default();
            let link = format!(
                "<a href='controlador.php?acao=marcador_listar{escopo}&amp;infra_hash={INFRA_HASH}'>Marcadores</a>"
            );
            resposta.corpo = resposta
                .corpo
                .replacen("</body>", &format!("{link}</body>"), 1);
        }
    }
    resposta
}

fn parametros_de_escopo(alvo: &str) -> Option<String> {
    let decimal = |nome| {
        parametro_unico(alvo, nome).filter(|valor| {
            !valor.is_empty()
                && valor.bytes().all(|byte| byte.is_ascii_digit())
                && valor.parse::<u64>().is_ok_and(|numero| numero > 0)
        })
    };
    Some(format!(
        "&amp;infra_sistema={}&amp;infra_unidade_atual={}",
        decimal("infra_sistema")?,
        decimal("infra_unidade_atual")?
    ))
}

#[cfg(test)]
mod tests {
    use super::parametros_de_escopo;

    #[test]
    fn menu_repete_apenas_escopo_unico_positivo_e_decimal() {
        assert_eq!(
            parametros_de_escopo(
                "controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001"
            ),
            Some("&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001".into())
        );
        for alvo in [
            "controlador.php?acao=x&infra_sistema=0&infra_unidade_atual=2",
            "controlador.php?acao=x&infra_sistema=1&infra_sistema=2&infra_unidade_atual=3",
            "controlador.php?acao=x&infra_sistema=1&infra_unidade_atual=x",
            "controlador.php?acao=x&infra_sistema=1",
        ] {
            assert_eq!(parametros_de_escopo(alvo), None);
        }
    }
}

fn chave(unidade: &str) -> String {
    let mut chave = String::new();
    for byte in unidade.bytes() {
        write!(chave, "{byte:02x}").expect("String");
    }
    chave
}

fn barra(unidade: &str) -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a>",
        escapar(unidade)
    )
}

fn lista(unidade: &str, itens: &[Item]) -> Resposta {
    let mut html = barra(unidade);
    let n = itens.len();
    let plural = if n == 1 { "registro" } else { "registros" };
    write!(html, "<button type='button' id='btnNovo' onclick=\"location.href='controlador.php?acao=marcador_cadastrar&amp;infra_hash={INFRA_HASH}';\">Novo</button><table summary='Tabela de Marcadores.'><caption>Lista de Marcadores ({n} {plural}):</caption><tr><th>ID</th><th>Nome</th><th>Ícone</th><th>Ações</th></tr>").expect("String");
    for item in itens {
        let id = item.id;
        let estado = if item.ativo {
            "Desativar Marcador"
        } else {
            "Reativar Marcador"
        };
        write!(html, "<tr><td>{id}</td><td>{}</td><td><img title='{}'></td><td><img title='{estado}'><a href='controlador.php?acao=marcador_alterar&amp;id_marcador={id}&amp;infra_hash={INFRA_HASH}'>Editar</a></td></tr>", escapar(&item.nome), escapar(&item.rotulo)).expect("String");
    }
    html.push_str("</table></body></html>");
    Resposta::html(html)
}

fn formulario(unidade: &str, cores: &[(String, String)], item: Option<&Item>) -> Resposta {
    let mut html = barra(unidade);
    let (acao, botao, nome, codigo, descricao) = item.map_or(
        ("marcador_cadastrar", "sbmCadastrarMarcador", "", "", ""),
        |m| {
            (
                "marcador_alterar",
                "sbmAlterarMarcador",
                m.nome.as_str(),
                m.codigo.as_str(),
                m.descricao.as_str(),
            )
        },
    );
    // Identifica a unidade servida na action sintética; não é hash de autenticação.
    let escopo = chave(unidade);
    let identidade = item.map_or_else(String::new, |m| format!("&amp;id_marcador={}", m.id));
    // LF inicial sentinela: parser HTML descarta o primeiro LF da textarea.
    write!(html,"<form id='frmMarcadorCadastro' method='post' action='controlador.php?acao={acao}{identidade}&amp;escopo_marcador={escopo}&amp;infra_hash={INFRA_HASH}'><button type='submit' name='{botao}' value='Salvar'>Salvar</button><select name='selStaIcone'>").expect("String");
    for (c, r) in cores {
        let selecionado = if c == codigo { " selected" } else { "" };
        write!(
            html,
            "<option value='{}'{selecionado}>{}</option>",
            escapar(c),
            escapar(r)
        )
        .expect("String");
    }
    write!(html,"</select><input type='hidden' name='hdnStaIcone' value='{}'><input name='txtNome' value='{}'><textarea name='txaDescricao'>\n{}</textarea>",escapar(codigo),escapar(nome),escapar(descricao)).expect("String");
    if item.is_some() {
        for (campo, valor) in [
            ("hdnNomeAnterior", nome),
            ("hdnIconeAnterior", codigo),
            ("hdnDescricaoAnterior", descricao),
        ] {
            write!(
                html,
                "<input type='hidden' name='{campo}' value='{}'>",
                escapar(valor)
            )
            .expect("String");
        }
    }
    html.push_str("</form>");
    if let Some(m) = item {
        let acao = if m.ativo {
            "marcador_desativar"
        } else {
            "marcador_reativar"
        };
        write!(html, "<form id='frmMarcadorEstado' method='post' action='controlador.php?acao={acao}&amp;id_marcador={}&amp;escopo_marcador={escopo}&amp;infra_hash={INFRA_HASH}'><input type='hidden' name='hdnInfraItemId' value='{}'><button type='submit' name='sbmEstado' value='Confirmar'>Confirmar</button></form>", m.id, m.id).expect("String");
    }
    if let Some(m) = item {
        let estado = if m.ativo { "1" } else { "0" };
        write!(html, "<form id='frmMarcadorExcluir' method='post' action='controlador.php?acao=marcador_excluir&amp;id_marcador={}&amp;escopo_marcador={escopo}&amp;infra_hash={INFRA_HASH}'><input type='hidden' name='hdnInfraItemId' value='{}'><input type='hidden' name='hdnNomeAnterior' value='{}'><input type='hidden' name='hdnEstadoAnterior' value='{estado}'><button type='submit' name='sbmExcluir' value='Confirmar'>Excluir</button></form>", m.id, m.id, escapar(&m.nome)).expect("String");
    }
    html.push_str("</body></html>");
    Resposta::html(html)
}

fn criar(b: &Connection, e: Escopo<'_>, alvo: &str, corpo: &str) -> Resposta {
    use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
    let escopo = chave(e.unidade);
    if parametro_unico(alvo, "escopo_marcador") != Some(escopo.as_str())
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Some(p) = pares(corpo).filter(|p| p.len() == 4) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let ler = |n| campo_unico(&p, n).and_then(decodificar_formulario);
    let (Some(nome), Some(cor), Some(desc), Some(botao)) = (
        ler("txtNome"),
        ler("hdnStaIcone"),
        ler("txaDescricao"),
        ler("sbmCadastrarMarcador"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if botao != "Salvar" {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    match cadastro::criar(b, e, &nome, &cor, &desc) {
        Ok(id) => Resposta::redirecionar(format!(
            "controlador.php?acao=marcador_alterar&id_marcador={id}&infra_hash={INFRA_HASH}"
        )),
        Err(cadastro::Erro::Invalido) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn alterar(b: &Connection, e: Escopo<'_>, alvo: &str, corpo: &str) -> Resposta {
    use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
    let invalida = || Resposta::nova(Estado::RequisicaoInvalida);
    let escopo = chave(e.unidade);
    if parametro_unico(alvo, "escopo_marcador") != Some(escopo.as_str())
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return invalida();
    }
    let Some(id) = parametro_unico(alvo, "id_marcador").and_then(|s| {
        let id = s.parse::<i64>().ok()?;
        (id > 0 && id.to_string() == s).then_some(id)
    }) else {
        return invalida();
    };
    let Some(p) = pares(corpo).filter(|p| p.len() == 7) else {
        return invalida();
    };
    let ler = |n| campo_unico(&p, n).and_then(decodificar_formulario);
    let (
        Some(nome),
        Some(cor),
        Some(desc),
        Some(botao),
        Some(ant_nome),
        Some(ant_cor),
        Some(ant_desc),
    ) = (
        ler("txtNome"),
        ler("hdnStaIcone"),
        ler("txaDescricao"),
        ler("sbmAlterarMarcador"),
        ler("hdnNomeAnterior"),
        ler("hdnIconeAnterior"),
        ler("hdnDescricaoAnterior"),
    )
    else {
        return invalida();
    };
    if botao != "Salvar" {
        return invalida();
    }
    let antes = cadastro::Campos {
        nome: &ant_nome,
        codigo: &ant_cor,
        descricao: &ant_desc,
    };
    let depois = cadastro::Campos {
        nome: &nome,
        codigo: &cor,
        descricao: &desc,
    };
    match cadastro::alterar(b, e, id, antes, depois) {
        Ok(id) => Resposta::redirecionar(format!(
            "controlador.php?acao=marcador_alterar&id_marcador={id}&infra_hash={INFRA_HASH}"
        )),
        Err(cadastro::Erro::Invalido) => invalida(),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn mudar_estado(b: &Connection, e: Escopo<'_>, alvo: &str, corpo: &str, ativo: bool) -> Resposta {
    use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
    let invalida = || Resposta::nova(Estado::RequisicaoInvalida);
    let escopo = chave(e.unidade);
    if parametro_unico(alvo, "escopo_marcador") != Some(escopo.as_str())
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return invalida();
    }
    let Some(id) = parametro_unico(alvo, "id_marcador").and_then(|s| {
        let id = s.parse::<i64>().ok()?;
        (id > 0 && id.to_string() == s).then_some(id)
    }) else {
        return invalida();
    };
    let Some(p) = pares(corpo).filter(|p| p.len() == 2) else {
        return invalida();
    };
    let ler = |n| campo_unico(&p, n).and_then(decodificar_formulario);
    if ler("hdnInfraItemId").as_deref() != Some(id.to_string().as_str())
        || ler("sbmEstado").as_deref() != Some("Confirmar")
    {
        return invalida();
    }
    match cadastro::mudar_estado(b, e, id, ativo) {
        Ok(_) => Resposta::redirecionar(format!(
            "controlador.php?acao=marcador_listar&infra_hash={INFRA_HASH}"
        )),
        Err(cadastro::Erro::Invalido) => invalida(),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn excluir(b: &Connection, e: Escopo<'_>, alvo: &str, corpo: &str) -> Resposta {
    use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
    let invalida = || Resposta::nova(Estado::RequisicaoInvalida);
    let escopo = chave(e.unidade);
    if parametro_unico(alvo, "escopo_marcador") != Some(escopo.as_str())
        || parametro_unico(alvo, "infra_hash") != Some(INFRA_HASH)
    {
        return invalida();
    }
    let Some(id) = parametro_unico(alvo, "id_marcador").and_then(|s| {
        let id = s.parse::<i64>().ok()?;
        (id > 0 && id.to_string() == s).then_some(id)
    }) else {
        return invalida();
    };
    let Some(p) = pares(corpo).filter(|p| p.len() == 4) else {
        return invalida();
    };
    let ler = |n| campo_unico(&p, n).and_then(decodificar_formulario);
    if ler("hdnInfraItemId").as_deref() != Some(id.to_string().as_str())
        || ler("sbmExcluir").as_deref() != Some("Confirmar")
    {
        return invalida();
    }
    let Some(nome) = ler("hdnNomeAnterior") else {
        return invalida();
    };
    let ativo = match ler("hdnEstadoAnterior").as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => return invalida(),
    };
    match cadastro::excluir(b, e, id, &nome, ativo) {
        Ok(_) => Resposta::redirecionar(format!(
            "controlador.php?acao=marcador_listar&infra_hash={INFRA_HASH}"
        )),
        Err(cadastro::Erro::Invalido) => invalida(),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    b: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if origem.url_base() != cadastro::ORIGEM {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(b, origem, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let e = Escopo {
        origem: cadastro::ORIGEM,
        cenario,
        unidade: controle.unidade.as_str(),
    };
    let Ok(Some(itens)) = cadastro::listar(b, e) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if parametro_unico(alvo, "acao") == Some("marcador_listar") {
        match catalogo_sn::atender(metodo, alvo, corpo, b, e, &itens) {
            Ok(Some(resposta)) => return resposta,
            Err(estado) => return Resposta::nova(estado),
            Ok(None) => {}
        }
    }
    match (metodo, parametro_unico(alvo, "acao")) {
        ("GET", Some("marcador_listar")) => lista(e.unidade, &itens),
        ("POST", Some("marcador_cadastrar")) => criar(b, e, alvo, corpo),
        ("POST", Some("marcador_alterar")) => alterar(b, e, alvo, corpo),
        ("POST", Some("marcador_desativar")) => mudar_estado(b, e, alvo, corpo, false),
        ("POST", Some("marcador_reativar")) => mudar_estado(b, e, alvo, corpo, true),
        ("POST", Some("marcador_excluir")) => excluir(b, e, alvo, corpo),
        ("GET", Some("marcador_cadastrar" | "marcador_alterar")) => {
            let Ok(cores) = cadastro::cores(b) else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            if cores.is_empty() {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            if parametro_unico(alvo, "acao") == Some("marcador_alterar") {
                let Some(id) =
                    parametro_unico(alvo, "id_marcador").and_then(|s| s.parse::<i64>().ok())
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let Some(item) = itens.iter().find(|m| m.id == id) else {
                    return Resposta::nova(Estado::NaoEncontrado);
                };
                return formulario(e.unidade, &cores, Some(item));
            }
            formulario(e.unidade, &cores, None)
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
