//! Projecao HTML de uma unica pagina de blocos a partir de estado SQLite.
//! A tela nao e um HTML gravado: faixas e linhas sao consultadas a cada GET.
use crate::{Estado, Resposta, escapar, parametro_unico, protocolo_sintetico};
use iesei::blocos::{self, Pagina, Tipo};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::fmt::Write as _;

const HASH: &str = protocolo_sintetico::INFRA_HASH;

pub(crate) mod cancelar_disponibilizacao;
pub(crate) mod concluir;
pub(crate) mod devolver;
mod escopo;
pub(crate) mod excluir;
pub(crate) mod reabrir;

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado != Estado::Ok || !resposta.corpo.contains("</body>") {
        return resposta;
    }
    let contexto = escopo::do_alvo(alvo).map_or_else(String::new, escopo::Escopo::query_html);
    let mut links = String::new();
    for tipo in [Tipo::Assinatura, Tipo::Interno, Tipo::Reuniao] {
        match blocos::ler(banco, instalacao, cenario, tipo) {
            Ok(Some(_)) => {
                write!(
                    links,
                    "<a href='controlador.php?acao={}{contexto}&amp;infra_hash={HASH}'>Blocos {}</a>",
                    tipo.acao(), tipo.nome()
                )
                .expect("escrever em String");
            }
            Ok(None) => {}
            Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
        }
    }
    resposta.corpo = resposta
        .corpo
        .replacen("</body>", &format!("{links}</body>"), 1);
    resposta
}

fn paginador(saida: &mut String, nome: &str, pagina: usize, observadas: &[usize]) {
    write!(saida, "<select name='{nome}'>").expect("String");
    for &numero in observadas {
        // A Infra publica indice zero-based, enquanto a CLI publica 1-based.
        let indice = numero - 1;
        let selecionada = if numero == pagina { " selected" } else { "" };
        write!(
            saida,
            "<option value='{indice}'{selecionada}>{numero}</option>"
        )
        .expect("String");
    }
    saida.push_str("</select>");
}

struct PerfilLista {
    sintetico: bool,
    grupos_bloco: bool,
    conclusao: bool,
    inclui_concluidos: bool,
    cancelaveis: Vec<String>,
    excluiveis: Vec<String>,
}

