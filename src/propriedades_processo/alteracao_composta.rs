//! Alteração cadastral composta e múltiplas associações de `ies processo alterar` (#877).
use super::*;
use crate::propriedades_processo::Interessado;
use crate::propriedades_processo::prioridade;
use crate::propriedades_processo::tela::{
    self, EdicaoDePares, pares_de_alteracao_composta, tipo_oferecido,
};

pub(super) struct PedidoComposto<'a> {
    pub(super) especificacao: Option<&'a str>,
    pub(super) observacao: Option<&'a str>,
    pub(super) retirar_interessados: &'a [String],
    pub(super) incluir_interessados: &'a [String],
    pub(super) incluir_assuntos: &'a [String],
    pub(super) retirar_assuntos: &'a [String],
    pub(super) tipo: Option<&'a str>,
    pub(super) nivel_texto: Option<&'a str>,
    pub(super) prioridade: Option<Option<&'a str>>,
}

#[derive(Debug, serde::Serialize)]
pub(super) struct EstadoCadastral {
    pub(super) tipo: String,
    pub(super) especificacao: String,
    pub(super) observacao: String,
    pub(super) nivel: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) prioridade: Option<String>,
    pub(super) interessados: Vec<String>,
    pub(super) assuntos: Vec<String>,
}

pub(super) struct ResultadoComposto {
    pub(super) id: String,
    pub(super) anterior: EstadoCadastral,
    pub(super) pedido: EstadoCadastral,
    pub(super) desfecho: DesfechoAlteracao,
    pub(super) requisicoes: u8,
}

fn estado_cadastral(props: &PropriedadesLidas) -> EstadoCadastral {
    EstadoCadastral {
        tipo: format!("{}#{}", props.id_tipo, props.tipo),
        especificacao: props.especificacao.clone(),
        observacao: normalizar_quebras(&props.observacoes),
        nivel: nivel::anterior(props),
        prioridade: props
            .id_prioridade
            .as_ref()
            .zip(props.prioridade.as_ref())
            .map(|(id, nome)| format!("{id}#{nome}")),
        interessados: props
            .interessados
            .iter()
            .map(|i| format!("{}#{}", i.id, i.nome))
            .collect(),
        assuntos: props
            .assuntos
            .iter()
            .map(|a| format!("{}#{} - {}", a.id, a.codigo, a.descricao))
            .collect(),
    }
}

fn igual_cadastral(a: &PropriedadesLidas, b: &PropriedadesLidas) -> bool {
    a.id_tipo == b.id_tipo
        && a.tipo == b.tipo
        && a.especificacao == b.especificacao
        && a.interessados == b.interessados
        && a.assuntos == b.assuntos
        && normalizar_quebras(&a.observacoes) == normalizar_quebras(&b.observacoes)
        && a.nivel_de_acesso == b.nivel_de_acesso
        && a.id_hipotese_legal == b.id_hipotese_legal
        && a.hipotese_legal == b.hipotese_legal
        && a.id_prioridade == b.id_prioridade
        && a.prioridade == b.prioridade
}

