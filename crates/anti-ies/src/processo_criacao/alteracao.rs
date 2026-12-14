use super::{HASH, assuntos_pen3, campo_unico, campos_do_formulario_com_codificacao};
use crate::{Estado, Resposta};
use iesei::criacao_processo::Criado;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

/// Hipótese sintética: valida o corpo contra o cadastro persistido e altera
/// apenas um campo ou os dois textos juntos. Não substitui outras associações.
pub(super) fn alterar_cadastro(
    alvo_url: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
) -> Resposta {
    let pen3 = assuntos_pen3::da_instalacao(instalacao);
    let Some(campos) = campos_do_formulario_com_codificacao(corpo, pen3) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(especificacao) = campo_unico(&campos, "txtDescricao") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(observacao) = campo_unico(&campos, "txaObservacoes") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let assuntos = criado
        .assuntos
        .iter()
        .map(|a| format!("{}±{}", a.id, a.rotulo))
        .collect::<Vec<_>>()
        .join("¥");
    if pen3 {
        let Some(pedido) = campo_unico(&campos, "hdnAssuntos") else {
            return Resposta::nova(Estado::RequisicaoInvalida);
        };
        if criado.nivel != 0
            || assuntos == pedido
            || !criado.interessados.is_empty()
            || !criado.observacoes.is_empty()
            || !assuntos_pen3::confere_envio(&campos, criado, &assuntos, pedido)
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return super::assuntos::alterar(banco, instalacao, cenario, criado, &assuntos, pedido);
    }
    let interessados = criado
        .interessados
        .iter()
        .map(|i| format!("{}±{}", i.id, i.nome))
        .collect::<Vec<_>>()
        .join("¥");
    // Comparação pelo wire; a especificação não regrava a observação bruta.
    let observacoes = criado
        .observacoes
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\r\n");
    let (Some(id_tipo), Some(flag @ ("1" | "2"))) = (
        campo_unico(&campos, "hdnIdTipoProcedimento"),
        campo_unico(&campos, "hdnFlagProcedimentoCadastro"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    for (nome, esperado) in [
        ("hdnIdProcedimento", criado.id_procedimento.as_str()),
        ("hdnProtocoloFormatado", criado.nup.as_str()),
        ("selTipoProcedimento", id_tipo),
        ("hdnSinIndividual", "N"),
        ("hdnDtaGeracao", "01/01/2026"),
    ] {
        if campo_unico(&campos, nome) != Some(esperado) {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
    }
    if especificacao.chars().any(char::is_control) || especificacao.encode_utf16().count() > 250 {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let mudou_especificacao = especificacao != criado.especificacao;
    let mudou_observacao = observacao != observacoes;
    let Some(interessados_pedidos) = campo_unico(&campos, "hdnInteressadosProcedimento") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Some(assuntos_pedidos) = campo_unico(&campos, "hdnAssuntos") else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let alvo = match (
        campo_unico(&campos, "rdoNivelAcesso"),
        campo_unico(&campos, "selHipoteseLegal"),
    ) {
        (Some("0"), Some("null")) => (0, None, None),
        (Some("1"), Some(id)) => {
            let Some(nome) = super::hipotese::nome(id) else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            (1, Some(id), Some(nome))
        }
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    let Ok(prio_alvo) =
        super::prioridade::resolver_enviada(campo_unico(&campos, "selTipoPrioridade"))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let mudou_prioridade = prio_alvo
        .map(|(id, n)| (Some(id), Some(n)))
        .unwrap_or((None, None))
        != (
            criado.prioridade_id.as_deref(),
            criado.prioridade_nome.as_deref(),
        );
    let mudou_nivel = alvo
        != (
            criado.nivel,
            criado.hipotese_id.as_deref(),
            criado.hipotese_nome.as_deref(),
        );
    let mudou_assuntos = assuntos_pedidos != assuntos;
    let mudou_interessados = interessados_pedidos != interessados;
    let mudou_tipo = id_tipo != criado.id_tipo;
    if flag == "2" && instalacao.url_base() == "https://sei.test/sei" {
        let dimensoes = usize::from(mudou_tipo)
            + usize::from(mudou_especificacao)
            + usize::from(mudou_observacao)
            + usize::from(mudou_nivel)
            + usize::from(mudou_prioridade)
            + usize::from(mudou_assuntos)
            + usize::from(mudou_interessados);
        let eh_par_legado = (dimensoes == 2 && mudou_especificacao && mudou_observacao)
            || (dimensoes == 2 && mudou_tipo && mudou_especificacao);
        let eh_composta_assunto = mudou_assuntos
            && !super::assuntos::eh_mutacao_unitaria(criado, &assuntos, assuntos_pedidos);
        let eh_composta_interessado = mudou_interessados
            && super::interessados::acrescimo(&interessados, interessados_pedidos).is_none()
            && !eh_retirada_unitaria_interessado(criado, interessados_pedidos);
        if (dimensoes > 1 && !eh_par_legado)
            || eh_composta_assunto
            || eh_composta_interessado
            || mudou_prioridade
        {
            return super::composta::alterar(
                alvo_url,
                banco,
                instalacao,
                cenario,
                criado,
                &super::composta::Pedido {
                    id_tipo,
                    especificacao,
                    observacao,
                    nivel: alvo,
                    prioridade: prio_alvo,
                    assuntos: assuntos_pedidos,
                    interessados: interessados_pedidos,
                },
            );
        }
    }
    if flag == "1" || mudou_tipo {
        if instalacao.url_base() != "https://sei.test/sei"
            || id_tipo == criado.id_tipo
            || (flag == "1" && mudou_especificacao)
            || mudou_observacao
            || mudou_assuntos
            || mudou_interessados
            || mudou_nivel
        {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return alterar_tipo(
            alvo_url,
            banco,
            instalacao,
            cenario,
            criado,
            (id_tipo, flag, especificacao),
        );
    }
    if mudou_nivel {
        if mudou_especificacao || mudou_observacao || mudou_assuntos || mudou_interessados {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return super::hipotese::alterar(banco, instalacao, cenario, criado, alvo);
    }
    // Mutações restritas são hipótese exclusiva da bancada.
    if criado.nivel != 0 && instalacao.url_base() != "https://sei.test/sei" {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if mudou_assuntos {
        if mudou_especificacao || mudou_observacao || mudou_interessados {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        return super::assuntos::alterar(
            banco,
            instalacao,
            cenario,
            criado,
            &assuntos,
            assuntos_pedidos,
        );
    }
    if mudou_interessados {
        if mudou_especificacao || mudou_observacao {
            return Resposta::nova(Estado::RequisicaoInvalida);
        }
        if let Some((id, nome)) =
            super::interessados::acrescimo(&interessados, interessados_pedidos)
        {
            return super::interessados::incluir(banco, instalacao, cenario, criado, id, nome);
        }
        return retirar_interessado(
            alvo_url,
            banco,
            instalacao,
            cenario,
            criado,
            interessados_pedidos,
        );
    }
    let (sql, valor) = match (mudou_especificacao, mudou_observacao) {
        (true, false) => (
            "UPDATE processo_criado SET especificacao=?1
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4
               AND especificacao=?5 AND observacoes=?6 AND nivel=?7
               AND hipotese_id IS ?8 AND hipotese_nome IS ?9 AND id_tipo=?10",
            especificacao,
        ),
        (false, true) => (
            "UPDATE processo_criado SET observacoes=?1
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4
               AND especificacao=?5 AND observacoes=?6 AND nivel=?7
               AND hipotese_id IS ?8 AND hipotese_nome IS ?9 AND id_tipo=?10",
            observacao,
        ),
        (true, true) if instalacao.url_base() == "https://sei.test/sei" => (
            "UPDATE processo_criado SET especificacao=?1, observacoes=?11
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4
               AND especificacao=?5 AND observacoes=?6 AND nivel=?7
               AND hipotese_id IS ?8 AND hipotese_nome IS ?9 AND id_tipo=?10",
            especificacao,
        ),
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    };
    if mudou_observacao
        && observacao
            != observacao
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .replace('\n', "\r\n")
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let origem = instalacao.url_base();
    let parametros = rusqlite::params![
        valor,
        origem,
        cenario,
        criado.id_procedimento,
        criado.especificacao,
        criado.observacoes,
        criado.nivel,
        criado.hipotese_id,
        criado.hipotese_nome,
        criado.id_tipo,
        observacao
    ];
    let parametros = if mudou_especificacao && mudou_observacao {
        parametros
    } else {
        &parametros[..10]
    };
    match banco.execute(sql, parametros) {
        Ok(1) if especificacao == "Forçar fallback da releitura" => {
            redirecionar_para_arvore(alvo_url, "999")
        }
        Ok(1) => redirecionar_para_arvore(alvo_url, &criado.id_procedimento),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Hipótese: o novo wire é a lista anterior sem todas as ocorrências de um ID.
/// Não aceita inclusão, reordenação, alteração de rótulo ou dois IDs distintos.
fn retirar_interessado(
    alvo_url: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    pedido: &str,
) -> Resposta {
    let mut candidatos = criado.interessados.iter().filter(|alvo| {
        criado
            .interessados
            .iter()
            .filter(|i| i.id != alvo.id)
            .map(|i| format!("{}±{}", i.id, i.nome))
            .collect::<Vec<_>>()
            .join("¥")
            == pedido
    });
    let Some(alvo) = candidatos.next() else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if candidatos.any(|outro| outro.id != alvo.id) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let quantidade = criado
        .interessados
        .iter()
        .filter(|i| i.id == alvo.id)
        .count();
    match banco.execute(
        "DELETE FROM processo_criado_interessado WHERE id_interessado=?1
         AND id_processo IN (SELECT p.id FROM processo_criado p
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4 AND nivel=?7
               AND especificacao=?5 AND observacoes=?6
               AND hipotese_id IS ?8 AND hipotese_nome IS ?9 AND id_tipo=?10
               AND (SELECT COUNT(*) FROM processo_criado_interessado i
                    WHERE i.id_processo=p.id AND i.id_interessado=?1)=?11)",
        rusqlite::params![
            alvo.id,
            instalacao.url_base(),
            cenario,
            criado.id_procedimento,
            criado.especificacao,
            criado.observacoes,
            criado.nivel,
            criado.hipotese_id,
            criado.hipotese_nome,
            criado.id_tipo,
            quantidade as i64
        ],
    ) {
        Ok(n) if n == quantidade => redirecionar_para_arvore(alvo_url, &criado.id_procedimento),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Recarga sintética sem mutação; salvar altera tipo e especificação juntos.
fn alterar_tipo(
    alvo_url: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    criado: &Criado,
    (id_tipo, flag, especificacao): (&str, &str, &str),
) -> Resposta {
    use iesei::criacao_processo;
    let tipo = match criacao_processo::consultar(banco, instalacao, cenario, id_tipo) {
        Ok(Some(tipo)) => tipo,
        Ok(None) => return Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    };
    if flag == "1" {
        let tipos = match criacao_processo::listar(banco, instalacao, cenario) {
            Ok(Some(tipos)) => tipos,
            _ => return Resposta::nova(Estado::DadosInsuficientes),
        };
        let mut recarregado = criado.clone();
        recarregado.id_tipo = tipo.id;
        recarregado.tipo = tipo.nome;
        let contexto = super::escopo::do_alvo(alvo_url)
            .map_or_else(String::new, super::escopo::Escopo::query_html);
        return super::propriedades_html_com_contexto(&recarregado, &tipos, &contexto);
    }
    let alterado = if especificacao == criado.especificacao {
        banco.execute(
            "UPDATE processo_criado SET id_tipo=?1
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4 AND id_tipo=?5
               AND EXISTS (SELECT 1 FROM tipo_processo_simulado
                           WHERE origem=?2 AND cenario=?3 AND id_tipo=?1)",
            rusqlite::params![
                id_tipo,
                instalacao.url_base(),
                cenario,
                criado.id_procedimento,
                criado.id_tipo
            ],
        )
    } else {
        banco.execute(
            "UPDATE processo_criado SET id_tipo=?1, especificacao=?6
             WHERE origem=?2 AND cenario=?3 AND id_procedimento=?4 AND id_tipo=?5
               AND especificacao=?7 AND observacoes=?8 AND nivel=?9
               AND hipotese_id IS ?10 AND hipotese_nome IS ?11
               AND EXISTS (SELECT 1 FROM tipo_processo_simulado
                           WHERE origem=?2 AND cenario=?3 AND id_tipo=?1)",
            rusqlite::params![
                id_tipo,
                instalacao.url_base(),
                cenario,
                criado.id_procedimento,
                criado.id_tipo,
                especificacao,
                criado.especificacao,
                criado.observacoes,
                criado.nivel,
                criado.hipotese_id,
                criado.hipotese_nome
            ],
        )
    };
    match alterado {
        Ok(1) => redirecionar_para_arvore(alvo_url, &criado.id_procedimento),
        Ok(_) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(super) fn redirecionar_para_arvore(alvo_url: &str, id: &str) -> Resposta {
    let contexto = match (
        crate::parametro_unico(alvo_url, "infra_sistema"),
        crate::parametro_unico(alvo_url, "infra_unidade_atual"),
    ) {
        (Some(sistema), Some(unidade))
            if [sistema, unidade].into_iter().all(|valor| {
                !valor.is_empty() && valor.bytes().all(|byte| byte.is_ascii_digit())
            }) =>
        {
            format!("&infra_sistema={sistema}&infra_unidade_atual={unidade}")
        }
        _ => String::new(),
    };
    Resposta::redirecionar(format!(
        "controlador.php?acao=arvore_visualizar&acao_origem=procedimento_alterar&id_procedimento={id}{contexto}&infra_hash={HASH}"
    ))
}

fn eh_retirada_unitaria_interessado(criado: &Criado, pedido: &str) -> bool {
    criado.interessados.iter().any(|alvo| {
        criado
            .interessados
            .iter()
            .filter(|i| i.id != alvo.id)
            .map(|i| format!("{}±{}", i.id, i.nome))
            .collect::<Vec<_>>()
            .join("¥")
            == pedido
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use iesei::criacao_processo::{TipoDeProcesso, criar, ler_criado, registrar};

    #[test]
    fn retirada_interessado_recusa_contagem_desatualizada_sem_mutacao() {
        let banco = Connection::open_in_memory().unwrap();
        iesei::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cenario = "contagem";
        let tipo = TipoDeProcesso {
            id: "12".into(),
            nome: "Ensaio".into(),
            id_assunto: "21".into(),
            assunto: "000.01 - Assunto de Ensaio".into(),
        };
        registrar(&banco, &instalacao, cenario, &tipo).unwrap();
        let criado = criar(&banco, &instalacao, cenario, &tipo.id, "Cadastro", "ORIGEM").unwrap();
        banco
            .execute(
                "INSERT INTO processo_criado_interessado (id_processo,posicao,id_interessado,nome)
                 SELECT p.id, x.posicao, '022', 'Entidade'
                 FROM processo_criado p CROSS JOIN (SELECT 0 AS posicao UNION ALL SELECT 1) x
                 WHERE p.id_procedimento=?1",
                [&criado.id_procedimento],
            )
            .unwrap();
        let ler = || {
            ler_criado(&banco, &instalacao, cenario, &criado.id_procedimento)
                .unwrap()
                .unwrap()
        };
        let foto = ler();
        banco
            .execute(
                "DELETE FROM processo_criado_interessado WHERE posicao=1
                 AND id_processo IN (SELECT id FROM processo_criado WHERE id_procedimento=?1)",
                [&criado.id_procedimento],
            )
            .unwrap();
        let antes = ler();
        let resposta = retirar_interessado("", &banco, &instalacao, cenario, &foto, "");
        assert_eq!(resposta.estado, Estado::RequisicaoInvalida);
        assert_eq!(ler(), antes);
        let resposta = retirar_interessado("", &banco, &instalacao, cenario, &antes, "");
        assert_eq!(resposta.estado, Estado::Redirecionamento);
        let mut esperado = antes;
        esperado.interessados.clear();
        assert_eq!(ler(), esperado);
    }
}
