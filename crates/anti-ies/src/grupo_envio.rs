//! R437: delta GET de alteração; POST/CAS deve ser conectado na mesma fatia.
use crate::processo_envio::{campo_unico, decodificar_formulario, pares};
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico};
use iesei::grupos_envio::{self, Escopo, Grupo, Membro};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::collections::HashSet;
use std::fmt::Write as _;

mod excluir;

const HASH: &str = protocolo_sintetico::INFRA_HASH;
const CONTEXTO: &str = "infra_sistema=100000100&amp;infra_unidade_atual=7";

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok {
        return resposta;
    }
    if let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) {
        let escopo = Escopo {
            instalacao,
            cenario,
            unidade: controle.unidade.as_str(),
        };
        if matches!(grupos_envio::unidades(banco, escopo), Ok(Some(_))) {
            let link = format!(
                "<a href='controlador.php?acao=grupo_unidade_listar&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Grupos de Envio</a>"
            );
            resposta.corpo = resposta
                .corpo
                .replacen("</body>", &format!("{link}</body>"), 1);
        }
    }
    resposta
}

fn lista(grupos: &[Grupo], unidade: &str) -> Resposta {
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade'>{}</a><button id='btnNovo' onclick=\"location.href='controlador.php?acao=grupo_unidade_cadastrar&amp;{CONTEXTO}&amp;infra_hash={HASH}'\">Novo</button>\
         <form id='frmGrupoUnidadeLista' action='controlador.php?acao=grupo_unidade_listar&amp;{CONTEXTO}&amp;infra_hash={HASH}'>",
        escapar(unidade)
    );
    if grupos.is_empty() {
        html.push_str("<div id='divInfraAreaTabela'>Nenhum registro encontrado.</div>");
    } else {
        let plural = if grupos.len() == 1 {
            "registro"
        } else {
            "registros"
        };
        write!(
            html,
            "<table><caption>Grupos de Envio ({} {plural}):</caption><tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>",
            grupos.len()
        )
        .expect("String");
        for grupo in grupos {
            let id = escapar(&grupo.id);
            write!(
                html,
                "<tr><td><input type='checkbox' value='{id}'></td><td>{}</td><td>{}</td><td><a href='controlador.php?acao=grupo_unidade_consultar&amp;id_grupo_unidade={id}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Consultar</a> <a href='controlador.php?acao=grupo_unidade_alterar&amp;id_grupo_unidade={id}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Alterar</a> <a href='controlador.php?acao=grupo_unidade_excluir&amp;id_grupo_unidade={id}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Excluir</a></td></tr>",
                escapar(&grupo.nome),
                escapar(&grupo.descricao)
            )
            .expect("String");
        }
        html.push_str("</table>");
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}

fn cadastro(grupo: Option<(&Grupo, &[Membro])>, alteracao: bool) -> Resposta {
    let (id, nome, descricao, membros) = grupo.map_or(("", "", "", &[][..]), |(g, m)| {
        (g.id.as_str(), g.nome.as_str(), g.descricao.as_str(), m)
    });
    let acao = if alteracao {
        "grupo_unidade_alterar"
    } else {
        "grupo_unidade_cadastrar"
    };
    let prefixo = if alteracao { "\n" } else { "" };
    let mut html = format!(
        "<html><body><form id='frmGrupoCadastro' method='post' action='controlador.php?acao={acao}&amp;infra_hash={HASH}'>\
         <input type='hidden' name='hdnIdGrupoUnidade' value='{}'>\
         <input type='text' name='txtNome' value='{}'><textarea name='txaDescricao'>{prefixo}{}</textarea>\
         <select name='selUnidades' multiple>",
        escapar(id),
        escapar(nome),
        escapar(descricao)
    );
    for membro in membros {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(&membro.id),
            escapar(&membro.nome)
        )
        .expect("String");
    }
    html.push_str("</select><input type='hidden' name='hdnUnidades' value=''>");
    if alteracao {
        write!(
            html,
            "<input type='submit' name='sbmAlterarGrupoUnidade' value='Salvar'><script>new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo&acao_origem=grupo_unidade_alterar&infra_hash={HASH}');</script>"
        ).expect("String");
    } else if grupo.is_none() {
        write!(
            html,
            "<input type='submit' name='sbmCadastrarGrupoUnidade' value='Salvar'><script>new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_envio_processo&acao_origem=grupo_unidade_cadastrar&infra_hash={HASH}');</script>"
        )
        .expect("String");
    }
    html.push_str("</form></body></html>");
    Resposta::html(html)
}

