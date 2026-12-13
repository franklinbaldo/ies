//! Tela de detalhe de bloco gerada do SQLite, nao de HTML gravado.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::bloco_detalhe::{self, Detalhe};
use iesei::blocos::{self, Tipo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) mod anotar;
mod escopo_documental;
pub(crate) mod retirar;

fn tabela(d: &Detalhe, ids: &[Option<String>], formulario_retirada: bool) -> String {
    let mut saida = String::from("<table id='tblProtocolosBlocos'>");
    let tem_oferta = ids.iter().any(Option::is_some);
    if let Some((inicio, fim)) = d.faixa {
        write!(
            saida,
            "<caption>Lista de Processos/Documentos ({} registros - {inicio} a {fim}):</caption>",
            d.total
        )
        .expect("escrever em String");
    } else {
        write!(
            saida,
            "<caption>Lista de Processos/Documentos ({} registros):</caption>",
            d.total
        )
        .expect("escrever em String");
    }
    if d.tipo == Tipo::Assinatura {
        saida.push_str(
            "<tr><th></th><th>Documento</th><th>Processo</th><th>Anotações</th><th>Tipo</th>",
        );
        if tem_oferta {
            saida.push_str("<th>Ações</th>");
        }
        saida.push_str("</tr>");
        for (posicao, i) in d.itens.iter().enumerate() {
            let id = ids.get(posicao).and_then(Option::as_deref);
            let checkbox = match (formulario_retirada, id) {
                (true, Some(id)) => retirar::checkbox(&d.numero, id, posicao),
                _ => "<input type='checkbox'>".into(),
            };
            let numero = i.documento.as_deref().unwrap_or("");
            write!(
                saida,
                "<tr><td>{checkbox}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td>",
                escapar(numero),
                escapar(&i.processo),
                escapar(&i.anotacoes),
                escapar(i.tipo.as_deref().unwrap_or(""))
            )
            .expect("escrever em String");
            if tem_oferta {
                saida.push_str("<td>");
                if let Some(id) = id {
                    saida.push_str(&anotar::link(&d.numero, id));
                    if formulario_retirada {
                        saida.push_str(&retirar::link(&d.numero, id, numero));
                    }
                }
                saida.push_str("</td>");
            }
            saida.push_str("</tr>");
        }
    } else {
        saida.push_str("<tr><th></th><th>Processo</th><th>Anotações</th>");
        if tem_oferta {
            saida.push_str("<th>Ações</th>");
        }
        saida.push_str("</tr>");
        for (posicao, i) in d.itens.iter().enumerate() {
            let id = ids.get(posicao).and_then(Option::as_deref);
            let checkbox = match (formulario_retirada, id) {
                (true, Some(id)) => retirar::checkbox(&d.numero, id, posicao),
                _ => "<input type='checkbox'>".into(),
            };
            let processo = match id {
                Some(id) => format!(
                    "<a href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=rel_bloco_protocolo_listar&amp;id_procedimento={id}&amp;id_bloco={}&amp;infra_hash={}'>{}</a>",
                    escapar(&d.numero),
                    crate::protocolo_sintetico::INFRA_HASH,
                    escapar(&i.processo),
                ),
                None => escapar(&i.processo),
            };
            write!(
                saida,
                "<tr><td>{checkbox}</td><td>{processo}</td><td>{}</td>",
                escapar(&i.anotacoes),
            )
            .expect("escrever em String");
            if tem_oferta {
                saida.push_str("<td>");
                if let Some(id) = id {
                    saida.push_str(&anotar::link(&d.numero, id));
                    if formulario_retirada {
                        saida.push_str(&retirar::link_processo(&d.numero, id, &i.processo));
                    }
                }
                saida.push_str("</td>");
            }
            saida.push_str("</tr>");
        }
    }
    saida.push_str("</table>");
    saida
}

