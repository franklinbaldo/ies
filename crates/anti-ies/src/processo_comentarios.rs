//! Lista de comentários simulada a partir da fotografia SQLite explícita.
//! A forma HTML é hipótese local; nunca prova paridade com a cassette original.
use crate::{Estado, Resposta, eh_controlador_sei, escapar, parametro_unico};
use iesei::comentarios::{Comentario, Observacao, Visao};
use iesei::documentos_simulados;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

fn linha(item: &Comentario, com_texto_na_coluna: bool) -> String {
    let id = escapar(&item.id);
    let data = escapar(&item.data_hora);
    let unidade = escapar(&item.unidade);
    let usuario = escapar(&item.usuario);
    let texto = escapar(&item.texto);
    if com_texto_na_coluna {
        format!(
            "<tr><td><input type='checkbox' value='{id}'></td><td>{data}</td><td>{unidade}</td><td>{usuario}</td><td>{}</td><td>{}</td><td>{texto}</td><td></td></tr>",
            escapar(item.protocolo.as_deref().unwrap_or("")),
            escapar(item.tipo.as_deref().unwrap_or("")),
        )
    } else {
        format!(
            "<tr><td><input type='checkbox' value='{id}'></td><td>{data}</td><td>{unidade}</td><td>{usuario}</td><td></td></tr><tr class='trComentario'><td colspan='5'>{texto}</td></tr>"
        )
    }
}

fn tabela(id: &str, observacao: &Observacao, relacao: Option<&str>) -> String {
    let n = observacao.total_declarado;
    let forma = if n == 1 { "registro" } else { "registros" };
    let visao = match (relacao, observacao.visao) {
        (Some(_), _) => "A",
        (None, Visao::Processo) => "P",
        (None, Visao::Todos) => "T",
    };
    let acao_lista = endereco("comentario_listar", id, relacao);
    let acao_cadastro = endereco("comentario_cadastrar", id, relacao);
    let com_texto_na_coluna = observacao.itens.iter().all(|item| item.protocolo.is_some())
        && !observacao.itens.is_empty();
    let cabecalho = if com_texto_na_coluna {
        "<th></th><th>Data</th><th>Unidade</th><th>Usuário</th><th>Protocolo</th><th>Tipo</th><th>Texto</th><th>Ações</th>"
    } else {
        "<th></th><th>Data</th><th>Unidade</th><th>Usuário</th><th>Ações</th>"
    };
    let mut linhas = String::new();
    for item in &observacao.itens {
        linhas.push_str(&linha(item, com_texto_na_coluna));
    }
    format!(
        "<html><body><form id='frmComentarioLista' method='post' action='{}'><input type='hidden' name='hdnVisualizacao' value='{visao}'><table id='tblComentarios'><caption>Lista de Comentários ({n} {forma}):</caption><thead><tr>{cabecalho}</tr></thead><tbody>{linhas}</tbody></table><a href='{}'>Novo</a></form></body></html>",
        escapar(&acao_lista),
        escapar(&acao_cadastro)
    )
}

const RELACAO: &str = "id_rel_protocolo_protocolo";

fn endereco(acao: &str, id: &str, relacao: Option<&str>) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let mut consulta = format!(
        "controlador.php?acao={acao}&id_procedimento={id}&infra_unidade_atual=110000001&infra_hash={hash}"
    );
    if let Some(relacao) = relacao {
        consulta.push_str(&format!("&infra_sistema=100000100&{RELACAO}={relacao}"));
    }
    consulta
}

pub(crate) fn link_documental(processo: &str, documento: &str) -> String {
    let link = endereco("comentario_listar", processo, Some(documento));
    format!(
        r#"<a href="{}"><img title="Comentários"></a>"#,
        escapar(&link)
    )
}

fn pagina_cadastro(id: &str, relacao: Option<&str>) -> Resposta {
    let action = escapar(&endereco("comentario_cadastrar", id, relacao));
    Resposta::html(format!(
        "<html><body><form id='frmComentarioCadastro' method='post' action='{action}'><textarea name='txaDescricao'></textarea><input type='submit' name='sbmCadastrarComentario' value='Cadastrar'></form></body></html>"
    ))
}

pub(crate) fn catalogo_documental(foto: &Observacao) -> bool {
    foto.visao == Visao::Todos && foto.total_declarado == foto.itens.len()
}