fn html(
    pagina: &Pagina,
    numero_pagina: usize,
    observadas: &[usize],
    alteraveis: &[String],
    disponiveis: &[String],
    devolviveis: &[String],
    perfil: PerfilLista,
    escopo: Option<escopo::Escopo<'_>>,
    unidade: Option<&str>,
) -> String {
    let unidade_html = match (escopo, unidade) {
        (Some(_), Some(unidade)) => {
            format!("<a id='lnkInfraUnidade'>{}</a>", escapar(unidade))
        }
        _ => String::new(),
    };
    let contexto = escopo.map_or_else(String::new, escopo::Escopo::query_html);
    let mut saida = format!(
        "<html><body>{unidade_html}<form id='frmBlocoLista' method='post' action='controlador.php?acao={}{contexto}&amp;infra_hash={HASH}'>",
        pagina.tipo.acao()
    );
    write!(
        saida,
        "<input type='hidden' name='hdnInfraTipoPagina' value='1'>\
        <input type='hidden' name='hdnInfraPaginaAtual' value='{}'>",
        numero_pagina - 1,
    )
    .expect("String");
    if observadas.len() > 1 {
        paginador(
            &mut saida,
            "selInfraPaginacaoSuperior",
            numero_pagina,
            observadas,
        );
        paginador(
            &mut saida,
            "selInfraPaginacaoInferior",
            numero_pagina,
            observadas,
        );
    }
    if pagina.tipo == Tipo::Assinatura {
        // Perfil sintético correspondente ao escopo observado no acervo.
        if perfil.conclusao {
            saida.push_str("<input type='hidden' name='hdnInfraItemId' value=''><input type='hidden' name='hdnInfraItensSelecionados' value=''>");
        }
        saida.push_str(
            "<select name='selGrupoBloco'><option selected value=''>Todos</option></select>\
        <select name='selUnidadeGeradora'><option selected value=''>Todas</option></select>\
        <input type='text' name='txtPalavrasPesquisaBloco' value=''>\
        <input type='hidden' name='hdnMeusBlocos' value='T'>\
        <input type='checkbox' name='chkSinPrioridade'>\
        <input type='checkbox' name='chkSinRevisao'>\
        <input type='checkbox' name='chkSinComentario'>\
        <input type='checkbox' name='chkSinEstadoGerado' checked>\
        <input type='checkbox' name='chkSinEstadoDisponibilizado' checked>\
        <input type='checkbox' name='chkSinEstadoRecebido' checked>\
        <input type='checkbox' name='chkSinEstadoRetornado' checked>\
        ",
        );
        let marcado = if perfil.inclui_concluidos {
            " checked"
        } else {
            ""
        };
        write!(
            saida,
            "<input type='checkbox' name='chkSinEstadoConcluido'{marcado}>"
        )
        .expect("String");
        write!(saida, "<button id='btnNovo' type='button' onclick=\"location.href='controlador.php?acao=bloco_assinatura_cadastrar&amp;infra_hash={HASH}'\">Novo</button>").expect("String");
        if perfil.grupos_bloco {
            saida.push_str(&crate::grupos_bloco::botao_lista());
        }
    }
    saida.push_str("<table id='tblBlocos'>");
    if let Some((inicio, fim)) = pagina.faixa {
        write!(
            saida,
            "<caption>Lista de Blocos ({} registros - {inicio} a {fim}):</caption>",
            pagina.total
        )
        .expect("String");
    } else {
        write!(
            saida,
            "<caption>Lista de Blocos ({} registros):</caption>",
            pagina.total
        )
        .expect("String");
    }
    saida.push_str("<tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>");
    for linha in &pagina.linhas {
        let numero = escapar(&linha.numero);
        let alterar = if alteraveis.contains(&linha.numero) {
            format!(
                "<a href='controlador.php?acao=bloco_assinatura_alterar&amp;id_bloco={numero}&amp;infra_hash={HASH}'>Alterar</a>"
            )
        } else {
            String::new()
        };
        let disponibilizar = if disponiveis.contains(&linha.numero) {
            format!(
                "<a href='controlador.php?acao={}&amp;id_bloco={numero}&amp;infra_hash={HASH}'>Disponibilizar</a>",
                crate::bloco_disponibilizar_sintetico::ACAO
            )
        } else {
            String::new()
        };
        let cancelar = if perfil.conclusao
            && !perfil.inclui_concluidos
            && perfil.cancelaveis.contains(&linha.numero)
        {
            format!(
                "<a href='controlador.php?acao={}&amp;acao_origem=bloco_assinatura_listar&amp;infra_hash={HASH}' onclick=\"acaoCancelarDisponibilizacao('{numero}');\">Cancelar Disponibilização</a>",
                cancelar_disponibilizacao::ACAO
            )
        } else {
            String::new()
        };
        let devolver = if perfil.sintetico
            && pagina.tipo == Tipo::Assinatura
            && linha.estado == "Recebido"
            && !linha.numero.is_empty()
            && linha.numero.bytes().all(|b| b.is_ascii_digit())
        {
            let href = if devolviveis.contains(&linha.numero) {
                format!(
                    " href='controlador.php?acao={}&amp;id_bloco={numero}&amp;infra_hash={HASH}'",
                    devolver::ACAO
                )
            } else {
                String::new()
            };
            format!("<a{href} onclick=\"acaoRetornarBloco('{numero}');\">Devolver</a>")
        } else {
            String::new()
        };
        let concluir = if perfil.conclusao
            && !perfil.inclui_concluidos
            && matches!(linha.estado.as_str(), "Gerado" | "Retornado")
            && !linha.numero.is_empty()
            && linha.numero.bytes().all(|b| b.is_ascii_digit())
        {
            format!(
                "<a href='controlador.php?acao={}&amp;acao_origem=bloco_assinatura_listar&amp;infra_hash={HASH}' onclick=\"acaoConcluir('{numero}');\">Concluir</a>",
                concluir::ACAO
            )
        } else {
            String::new()
        };
        let excluir = if perfil.conclusao
            && !perfil.inclui_concluidos
            && perfil.excluiveis.contains(&linha.numero)
        {
            format!(
                "<a href='controlador.php?acao={}&amp;acao_origem=bloco_assinatura_listar&amp;infra_hash={HASH}' onclick=\"acaoExcluir('{numero}');\">Excluir</a>",
                excluir::ACAO
            )
        } else {
            String::new()
        };
        let reabrir = if perfil.conclusao
            && perfil.inclui_concluidos
            && linha.estado == "Concluído"
            && !linha.numero.is_empty()
            && linha.numero.bytes().all(|b| b.is_ascii_digit())
        {
            format!(
                "<a href='controlador.php?acao={}&amp;acao_origem=bloco_assinatura_listar&amp;id_bloco={numero}&amp;infra_hash={HASH}'>Reabrir Bloco</a>",
                reabrir::ACAO
            )
        } else {
            String::new()
        };
        write!(saida, "<tr><td><input type='checkbox'>{alterar}{disponibilizar}{cancelar}{devolver}{concluir}{reabrir}{excluir}</td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco={numero}&amp;infra_hash={HASH}'>{numero}</a></td><td>{}</td><td>{}</td></tr>",
            escapar(&linha.estado), escapar(&linha.descricao)).expect("String");
    }
    saida.push_str("</table></form></body></html>");
    saida
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET" && metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(tipo) = parametro_unico(alvo, "acao").and_then(Tipo::da_acao) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let escopo = escopo::do_alvo(alvo);
    let unidade = if escopo.is_some() {
        match iesei::banco_cassettes::ler(banco, instalacao, cenario) {
            Ok(Some(controle)) => Some(controle.unidade.as_str().to_owned()),
            _ => return Resposta::nova(Estado::DadosInsuficientes),
        }
    } else {
        None
    };
    let numero_pagina = if metodo == "GET" {
        1
    } else {
        let Some(indice) = crate::documentos::campo_formulario_unico(corpo, "hdnInfraPaginaAtual")
            .and_then(|v| v.parse::<usize>().ok())
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let Some(numero_pagina) = indice.checked_add(1) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        // Nao aceitar um POST apontando simultaneamente para duas paginas.
        for campo in ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"] {
            if let Some(valor) = crate::documentos::campo_formulario_unico(corpo, campo)
                && valor.parse::<usize>() != Ok(indice)
            {
                return Resposta::nova(Estado::RequisicaoInvalida);
            }
        }
        numero_pagina
    };
    let Ok(tx) = Transaction::new_unchecked(banco, TransactionBehavior::Deferred) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let observadas = blocos::paginas_observadas(&tx, instalacao, cenario, tipo);
    let pagina = blocos::ler_pagina(&tx, instalacao, cenario, tipo, numero_pagina);
    match (observadas, pagina) {
        (Ok(observadas), Ok(Some(mut pagina))) if observadas.contains(&numero_pagina) => {
            let mut alteraveis = Vec::new();
            let mut disponiveis = Vec::new();
            let mut devolviveis = Vec::new();
            let mut cancelaveis = Vec::new();
            let mut excluiveis = Vec::new();
            if tipo == Tipo::Assinatura && instalacao.url_base() == "https://sei.test/sei" {
                for linha in &pagina.linhas {
                    match iesei::bloco_destino_sintetico::ler(
                        &tx,
                        instalacao,
                        cenario,
                        &linha.numero,
                    ) {
                        Ok(Some(_)) => alteraveis.push(linha.numero.clone()),
                        Ok(None) => {}
                        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                    }
                    if numero_pagina == 1 {
                        if linha.estado == "Gerado"
                            && observadas == [1]
                            && pagina.total == pagina.linhas.len()
                        {
                            match blocos::exclusao_vazia_oferecida(
                                &tx,
                                instalacao,
                                cenario,
                                &linha.numero,
                            ) {
                                Ok(true) => excluiveis.push(linha.numero.clone()),
                                Ok(false) => {}
                                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                            }
                        }
                        if linha.estado == "Disponibilizado" {
                            match iesei::bloco_disponibilizar_sintetico::geradora_cancelavel(
                                &tx,
                                instalacao,
                                cenario,
                                &linha.numero,
                            ) {
                                Ok(true) => cancelaveis.push(linha.numero.clone()),
                                Ok(false) => {}
                                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                            }
                        }
                        if linha.estado == "Recebido" {
                            match blocos::devolucao_oferecida(
                                &tx,
                                instalacao,
                                cenario,
                                &linha.numero,
                            ) {
                                Ok(true) => devolviveis.push(linha.numero.clone()),
                                Ok(false) => {}
                                Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                            }
                        }
                        match iesei::bloco_disponibilizar_sintetico::geradora_disponivel(
                            &tx,
                            instalacao,
                            cenario,
                            &linha.numero,
                        ) {
                            Ok(Some(_)) => disponiveis.push(linha.numero.clone()),
                            Ok(None) => {}
                            Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
                        }
                    }
                }
            }
            let sintetico = instalacao.url_base() == "https://sei.test/sei";
            // A projeção só altera a página sintética integral: uma captura parcial
            // não informa quantas linhas de outros estados existem nas demais páginas.
            let conclusao = sintetico
                && tipo == Tipo::Assinatura
                && observadas == [1]
                && pagina.total == pagina.linhas.len()
                && (pagina.total == 0 || pagina.faixa == Some((1, pagina.total)));
            let inclui_concluidos = conclusao
                && metodo == "POST"
                && crate::documentos::campo_formulario_unico(corpo, "chkSinEstadoConcluido")
                    .as_deref()
                    == Some("on");
            if conclusao && !inclui_concluidos {
                pagina.linhas.retain(|linha| linha.estado != "Concluído");
                pagina.total = pagina.linhas.len();
                pagina.faixa = (pagina.total > 0).then_some((1, pagina.total));
            }
            let grupos_bloco = if tipo == Tipo::Assinatura && sintetico {
                match crate::grupos_bloco::oferecido(&tx, instalacao, cenario) {
                    Ok(oferecido) => oferecido,
                    Err(estado) => return Resposta::nova(estado),
                }
            } else {
                false
            };
            let corpo = html(
                &pagina,
                numero_pagina,
                &observadas,
                &alteraveis,
                &disponiveis,
                &devolviveis,
                PerfilLista {
                    sintetico,
                    grupos_bloco,
                    conclusao,
                    inclui_concluidos,
                    cancelaveis,
                    excluiveis,
                },
                escopo,
                unidade.as_deref(),
            );
            if tx.commit().is_err() {
                return Resposta::nova(Estado::DadosInsuficientes);
            }
            Resposta::html(corpo)
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(crate) fn cadastro(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo == "POST" {
        let Some(pares) = crate::processo_envio::pares(corpo) else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
        let Some(descricao) =
            campo("txtDescricao").and_then(crate::processo_envio::decodificar_formulario)
        else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if pares.len() != 3
            || campo("selGrupoBloco") != Some("null")
            || campo("sbmCadastrarBloco") != Some("Salvar")
            || descricao.trim().is_empty()
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return match blocos::acrescentar_assinatura(banco, instalacao, cenario, &descricao) {
            Ok(id) => Resposta::redirecionar(format!(
                "controlador.php?acao=bloco_assinatura_listar&id_bloco={id}"
            )),
            Err(_) => Resposta::nova(Estado::DadosInsuficientes),
        };
    }
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    match blocos::ler(banco, instalacao, cenario, Tipo::Assinatura) {
        Ok(Some(_)) => {
            let resposta = Resposta::html(format!(
                "<html><body><form id='frmBlocoCadastro' method='post' action='controlador.php?acao=bloco_assinatura_cadastrar&amp;infra_hash={HASH}'>\
            <textarea name='txtDescricao'></textarea>\
            <select name='selGrupoBloco'><option value='null'>Nenhum</option></select>\
            <button type='submit' name='sbmCadastrarBloco' value='Salvar'>Salvar</button></form></body></html>"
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