fn aplicar_edicao(
    base: &PropriedadesLidas,
    pedido: &PedidoComposto<'_>,
    tipo_resolvido: Option<(&str, &str)>,
    prioridade_resolvida: Option<Option<(&str, &str)>>,
    incluir_interessados: &[(String, String)],
    incluir_assuntos: &[(String, String)],
) -> Result<PropriedadesLidas, ErroAlterar> {
    let mut esperado = base.clone();
    if let Some((id_tipo, nome_tipo)) = tipo_resolvido {
        id_tipo.clone_into(&mut esperado.id_tipo);
        nome_tipo.clone_into(&mut esperado.tipo);
    }
    if let Some(prio_opt) = prioridade_resolvida {
        match prio_opt {
            Some((id_p, nome_p)) => {
                esperado.id_prioridade = Some(id_p.to_owned());
                esperado.prioridade = Some(nome_p.to_owned());
            }
            None => {
                esperado.id_prioridade = None;
                esperado.prioridade = None;
            }
        }
    }
    if let Some(especificacao) = pedido.especificacao {
        especificacao.clone_into(&mut esperado.especificacao);
    }
    if let Some(observacao) = pedido.observacao {
        observacao.clone_into(&mut esperado.observacoes);
    }
    if !pedido.retirar_interessados.is_empty() {
        esperado
            .interessados
            .retain(|i| !pedido.retirar_interessados.iter().any(|id| id == &i.id));
    }
    for (id, nome) in incluir_interessados {
        if !esperado.interessados.iter().any(|i| &i.id == id) {
            esperado.interessados.push(Interessado {
                id: id.clone(),
                nome: espacos(nome),
            });
        }
    }
    if !pedido.retirar_assuntos.is_empty() {
        esperado
            .assuntos
            .retain(|a| !pedido.retirar_assuntos.iter().any(|id| id == &a.id));
    }
    for (id, rotulo) in incluir_assuntos {
        if !esperado.assuntos.iter().any(|a| &a.id == id) {
            esperado
                .assuntos
                .push(tela::assunto_de_opcao(id, &espacos(rotulo))?);
        }
    }
    if esperado.assuntos.is_empty() {
        return Err(ErroAlterar::UltimoAssunto);
    }
    if let Some(nt) = pedido.nivel_texto {
        nivel::atualizar(&mut esperado, nt)?;
    }
    Ok(esperado)
}

struct PlanoDePares<'a> {
    pedido: &'a PedidoComposto<'a>,
    especificacao: &'a str,
    prioridade: Option<Option<&'a str>>,
    incluir_interessados: &'a [(String, String)],
    incluir_assuntos: &'a [(String, String)],
}

fn preparar_composta(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    id: &str,
    unidade: Option<&str>,
    plano: &PlanoDePares<'_>,
) -> Result<SubmissaoDerivada, ErroAlterar> {
    let nivel_pares = if let Some(nt) = plano.pedido.nivel_texto {
        let tem_placeholder = nivel::conferir_controles(tela.html, nt)?;
        let (valor_radio, hipotese) = nivel::alvo(nt)?;
        Some((
            valor_radio.to_owned(),
            hipotese.map(|(h_id, _)| h_id.to_owned()),
            tem_placeholder,
        ))
    } else {
        None
    };
    let pares = pares_de_alteracao_composta(
        tela.html,
        &EdicaoDePares {
            especificacao: plano.especificacao,
            observacao: plano.pedido.observacao,
            retirar_interessados: plano.pedido.retirar_interessados,
            incluir_interessados: plano.incluir_interessados,
            incluir_assuntos: plano.incluir_assuntos,
            retirar_assuntos: plano.pedido.retirar_assuntos,
            nivel: nivel_pares
                .as_ref()
                .map(|(rv, hid, tp)| (rv.as_str(), hid.as_deref(), *tp)),
            prioridade: plano.prioridade,
        },
    )?;
    let refs: Vec<_> = pares.iter().map(|(n, v)| (*n, v.as_str())).collect();
    let submissao = derivar_submissao(&ALTERAR_CADASTRO, instalacao, tela, unidade, &refs)?;
    let action = submissao
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .ok_or(ErroAlterar::ActionForaDaInstalacao)?;
    conferir_endereco_relativo(instalacao, action, AcaoDoSei::ProcedimentoAlterar, id)?;
    Ok(submissao)
}