fn escopo_documental(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
    relacao: Option<&str>,
) -> Result<Option<documentos_simulados::Documento>, Estado> {
    let Some(relacao) = relacao else {
        return Ok(None);
    };
    let documento = documentos_simulados::documentos(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .into_iter()
        .find(|doc| doc.id.to_string() == relacao)
        .ok_or(Estado::NaoEncontrado)?;
    let p = iesei::processos::ler(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::NaoEncontrado)?;
    let unidade = crate::processo_envio::unidade_da_sessao(banco, origem, cenario, &p)?;
    let validacao = iesei::validacao_acesso::ler(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?;
    if !p.aberto_em.contains(&unidade)
        || matches!(
            validacao,
            Some(
                iesei::validacao_acesso::Validacao::Exigida
                    | iesei::validacao_acesso::Validacao::Recusada
            )
        )
        || !matches!(
            crate::documento_cancelar::estado(banco, origem, cenario, relacao, processo)?,
            Some(iesei::cancelamento_documento::Situacao::Disponivel)
        )
    {
        return Err(Estado::AcessoNegado);
    }
    Ok(Some(documento))
}

/// Hipótese de confirmação: POST único no formulário servido e redirect
/// para lista com identidade do aceite. A autoria/data são sintéticas.
fn gravar(
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    documento: Option<documentos_simulados::Documento>,
) -> Resposta {
    let Some(pares) = crate::processo_envio::pares(corpo) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    let Some(texto) = campo("txaDescricao").and_then(crate::processo_envio::decodificar_formulario)
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if pares.len() != 2
        || campo("sbmCadastrarComentario") != Some("Cadastrar")
        || texto.trim().is_empty()
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let Ok(Some(foto)) = iesei::comentarios::ler(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let relacao = documento.as_ref().map(|doc| doc.id.to_string());
    let (protocolo, tipo) = match documento {
        None => (None, None),
        Some(doc) => (Some(doc.numero_sei), Some(doc.tipo)),
    };
    let (unidade, usuario) = if let Some(anterior) = foto.itens.first() {
        (anterior.unidade.clone(), anterior.usuario.clone())
    } else {
        let Ok(Some(processo)) = iesei::processos::ler(banco, origem, cenario, id) else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        let unidade =
            match crate::processo_envio::unidade_da_sessao(banco, origem, cenario, &processo) {
                Ok(unidade) => unidade,
                Err(estado) => return Resposta::nova(estado),
            };
        (unidade, "operador".to_owned())
    };
    let novo = Comentario {
        id: String::new(),
        data_hora: "10/11/2026 09:00".to_owned(),
        unidade,
        usuario,
        texto,
        protocolo,
        tipo,
    };
    match iesei::comentarios::acrescentar(banco, origem, cenario, id, novo) {
        Ok(id_aceito) => {
            let retorno = if let Some(relacao) = relacao {
                let lista = endereco("comentario_listar", id, Some(&relacao));
                format!(
                    "{lista}&acao_origem=comentario_cadastrar&resultado=1&id_comentario={id_aceito}&{RELACAO}={relacao}#ID-{id_aceito}"
                )
            } else {
                format!(
                    "controlador.php?acao=comentario_listar&id_procedimento={id}&id_comentario={id_aceito}"
                )
            };
            Resposta::redirecionar(retorno)
        }
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !eh_controlador_sei(alvo)
        || !matches!(
            parametro_unico(alvo, "acao"),
            Some("comentario_listar" | "comentario_cadastrar")
        )
    {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento")
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let relacao = match crate::documento_versoes::parametro(alvo, RELACAO) {
        Ok(relacao) => relacao,
        Err(estado) => return Resposta::nova(estado),
    };
    let documento = match escopo_documental(banco, origem, cenario, id, relacao) {
        Ok(documento) => documento,
        Err(estado) => return Resposta::nova(estado),
    };
    let cadastro = parametro_unico(alvo, "acao") == Some("comentario_cadastrar");
    if metodo == "POST" {
        return if cadastro {
            gravar(corpo, banco, origem, cenario, id, documento)
        } else {
            Resposta::nova(Estado::MetodoNaoPermitido)
        };
    }
    let Ok(Some(mut foto)) = iesei::comentarios::ler(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if let Some(doc) = documento {
        if !catalogo_documental(&foto) {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
        foto.itens
            .retain(|item| item.protocolo.as_deref() == Some(&doc.numero_sei));
        foto.total_declarado = foto.itens.len();
    }
    if cadastro {
        pagina_cadastro(id, relacao)
    } else if foto.total_declarado == 0 && foto.itens.is_empty() {
        Resposta::redirecionar(endereco("comentario_cadastrar", id, relacao))
    } else {
        Resposta::html(tabela(id, &foto, relacao))
    }
}