fn html(
    d: &Detalhe,
    unidade: Option<&str>,
    ids: &[Option<String>],
    paginacao: Option<(usize, usize)>,
) -> String {
    let mut saida = String::from("<html><body>");
    if let Some(unidade) = unidade {
        write!(saida, "<a id='lnkInfraUnidade'>{}</a>", escapar(unidade))
            .expect("escrever em String");
    }
    let formulario = unidade.and_then(|_| ids.iter().cloned().collect::<Option<Vec<_>>>());
    if let Some(formulario) = formulario {
        let corpo = if d.total == 0 {
            "<label>Nenhum registro encontrado.</label>".into()
        } else {
            tabela(d, ids, true)
        };
        let mut form = retirar::formulario(&d.numero, &formulario, &corpo);
        if let Some((total, indice)) = paginacao {
            form = form.replace(
                "<input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='0'>",
                "",
            );
            let mut controles = String::new();
            crate::infra_paginacao::controles(&mut controles, total, indice);
            form = form.replacen("</form>", &format!("{controles}</form>"), 1);
        }
        saida.push_str(&form);
    } else if let Some((total, indice)) = paginacao {
        let action = escapar(&format!(
            "controlador.php?acao=rel_bloco_protocolo_listar&acao_origem=rel_bloco_protocolo_listar&id_bloco={}&infra_hash={}",
            d.numero,
            crate::protocolo_sintetico::INFRA_HASH
        ));
        write!(
            saida,
            "<form id='frmRelBlocoProtocoloLista' method='post' action='{action}'>"
        )
        .expect("escrever em String");
        saida.push_str(&tabela(d, ids, false));
        crate::infra_paginacao::controles(&mut saida, total, indice);
        saida.push_str("</form>");
    } else {
        saida.push_str(&tabela(d, ids, false));
    }
    if ids.iter().any(Option::is_some) {
        saida.push_str(
            "<script>function acaoAlterar(link) { infraAbrirJanelaModal(link,700,400); }</script>",
        );
    }
    saida.push_str("</body></html>");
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
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(numero) = parametro_unico(alvo, "id_bloco") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if numero.is_empty() || !numero.bytes().all(|b| b.is_ascii_digit()) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    // A URL observada não identifica o tipo. O número é sequência única da
    // instalação: basta uma lista o publicar, sem adivinhar assinatura.
    let mut tipo_encontrado = None;
    for tipo in [Tipo::Assinatura, Tipo::Interno, Tipo::Reuniao] {
        let Ok(paginas) = blocos::paginas_observadas(banco, instalacao, cenario, tipo) else {
            return Resposta::nova(Estado::DadosInsuficientes);
        };
        let mut achou_tipo = false;
        for num_pagina in paginas {
            let Ok(pagina) = blocos::ler_pagina(banco, instalacao, cenario, tipo, num_pagina)
            else {
                return Resposta::nova(Estado::DadosInsuficientes);
            };
            let Some(pagina) = pagina else {
                continue;
            };
            if pagina.linhas.iter().any(|linha| linha.numero == numero) {
                achou_tipo = true;
                break;
            }
        }
        if achou_tipo && tipo_encontrado.replace(tipo).is_some() {
            return Resposta::nova(Estado::DadosInsuficientes);
        }
    }
    let Some(tipo) = tipo_encontrado else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    match bloco_detalhe::ler(banco, instalacao, cenario, tipo, numero) {
        Ok(Some(detalhe)) => {
            let integral = escopo_documental::detalhe_integral(&detalhe);
            let paginavel = detalhe.total == detalhe.itens.len()
                && detalhe.itens.len() > crate::infra_paginacao::TAMANHO_PAGINA;
            if !paginavel && metodo != "GET" {
                return Resposta::nova(Estado::MetodoNaoPermitido);
            }
            let (detalhe_pagina, paginacao) = if paginavel {
                let Some(indice) =
                    crate::infra_paginacao::pagina_do_pedido(metodo, corpo, detalhe.total)
                else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                let (inicio, fim) = crate::infra_paginacao::intervalo(detalhe.total, indice);
                let pagina = Detalhe {
                    numero: detalhe.numero,
                    tipo: detalhe.tipo,
                    total: detalhe.total,
                    faixa: Some((inicio + 1, fim)),
                    itens: detalhe.itens[inicio..fim].to_vec(),
                };
                (pagina, Some((detalhe.total, indice)))
            } else {
                (detalhe, None)
            };
            let escopo = escopo_documental::Escopo {
                banco,
                instalacao,
                cenario,
                bloco: numero,
            };
            let unidade = integral.then(|| escopo.gerado_na_geradora()).flatten();
            let Some(unidade) = unidade else {
                return Resposta::html(html(&detalhe_pagina, None, &[], paginacao));
            };
            let ids = escopo.ids_das_linhas(&detalhe_pagina);
            Resposta::html(html(&detalhe_pagina, Some(&unidade), &ids, paginacao))
        }
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

// Hipótese sintética do Todos e dos cards PEN1: o corpo POST não foi capturado.
fn processo_aberto(
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<iesei::processos::ProcessoSimulado, Estado> {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Err(Estado::AcessoNegado);
    }
    let id = parametro_unico(alvo, "id_procedimento")
        .filter(|id| id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Estado::RequisicaoInvalida)?;
    let processo = iesei::processos::ler(banco, instalacao, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?
        .ok_or(Estado::DadosInsuficientes)?;
    let unidade = crate::processo_envio::unidade_da_sessao(banco, instalacao, cenario, &processo)?;
    if !processo.aberto_em.contains(&unidade) {
        return Err(Estado::AcessoNegado);
    }
    Ok(processo)
}

fn ofertas_processuais(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Result<Vec<(Tipo, blocos::Linha)>, Estado> {
    let mut ofertas = Vec::new();
    for tipo in [Tipo::Interno, Tipo::Reuniao] {
        let pagina = blocos::ler(banco, instalacao, cenario, tipo)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::DadosInsuficientes)?;
        ofertas.extend(
            pagina
                .linhas
                .into_iter()
                .filter(|linha| linha.estado == "Gerado")
                .map(|linha| (tipo, linha)),
        );
    }
    Ok(ofertas)
}

fn lupa_processual(ofertas: &[(Tipo, blocos::Linha)]) -> Resposta {
    let mut html = String::from(
        "<html><body><table id='tblBlocos'><tr><th></th><th>Número</th><th>Tipo</th><th>Grupo</th><th>Descrição</th></tr>",
    );
    for (tipo, linha) in ofertas {
        let rotulo = if *tipo == Tipo::Interno {
            "Interno"
        } else {
            "Reunião"
        };
        write!(
            html,
            "<tr><td><input type='radio' name='chkInfraItem' value='{}'></td><td>{}</td><td>{rotulo}</td><td></td><td>{}</td></tr>",
            escapar(&linha.numero),
            escapar(&linha.numero),
            escapar(&linha.descricao)
        )
        .expect("escrever em String");
    }
    html.push_str("</table></body></html>");
    Resposta::html(html)
}

/// Lupa e cadastro processuais, apenas na bancada reservada.
/// O cadastro deriva a identidade e o tipo do estado, não de um tipo enviado.
pub(crate) fn responder_inclusao_processual(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let acao = parametro_unico(alvo, "acao");
    match (acao, metodo) {
        (Some("bloco_selecionar_processo"), "GET")
        | (Some("rel_bloco_protocolo_cadastrar"), "POST") => {}
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    }
    let processo = match processo_aberto(alvo, banco, instalacao, cenario) {
        Ok(processo) => processo,
        Err(estado) => return Resposta::nova(estado),
    };
    let ofertas = match ofertas_processuais(banco, instalacao, cenario) {
        Ok(ofertas) => ofertas,
        Err(estado) => return Resposta::nova(estado),
    };
    if metodo == "GET" {
        return lupa_processual(&ofertas);
    }
    let campo = |nome| crate::documentos::campo_formulario_unico(corpo, nome);
    let (Some(numero), Some(texto)) = (campo("hdnIdBloco"), campo("txtBloco")) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if numero.is_empty() || !numero.bytes().all(|b| b.is_ascii_digit()) || texto != numero {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let encontrados: Vec<_> = ofertas
        .iter()
        .filter(|(_, linha)| linha.numero == numero)
        .collect();
    let [(tipo, _)] = encontrados.as_slice() else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match bloco_detalhe::incluir_processo(
        banco,
        instalacao,
        cenario,
        *tipo,
        &numero,
        &processo.numero,
    ) {
        Ok(true) => Resposta::redirecionar(format!(
            "controlador.php?acao=arvore_visualizar&id_procedimento={}&id_bloco={numero}&infra_hash={}",
            processo.id,
            crate::protocolo_sintetico::INFRA_HASH
        )),
        Ok(false) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Complementa a tela do nó, sem apagar as ações de outras capacidades.
/// A action do formulário nasce do script, como na hipótese do Todos.
pub(crate) fn complementar_tela_processual(
    mut resposta: Resposta,
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if metodo != "GET"
        || resposta.estado != Estado::Ok
        || parametro_unico(alvo, "id_documento").is_some()
        || resposta.corpo.contains("frmVisualizar")
        || !resposta.corpo.contains("</body>")
    {
        return resposta;
    }
    let Ok(processo) = processo_aberto(alvo, banco, instalacao, cenario) else {
        return resposta;
    };
    if !matches!(
        ofertas_processuais(banco, instalacao, cenario),
        Ok(ofertas) if !ofertas.is_empty()
    ) {
        return resposta;
    }
    let id = escapar(&processo.id);
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let formulario = format!(
        r#"<form id="frmVisualizar" method="post">
<input type="text" name="txtBloco" id="txtBloco" value="">
<input type="hidden" name="hdnIdBloco" id="hdnIdBloco" value="">
</form>
<script>
objLupaBloco = new infraLupaText('txtBloco','hdnIdBloco','controlador.php?acao=bloco_selecionar_processo&tipo_selecao=1&id_object=objLupaBloco&id_procedimento={id}&infra_hash={hash}');
objLupaBloco.finalizarSelecao = function(){{
    document.getElementById('frmVisualizar').action = 'controlador.php?acao=rel_bloco_protocolo_cadastrar&acao_origem=arvore_visualizar&id_procedimento={id}&arvore=1&infra_hash={hash}';
    document.getElementById('frmVisualizar').submit();
}}
</script>"#
    );
    resposta.corpo = resposta
        .corpo
        .replacen("</body>", &format!("{formulario}</body>"), 1);
    resposta
}