fn consulta(grupo: &Grupo, membros: &[Membro], unidade: &str) -> Resposta {
    let mut resposta = cadastro(Some((grupo, membros)), false);
    resposta.corpo = resposta
        .corpo
        .replacen(
            "<html><body>",
            &format!(
                "<html><body><a id='lnkInfraUnidade'>{}</a>",
                escapar(unidade)
            ),
            1,
        )
        .replacen(
            "acao=grupo_unidade_cadastrar&amp;infra_hash",
            &format!("acao=grupo_unidade_consultar&amp;{CONTEXTO}&amp;infra_hash"),
            1,
        );
    resposta
}

struct Cadastro {
    nome: String,
    descricao: String,
    membros: Vec<Membro>,
}

fn ler_cadastro(corpo: &str, oferecidos: &[Membro]) -> Option<Cadastro> {
    let campos = pares(corpo)?;
    if campo_unico(&campos, "hdnIdGrupoUnidade") != Some("")
        || campo_unico(&campos, "sbmCadastrarGrupoUnidade") != Some("Salvar")
    {
        return None;
    }
    let nome = campo_unico(&campos, "txtNome").and_then(decodificar_formulario)?;
    if nome.trim().is_empty() {
        return None;
    }
    let descricao = campo_unico(&campos, "txaDescricao").and_then(decodificar_formulario)?;
    let unidades = campo_unico(&campos, "hdnUnidades").and_then(decodificar_formulario)?;
    let mut membros = Vec::new();
    let mut ids = HashSet::new();
    if !unidades.is_empty() {
        for item in unidades.split('¥') {
            let (id, nome) = item.split_once('±')?;
            if !ids.insert(id) {
                return None;
            }
            let membro = oferecidos.iter().find(|m| m.id == id && m.nome == nome)?;
            membros.push(membro.clone());
        }
    }
    Some(Cadastro {
        nome,
        descricao,
        membros,
    })
}

