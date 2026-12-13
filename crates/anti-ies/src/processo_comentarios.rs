//! Lista de comentários simulada a partir da fotografia SQLite explícita.
//! A forma HTML é hipótese local; nunca prova paridade com a cassette original.
use crate::{Estado, Resposta, eh_controlador_sei, escapar, parametro_unico};
use iesei::comentarios::{Comentario, Observacao, Visao};
use iesei::documentos_simulados;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

fn linha(item: &Comentario, mostrar_protocolo: bool, com_texto_na_coluna: bool) -> String {
    let id = escapar(&item.id);
    let data = escapar(&item.data_hora);
    let unidade = escapar(&item.unidade);
    let usuario = escapar(&item.usuario);
    let texto = escapar(&item.texto);
    if mostrar_protocolo {
        format!(
            "<tr><td><input type='checkbox' value='{id}'></td><td>{data}</td><td>{}</td><td>{}</td><td>{unidade}</td><td>{usuario}</td><td>{texto}</td><td></td></tr>",
            escapar(item.protocolo.as_deref().unwrap_or("")),
            escapar(item.tipo.as_deref().unwrap_or("")),
        )
    } else if com_texto_na_coluna {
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

fn tabela(
    id: &str,
    visao_str: &str,
    total_declarado: usize,
    itens: &[Comentario],
    indice_pagina: usize,
    paginar: bool,
    relacao: Option<&str>,
) -> String {
    let forma = if total_declarado == 1 {
        "registro"
    } else {
        "registros"
    };
    let acao_lista = endereco("comentario_listar", id, relacao);
    let acao_cadastro = endereco("comentario_cadastrar", id, relacao);
    let mostrar_protocolo = visao_str == "T" && relacao.is_none();
    let com_texto_na_coluna =
        itens.iter().all(|item| item.protocolo.is_some()) && !itens.is_empty();
    let cabecalho = if mostrar_protocolo {
        "<th></th><th>Data</th><th>Protocolo</th><th>Tipo</th><th>Unidade</th><th>Usuário</th><th>Texto</th><th>Ações</th>"
    } else if com_texto_na_coluna {
        "<th></th><th>Data</th><th>Unidade</th><th>Usuário</th><th>Protocolo</th><th>Tipo</th><th>Texto</th><th>Ações</th>"
    } else {
        "<th></th><th>Data</th><th>Unidade</th><th>Usuário</th><th>Ações</th>"
    };
    let legenda = if paginar {
        let (inicio, fim) = crate::infra_paginacao::intervalo(total_declarado, indice_pagina);
        crate::infra_paginacao::legenda("Lista de Comentários", total_declarado, inicio, fim)
    } else {
        format!("Lista de Comentários ({total_declarado} {forma}):")
    };
    let mut paginador = String::new();
    if paginar {
        crate::infra_paginacao::controles(&mut paginador, total_declarado, indice_pagina);
    } else {
        paginador.push_str(
            "<input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='0'>",
        );
    }
    let alternancia = match visao_str {
        "P" => {
            r#"<a id="ancVisualizacao" href="javascript:void(0);" onclick="verComentarios('T');">Ver todos</a>"#
        }
        "T" => {
            r#"<a id="ancVisualizacao" href="javascript:void(0);" onclick="verComentarios('P');">Ver somente do processo</a>"#
        }
        _ => "",
    };
    let mut linhas = String::new();
    for item in itens {
        linhas.push_str(&linha(item, mostrar_protocolo, com_texto_na_coluna));
    }
    format!(
        "<html><body><form id='frmComentarioLista' method='post' action='{}'>{alternancia}{paginador}<input type='hidden' name='hdnVisualizacao' value='{visao_str}'><table id='tblComentarios'><caption>{legenda}</caption><thead><tr>{cabecalho}</tr></thead><tbody>{linhas}</tbody></table><a href='{}'>Novo</a></form></body></html>",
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
    if metodo == "POST" && cadastro {
        return gravar(corpo, banco, origem, cenario, id, documento);
    }
    let Ok(Some(mut foto)) = iesei::comentarios::ler(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if let Some(doc) = documento {
        if cadastro {
            return if metodo == "GET" {
                pagina_cadastro(id, relacao)
            } else {
                Resposta::nova(Estado::MetodoNaoPermitido)
            };
        }
        if !catalogo_documental(&foto) {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
        foto.itens
            .retain(|item| item.protocolo.as_deref() == Some(&doc.numero_sei));
        foto.total_declarado = foto.itens.len();
        let indice_pagina = if metodo == "GET" {
            0usize
        } else {
            let Some(pares) = crate::processo_envio::pares(corpo) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
            if campo("hdnVisualizacao") != Some("A") {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            campo("hdnInfraPaginaAtual")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0)
        };
        if foto.total_declarado == 0 && foto.itens.is_empty() && metodo == "GET" {
            return Resposta::redirecionar(endereco("comentario_cadastrar", id, relacao));
        }
        let paginar = foto.total_declarado == foto.itens.len()
            && foto.itens.len() > crate::infra_paginacao::TAMANHO_PAGINA;
        return if paginar {
            let total = foto.itens.len();
            let total_paginas = total.div_ceil(crate::infra_paginacao::TAMANHO_PAGINA);
            if indice_pagina >= total_paginas {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice_pagina);
            let fatia = &foto.itens[inicio..fim];
            Resposta::html(tabela(
                id,
                "A",
                total,
                fatia,
                indice_pagina,
                true,
                relacao,
            ))
        } else {
            if indice_pagina > 0 {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
            Resposta::html(tabela(
                id,
                "A",
                foto.total_declarado,
                &foto.itens,
                0,
                false,
                relacao,
            ))
        };
    }
    if cadastro {
        return if metodo == "GET" {
            pagina_cadastro(id, relacao)
        } else {
            Resposta::nova(Estado::MetodoNaoPermitido)
        };
    }

    let (visao_pedida, indice_pagina) = if metodo == "GET" {
        let inicial = match foto.visao {
            Visao::Processo => "P",
            Visao::Todos if foto.itens.iter().any(|c| c.protocolo.is_some()) => "P",
            Visao::Todos => "T",
        };
        (inicial, 0usize)
    } else {
        let Some(pares) = crate::processo_envio::pares(corpo) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
        let vis = match campo("hdnVisualizacao") {
            Some("P") => "P",
            Some("T") => "T",
            _ => return Resposta::nova(Estado::RequisicaoInvalida),
        };
        let pagina = campo("hdnInfraPaginaAtual")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        (vis, pagina)
    };

    if visao_pedida == "P" && foto.itens.iter().any(|c| c.protocolo.is_some()) {
        foto.itens.retain(|c| c.protocolo.is_none());
        foto.total_declarado = foto.itens.len();
    }

    if foto.total_declarado == 0 && foto.itens.is_empty() && metodo == "GET" {
        return Resposta::redirecionar(endereco("comentario_cadastrar", id, relacao));
    }

    let paginar = foto.total_declarado == foto.itens.len()
        && foto.itens.len() > crate::infra_paginacao::TAMANHO_PAGINA;
    if paginar {
        let total = foto.itens.len();
        let total_paginas = total.div_ceil(crate::infra_paginacao::TAMANHO_PAGINA);
        if indice_pagina >= total_paginas {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice_pagina);
        let fatia = &foto.itens[inicio..fim];
        Resposta::html(tabela(
            id,
            visao_pedida,
            total,
            fatia,
            indice_pagina,
            true,
            None,
        ))
    } else {
        if indice_pagina > 0 {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        Resposta::html(tabela(
            id,
            visao_pedida,
            foto.total_declarado,
            &foto.itens,
            0,
            false,
            None,
        ))
    }
}