pub(super) fn executar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    pedido: &PedidoComposto<'_>,
    confirmar: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<ResultadoComposto, ErroAlterar> {
    if confirmar {
        exigir_origem_de_confirmacao(sessao.origem, Campo::Especificacao)?;
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroAlterar::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let (aberto, acoes) =
        abrir_para_escrever(sessao, &leitura(numero, unidade, true), indice, &mut rede)?;
    let id = aberto.arvore.processo.id;
    let link = ler_link_das_propriedades(&instalacao, &acoes.html_da_arvore, &id)?
        .filter(|link| link.fonte == FonteDasPropriedades::Alterar)
        .ok_or(ErroAlterar::AlteracaoNaoOferecida)?;
    let (html, mime) = obter_tela(&mut rede, &acoes.cookie, link.as_str())?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
        .ok_or(ErroAlterar::CharsetNaoSuportado)?;
    let tela = TelaServida {
        url: link.as_str(),
        html: &html,
        codificacao,
    };
    let antes = ler_propriedades(
        tela.html,
        numero.as_str(),
        &id,
        FonteDasPropriedades::Alterar,
    )?;

    let tipo_resolvido = if let Some(nome_tipo) = pedido.tipo {
        let escolhido =
            tipo_oferecido(tela.html, nome_tipo).ok_or(ErroAlterar::TipoNaoOferecidoOuAmbiguo)?;
        let (id_t, nome_t) = escolhido
            .split_once('#')
            .ok_or(ErroPropriedades::TipoDoProcessoInconsistente)?;
        Some((id_t.to_owned(), nome_t.to_owned()))
    } else {
        None
    };

    if let Some(nt) = pedido.nivel_texto {
        nivel::consultar(&mut rede, &instalacao, &tela, &acoes.cookie, nt)?;
    }

    let mut incluir_int_resolvidos: Vec<(String, String)> = Vec::new();
    for nome in pedido.incluir_interessados {
        let mut consultas = 0;
        let mut contatos = crate::processo_criar_interessados::resolver(
            &mut rede,
            &instalacao,
            &tela,
            &acoes.cookie,
            std::slice::from_ref(nome),
            &mut consultas,
        )?;
        let (id_i, nome_i) = contatos
            .pop()
            .ok_or(crate::processo_criar_interessados::ErroInteressado::NaoOferecido)?;
        if pedido.retirar_interessados.iter().any(|r| r == &id_i) {
            return Err(ErroAlterar::InteressadoEmInclusaoERetirada);
        }
        if !incluir_int_resolvidos.iter().any(|(i, _)| i == &id_i) {
            incluir_int_resolvidos.push((id_i, nome_i));
        }
    }

    let mut incluir_ass_resolvidos: Vec<(String, String)> = Vec::new();
    for codigo in pedido.incluir_assuntos {
        let (id_a, rotulo_a) =
            assunto::resolver(&mut rede, &instalacao, &tela, &acoes.cookie, codigo)?;
        if pedido.retirar_assuntos.iter().any(|r| r == &id_a) {
            return Err(ErroAlterar::AssuntoEmInclusaoERetirada);
        }
        if !incluir_ass_resolvidos.iter().any(|(i, _)| i == &id_a) {
            incluir_ass_resolvidos.push((id_a, rotulo_a));
        }
    }

    for id_ret in pedido.retirar_assuntos {
        if !antes.assuntos.iter().any(|a| &a.id == id_ret) {
            return Err(ErroAlterar::AssuntoAusente);
        }
        if assunto::assunto_bloqueado_na_tela(tela.html, id_ret) {
            return Err(ErroAlterar::RemocaoDeAssuntoProtegida);
        }
    }

    let prioridade_resolvida = match pedido.prioridade {
        Some(Some(pedida)) => {
            let r = prioridade::resolver(tela.html, pedida)?;
            Some(Some((r.id, r.nome)))
        }
        Some(None) => {
            prioridade::conferir_limpeza(tela.html)?;
            Some(None)
        }
        None => None,
    };

    let mut esperado = aplicar_edicao(
        &antes,
        pedido,
        tipo_resolvido
            .as_ref()
            .map(|(i, n)| (i.as_str(), n.as_str())),
        prioridade_resolvida
            .as_ref()
            .map(|opt| opt.as_ref().map(|(i, n)| (i.as_str(), n.as_str()))),
        &incluir_int_resolvidos,
        &incluir_ass_resolvidos,
    )?;

    let necessaria = !igual_cadastral(&antes, &esperado);
    let publico = antes.nivel_de_acesso == crate::propriedades_processo::NivelDeAcesso::Publico
        && antes.id_hipotese_legal.is_none();
    let restrito = antes.nivel_de_acesso == crate::propriedades_processo::NivelDeAcesso::Restrito
        && antes.id_hipotese_legal.is_some()
        && antes.hipotese_legal.is_some();
    if confirmar && pedido.nivel_texto.is_none() && !publico && !restrito {
        return Err(ErroAlterar::CadastroForaDoPerfilSintetico);
    }

    let mut reconciliado_por_leitura = false;
    if confirmar && necessaria {
        let mut prio_final = prioridade_resolvida
            .as_ref()
            .map(|o| o.as_ref().map(|(id_p, _)| id_p.clone()));
        let submissao = if let Some((ref novo_id_tipo, ref novo_nome_tipo)) = tipo_resolvido
            && novo_id_tipo != &antes.id_tipo
        {
            let escolhido = format!("{novo_id_tipo}#{novo_nome_tipo}");
            let (_, recarga_post) = preparar(
                &instalacao,
                &tela,
                numero.as_str(),
                &id,
                Campo::Tipo,
                &escolhido,
                aberto.unidade.as_deref(),
            )?;
            let mut esperado_recarga = antes.clone();
            novo_id_tipo.clone_into(&mut esperado_recarga.id_tipo);
            novo_nome_tipo.clone_into(&mut esperado_recarga.tipo);
            let recarregada = recarga::recarregar_tela(
                sessao,
                &mut rede,
                recarga_post,
                (numero.as_str(), &id),
                &esperado_recarga,
            )?;
            for id_ret in pedido.retirar_assuntos {
                if assunto::assunto_bloqueado_na_tela(&recarregada.html, id_ret) {
                    return Err(ErroAlterar::RemocaoDeAssuntoProtegida);
                }
            }
            let prio_recarga = match pedido.prioridade {
                Some(Some(pedida)) => {
                    let r = prioridade::resolver(&recarregada.html, pedida)?;
                    prio_final = Some(Some(r.id.clone()));
                    Some(Some((r.id, r.nome)))
                }
                Some(None) => {
                    prioridade::conferir_limpeza(&recarregada.html)?;
                    prio_final = Some(None);
                    Some(None)
                }
                None => None,
            };
            esperado = aplicar_edicao(
                &recarregada.propriedades,
                pedido,
                None,
                prio_recarga
                    .as_ref()
                    .map(|opt| opt.as_ref().map(|(i, n)| (i.as_str(), n.as_str()))),
                &incluir_int_resolvidos,
                &incluir_ass_resolvidos,
            )?;
            let tela_recarregada = TelaServida {
                url: &recarregada.url,
                html: &recarregada.html,
                codificacao: recarregada.codificacao,
            };
            let plano = PlanoDePares {
                pedido,
                especificacao: &esperado.especificacao,
                prioridade: prio_final.as_ref().map(|o| o.as_deref()),
                incluir_interessados: &incluir_int_resolvidos,
                incluir_assuntos: &incluir_ass_resolvidos,
            };
            preparar_composta(
                &instalacao,
                &tela_recarregada,
                &id,
                aberto.unidade.as_deref(),
                &plano,
            )?
        } else {
            let plano = PlanoDePares {
                pedido,
                especificacao: &esperado.especificacao,
                prioridade: prio_final.as_ref().map(|o| o.as_deref()),
                incluir_interessados: &incluir_int_resolvidos,
                incluir_assuntos: &incluir_ass_resolvidos,
            };
            preparar_composta(&instalacao, &tela, &id, aberto.unidade.as_deref(), &plano)?
        };
        reconciliado_por_leitura = releitura::enviar_e_reler(
            releitura::ContextoDaLeitura {
                sessao,
                numero,
                unidade,
                id: &id,
                indice,
                rede: &mut rede,
            },
            submissao,
            &esperado,
            acoes.trabalho_observado.as_deref(),
            &acoes.cookie,
        )?;
    }

    let desfecho = match (confirmar, necessaria) {
        (false, _) => DesfechoAlteracao::Previa { necessaria },
        (true, false) => DesfechoAlteracao::SemMudanca,
        (true, true) => DesfechoAlteracao::Alterado {
            reconciliado_por_leitura,
        },
    };
    Ok(ResultadoComposto {
        id,
        anterior: estado_cadastral(&antes),
        pedido: estado_cadastral(&esperado),
        desfecho,
        requisicoes: rede.feitas(),
    })
}