// POST exclusivo do simulador: a foto vem do GET, nunca é refeita aqui.
fn confirmar_alteracao(banco: &Connection, escopo: Escopo<'_>, corpo: &str) -> Resposta {
    let Some(campos) = pares(corpo).filter(|c| c.len() == 6) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let ler = |chave| campo_unico(&campos, chave).and_then(decodificar_formulario);
    let (Some(id), Some(foto), Some(nome), Some(descricao), Some(unidades)) = (
        ler("hdnIdGrupoUnidade"),
        ler("aiesFotoGrupoAnterior"),
        ler("txtNome"),
        ler("txaDescricao"),
        ler("hdnUnidades"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if id.is_empty()
        || foto.is_empty()
        || campo_unico(&campos, "sbmAlterarGrupoUnidade") != Some("Salvar")
        || !grupos_envio::texto_representavel(&nome, &descricao)
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let mut membros = Vec::new();
    let mut ids = HashSet::new();
    if !unidades.is_empty() {
        for item in unidades.split('¥') {
            let Some((id, nome)) = item.split_once('±') else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            if id.is_empty()
                || nome.trim().is_empty()
                || !ids.insert(id)
                || id.contains(['\0', '\r', '\n'])
                || nome.contains(['\0', '\r', '\n'])
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            membros.push(Membro {
                id: id.to_owned(),
                nome: nome.to_owned(),
            });
        }
    }
    match grupos_envio::alterar_com_foto(banco, escopo, &id, &foto, &nome, &descricao, &membros) {
        Ok(true) => Resposta::redirecionar("controlador.php?acao=grupo_unidade_listar".into()),
        // No-op não deveria ser enviado; nenhum falso sucesso ou retry.
        Ok(false) | Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn confirmar(banco: &Connection, escopo: Escopo<'_>, corpo: &str) -> Resposta {
    let Ok(Some(oferecidos)) = grupos_envio::unidades(banco, escopo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Some(pedido) = ler_cadastro(corpo, &oferecidos) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match grupos_envio::criar(
        banco,
        escopo,
        &pedido.nome,
        &pedido.descricao,
        &pedido.membros,
    ) {
        Ok(id) => Resposta::redirecionar(format!(
            "controlador.php?acao=grupo_unidade_listar&id_grupo={id}#ID-{id}"
        )),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        unidade: controle.unidade.as_str(),
    };
    match (metodo, parametro_unico(alvo, "acao")) {
        ("GET", Some("grupo_unidade_listar")) => match grupos_envio::listar(banco, escopo) {
            Ok(Some(grupos)) => lista(&grupos, escopo.unidade),
            _ => Resposta::nova(Estado::DadosInsuficientes),
        },
        ("GET", Some("grupo_unidade_cadastrar")) => match grupos_envio::unidades(banco, escopo) {
            Ok(Some(_)) => crate::lupa_unidades::oferecer(
                cadastro(None, false),
                banco,
                escopo,
                crate::lupa_unidades::ACAO,
            ),
            _ => Resposta::nova(Estado::DadosInsuficientes),
        },
        (_, Some(acao @ (crate::lupa_unidades::ACAO | crate::lupa_unidades::ACAO_BLOCO))) => {
            crate::lupa_unidades::responder(metodo, corpo, banco, escopo, acao)
        }
        ("POST", Some("grupo_unidade_cadastrar")) => confirmar(banco, escopo, corpo),
        ("POST", Some("grupo_unidade_alterar")) => confirmar_alteracao(banco, escopo, corpo),
        ("POST", Some("grupo_unidade_excluir")) => {
            excluir::confirmar_exclusao(banco, escopo, corpo)
        }
        ("GET", Some("grupo_unidade_excluir")) => {
            let Some(id) = parametro_unico(alvo, "id_grupo_unidade") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            excluir::tela_exclusao(banco, escopo, id)
        }
        ("GET", Some("grupo_unidade_alterar")) => {
            let Some(id) = parametro_unico(alvo, "id_grupo_unidade") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match grupos_envio::obter(banco, escopo, id) {
                Ok(Some((grupo, membros))) => {
                    // Antes de qualquer projeção HTML; nunca normalizar legado.
                    if !grupos_envio::texto_representavel(&grupo.nome, &grupo.descricao) {
                        return Resposta::nova(Estado::DadosInsuficientes);
                    }
                    let foto = grupos_envio::foto(
                        &instalacao.url_base(),
                        escopo.unidade,
                        &grupo.id,
                        &grupo.nome,
                        &grupo.descricao,
                        membros.iter().map(|m| (m.id.as_str(), m.nome.as_str())),
                    );
                    let mut resposta = cadastro(Some((&grupo, &membros)), true);
                    resposta.corpo = resposta.corpo.replacen("</form>",
                        &format!("<input type='hidden' name='aiesFotoGrupoAnterior' value='{foto}'></form>"), 1);
                    resposta
                }
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        ("GET", Some("grupo_unidade_consultar")) => {
            let Some(id) = parametro_unico(alvo, "id_grupo_unidade") else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            match grupos_envio::obter(banco, escopo, id) {
                Ok(Some((grupo, membros))) => consulta(&grupo, &membros, escopo.unidade),
                Ok(None) => Resposta::nova(Estado::NaoEncontrado),
                Err(_) => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}

/// Marcador sintético de origem separa a consulta de grupos da consulta de envio.
pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let caminho = alvo.split_once('?').map_or(alvo, |(caminho, _)| caminho);
    if !caminho.ends_with("/controlador_ajax.php") {
        return crate::despachar(metodo, alvo);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(campos) = pares(corpo).filter(|c| c.len() == 1) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(termo) = campo_unico(&campos, "palavras_pesquisa")
        .and_then(decodificar_formulario)
        .filter(|s| !s.trim().is_empty())
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let escopo = Escopo {
        instalacao,
        cenario,
        unidade: controle.unidade.as_str(),
    };
    let Ok(Some(oferecidos)) = grupos_envio::unidades(banco, escopo) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let termo = termo.to_lowercase();
    let mut xml = String::from("<?xml version='1.0' encoding='UTF-8'?><itens>");
    for membro in oferecidos {
        if membro.nome.to_lowercase().contains(&termo) {
            write!(
                xml,
                "<item id='{}' descricao='{}'></item>",
                escapar(&membro.id),
                escapar(&membro.nome)
            )
            .expect("String");
        }
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "application/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Teste focal handler/CAS: comparador construído, edição SQL e POST obsoleto.
    // Não executa GET, transporte HTTP nem mutação do SEI.
    #[test]
    fn post_alteracao_recusa_foto_anterior_ao_concorrente() {
        let banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "grupo",
            unidade: "A",
        };
        grupos_envio::semear(&banco, escopo, &[]).unwrap();
        let id = grupos_envio::criar(&banco, escopo, "Velho", "Desc", &[]).unwrap();
        let foto = |nome| {
            grupos_envio::foto(
                &instalacao.url_base(),
                "A",
                &id,
                nome,
                "Desc",
                std::iter::empty::<(&str, &str)>(),
            )
        };
        let antiga = foto("Velho");
        assert_eq!(
            banco
                .execute(
                    "UPDATE sim_grupo_envio SET nome='Concorrente' WHERE id_grupo=?1",
                    [&id],
                )
                .unwrap(),
            1
        );
        let corpo = |comparador: &str| {
            format!(
                "hdnIdGrupoUnidade={id}&aiesFotoGrupoAnterior={comparador}&txtNome=Novo&txaDescricao=Desc&hdnUnidades=&sbmAlterarGrupoUnidade=Salvar"
            )
        };
        let antes = banco.total_changes();
        let recusado = confirmar_alteracao(&banco, escopo, &corpo(&antiga));
        assert_eq!(recusado.estado, Estado::DadosInsuficientes);
        assert_eq!(banco.total_changes(), antes);
        assert_eq!(
            grupos_envio::obter(&banco, escopo, &id)
                .unwrap()
                .unwrap()
                .0
                .nome,
            "Concorrente"
        );
        let aceito = confirmar_alteracao(&banco, escopo, &corpo(&foto("Concorrente")));
        assert_eq!(aceito.estado, Estado::Redirecionamento);
        assert_eq!(
            grupos_envio::obter(&banco, escopo, &id)
                .unwrap()
                .unwrap()
                .0
                .nome,
            "Novo"
        );
    }

    #[test]
    fn cadastro_persiste_uma_identidade_e_recusa_membro_invalido() {
        let banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.example.test").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "grupo",
            unidade: "A",
        };
        let membro = Membro {
            id: "001".into(),
            nome: "X - Unidade".into(),
        };
        grupos_envio::semear(&banco, escopo, std::slice::from_ref(&membro)).unwrap();
        let corpo = "hdnIdGrupoUnidade=&txtNome=Grupo&txaDescricao=&hdnUnidades=001%C2%B1X+-+Unidade&sbmCadastrarGrupoUnidade=Salvar";
        let recusa = confirmar(&banco, escopo, &corpo.replace("001", "1"));
        assert_eq!(recusa.estado, Estado::RequisicaoInvalida);
        let grupos = grupos_envio::listar(&banco, escopo).unwrap().unwrap();
        assert_eq!(grupos.len(), 0);
        let criado = confirmar(&banco, escopo, corpo);
        assert_eq!(criado.estado, Estado::Redirecionamento);
        assert_eq!(
            criado.localizacao.as_deref(),
            Some("controlador.php?acao=grupo_unidade_listar&id_grupo=1#ID-1")
        );
        let (grupo, membros) = grupos_envio::obter(&banco, escopo, "1").unwrap().unwrap();
        assert_eq!(grupo.nome, "Grupo");
        assert_eq!(membros, vec![membro]);
        assert_eq!(
            grupos_envio::listar(&banco, escopo).unwrap().unwrap().len(),
            1
        );
    }
}
