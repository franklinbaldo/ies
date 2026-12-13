//! `ies processo buscar TERMO [--pagina N]` (contracts/cli/processo-buscar.md):
//! valida o termo (saída 2 antes de ler a configuração), lê os arquivos
//! privados da sessão e publica a resposta observada da pesquisa Web.
use crate::colheita_do_controle::Colheita;
use crate::indice_local::{self, IndiceLocal};
use crate::pesquisa_web::alvo::EmProcessos;
use crate::pesquisa_web::continuacao::Opcoes as OpcoesDeContinuacao;
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::filtros::FiltrosDaPesquisa;
use crate::pesquisa_web::fluxo::todas::{BuscaTodasRealizada, buscar_todas};
use crate::pesquisa_web::fluxo::{
    BuscaRealizada, ContatoSelecionado, PedidoDeBusca, SessaoDaBusca, buscar_continuando,
};
use crate::pesquisa_web::resposta::RespostaDaPesquisa;
use crate::processo::NumeroProcesso;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao, configuracao, relogin_cli, transporte};
use serde_json::{Value, json};

/// Opções de leitura de `ies processo NUP` que não combinam com `buscar`.
fn opcoes_de_leitura_presentes(comando: &Processo) -> bool {
    comando.numero.is_some()
        || comando.sem_documentos
        || comando.sem_marcadores
        || comando.sem_andamentos
        || comando.sem_propriedades
        || comando.ids_propriedades
        || comando.andamentos_completos
}

/// O JSON da resposta observada; nunca HTML, links, cookies ou `infra_hash`.
#[cfg(test)]
pub(crate) fn json_da_busca(termo: &str, busca: &BuscaRealizada) -> Value {
    json_da_resposta(
        termo,
        &busca.unidade,
        &busca.resposta,
        busca.contato_resolvido.as_ref(),
        busca.contato_avancado.as_ref(),
        usize::from(busca.requisicoes),
    )
}

fn json_da_resposta(
    termo: &str,
    unidade: &str,
    resposta: &RespostaDaPesquisa,
    contato_resolvido: Option<&(String, String)>,
    contato_avancado: Option<&ContatoSelecionado>,
    requisicoes: usize,
) -> Value {
    let mut valor = json!({
        "termo": termo,
        "unidade": unidade,
        "origem": "web",
        "requisicoes": requisicoes,
    });
    let extra = match resposta {
        // O 302 só traz o identificador interno: nenhum número é inventado.
        RespostaDaPesquisa::ProcessoUnico { id } => json!({
            "resultado": "processo_unico",
            "processo": {"id": id.as_str()},
        }),
        RespostaDaPesquisa::Lista(lista) => json!({
            "resultado": "lista",
            "total_declarado": lista.total_declarado,
            "faixa_observada": {"inicio": lista.faixa.inicio, "fim": lista.faixa.fim},
            "linhas_ausentes_da_faixa": lista.linhas_ausentes_da_faixa,
            "processos": lista
                .processos
                .iter()
                .map(|p| json!({"numero": p.numero.as_str()}))
                .collect::<Vec<_>>(),
        }),
        // Resposta observada para esta conta/unidade, não inexistência.
        RespostaDaPesquisa::SemResultado => json!({
            "resultado": "sem_resultado",
            "total_declarado": 0,
            "processos": [],
        }),
    };
    if let (Some(objeto), Value::Object(campos)) = (valor.as_object_mut(), extra) {
        if let Some((id, rotulo)) = contato_resolvido {
            objeto.insert(
                "interessado".to_owned(),
                json!({"id": id, "rotulo": rotulo, "papel": "interessado"}),
            );
        }
        if let Some(contato) = contato_avancado {
            objeto.insert(
                "contato".to_owned(),
                json!({"id": contato.id, "rotulo": contato.rotulo, "papeis": contato.papeis}),
            );
        }
        objeto.extend(campos);
    }
    valor
}

fn humano_da_resposta(
    termo: &str,
    unidade: &str,
    resposta: &RespostaDaPesquisa,
    contato_resolvido: Option<&(String, String)>,
    contato_avancado: Option<&ContatoSelecionado>,
    requisicoes: usize,
) -> String {
    let detalhe = match resposta {
        RespostaDaPesquisa::ProcessoUnico { id } => {
            format!("um processo (id interno {})", id.as_str())
        }
        RespostaDaPesquisa::Lista(lista) => {
            let numeros: Vec<&str> = lista.processos.iter().map(|p| p.numero.as_str()).collect();
            let ausentes = match lista.linhas_ausentes_da_faixa {
                0 => String::new(),
                n => format!(", {n} sem linha na tabela"),
            };
            format!(
                "{} de {} declarado(s), faixa {} a {}{ausentes}: {}",
                numeros.len(),
                lista.total_declarado,
                lista.faixa.inicio,
                lista.faixa.fim,
                numeros.join(", ")
            )
        }
        RespostaDaPesquisa::SemResultado => {
            "nenhum resultado para esta conta e unidade (não prova inexistência)".to_owned()
        }
    };
    let consulta = if let Some((_, rotulo)) = contato_resolvido {
        if termo.is_empty() {
            format!("por interessado {rotulo:?}")
        } else {
            format!("de {termo:?} por interessado {rotulo:?}")
        }
    } else if let Some(contato) = contato_avancado {
        let papeis = contato.papeis.join(", ");
        if termo.is_empty() {
            format!("por contato {:?} (papéis: {papeis})", contato.rotulo)
        } else {
            format!(
                "de {termo:?} por contato {:?} (papéis: {papeis})",
                contato.rotulo
            )
        }
    } else if termo.is_empty() {
        "por filtros".to_owned()
    } else {
        format!("de {termo:?}")
    };
    format!("IES: pesquisa {consulta} na unidade {unidade}: {detalhe} ({requisicoes} requisições).")
}

#[cfg(test)]
fn humano(termo: &str, busca: &BuscaRealizada) -> String {
    humano_da_resposta(
        termo,
        &busca.unidade,
        &busca.resposta,
        busca.contato_resolvido.as_ref(),
        busca.contato_avancado.as_ref(),
        usize::from(busca.requisicoes),
    )
}

/// Termo e datas já conferidos pelo clap; o período e a mistura com as
/// opções de leitura são uso inválido (saída 2) antes da configuração.
fn buscar(
    cli: &Cli,
    comando: &Processo,
    termo: &str,
    pagina: Option<u32>,
    todas: bool,
    filtros: FiltrosDaPesquisa<'_>,
    opcoes: &OpcoesDeContinuacao,
) -> anyhow::Result<()> {
    opcoes.conferir(filtros);
    filtros.conferir_avancados(false);
    if let (Some(de), Some(ate)) = (filtros.de, filtros.ate)
        && de > ate
    {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::PeriodoInvertido);
    }
    if opcoes_de_leitura_presentes(comando) {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::OpcoesDeLeituraComBuscar);
    }
    if !opcoes.retomando() && termo.is_empty() && !filtros.tem_criterio_efetivo() {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::PesquisaSemCriterio);
    }
    let arquivos = configuracao::arquivos_de_acesso()?;
    let pedido = PedidoDeBusca {
        termo,
        pagina,
        unidade: cli.unidade.as_deref(),
    };
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let continuacao = opcoes.preparar(
        &arquivos,
        &indice,
        crate::pesquisa_web::continuacao::PesquisarEm::Processos,
    )?;
    let (pedido, filtros) = continuacao.parametros(pedido, filtros)?;
    let termo = pedido.termo;
    enum Desfecho {
        Pagina(Box<BuscaRealizada>),
        Todas(Box<BuscaTodasRealizada>),
    }
    // Cada tentativa relê a sessão: depois do relogin, a nova.
    let buscar_com_controle = |controle_login: Option<&crate::sessao_login::ControleDoRelogin>| {
        let referencias = transporte::sessao::ReferenciasDaSessao::ler(
            &arquivos.url_controle,
            &arquivos.origem,
            &arquivos.cookie,
        )
        .map_err(ErroBuscaDeProcesso::Transporte)?;
        continuacao.conferir_origem(referencias.origem())?;
        let geracao = crate::sessao_login::geracao_da_sessao(
            referencias
                .cookie()
                .valor()
                .map_err(ErroBuscaDeProcesso::Transporte)?,
        );
        let controle_do_relogin =
            relogin_cli::tela_do_proprio_relogin(&referencias, controle_login);
        let sessao = SessaoDaBusca {
            url_do_controle: referencias.url_do_controle(),
            origem: referencias.origem(),
            cookie: referencias.cookie(),
            controle_do_relogin: controle_do_relogin.as_ref(),
        };
        let colheita = Colheita::das_referencias(&indice, &referencias);
        let desfecho = if todas {
            let busca = buscar_todas::<EmProcessos, _>(
                &sessao,
                &pedido,
                filtros,
                &colheita,
                &mut EnvioHttps,
            )?;
            if let Some(trabalho) = &busca.trabalho {
                colheita.colher_trabalho_processual_exato(termo, trabalho);
            }
            Desfecho::Todas(Box::new(busca))
        } else {
            let busca = buscar_continuando::<EmProcessos, _>(
                &sessao,
                &pedido,
                filtros,
                &continuacao,
                &geracao,
                &colheita,
                &mut EnvioHttps,
            )?;
            if let Some(trabalho) = &busca.trabalho {
                colheita.colher_trabalho_processual_exato(termo, trabalho);
            }
            Desfecho::Pagina(Box::new(busca))
        };
        let unidade_id = indice_local::unidade_dos_links(sessao.url_do_controle).ok();
        Ok((
            desfecho,
            referencias.origem().to_owned(),
            geracao,
            unidade_id,
        ))
    };
    let ((desfecho, origem, geracao, unidade_id), nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        pedido.unidade,
        ErroBuscaDeProcesso::sessao_encerrada,
        || buscar_com_controle(None),
        |relogado| match relogado {
            crate::sessao_login::Relogado::LoginRealizado { controle, .. } => {
                Some(buscar_com_controle(Some(&controle)))
            }
            crate::sessao_login::Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let (unidade, resposta, contato_resolvido, contato_avancado, requisicoes, proxima) =
        match desfecho {
            Desfecho::Pagina(mut busca) => {
                busca.requisicoes = relogin_cli::somar(busca.requisicoes, nota.as_ref());
                let proxima = continuacao.publicar(
                    &indice,
                    (&origem, &geracao, unidade_id.as_deref()),
                    &busca,
                    termo,
                    filtros,
                )?;
                (
                    busca.unidade,
                    busca.resposta,
                    busca.contato_resolvido,
                    busca.contato_avancado,
                    usize::from(busca.requisicoes),
                    proxima,
                )
            }
            Desfecho::Todas(busca) => (
                busca.unidade,
                busca.resposta,
                busca.contato_resolvido,
                busca.contato_avancado,
                relogin_cli::somar_usize(busca.requisicoes, nota.as_ref()),
                None,
            ),
        };
    if cli.json {
        let mut valor = json_da_resposta(
            termo,
            &unidade,
            &resposta,
            contato_resolvido.as_ref(),
            contato_avancado.as_ref(),
            requisicoes,
        );
        if let Some(proxima) = &proxima {
            proxima.anexar_json(&mut valor);
        }
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else {
        relogin_cli::avisar(cli.json, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        println!(
            "{}",
            humano_da_resposta(
                termo,
                &unidade,
                &resposta,
                contato_resolvido.as_ref(),
                contato_avancado.as_ref(),
                requisicoes,
            )
        );
        if let Some(proxima) = &proxima {
            proxima.mostrar("processo");
        }
    }
    Ok(())
}

/// `Some` só para `ies processo buscar`.
pub(crate) fn tentar_buscar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(comando) = &cli.command else {
        return None;
    };
    let Some(ProcessoAcao::Buscar {
        continuacao,
        termo,
        pagina,
        todas,
        tipo,
        descricao,
        observacao,
        interessado,
        assunto,
        considerar_documentos,
        texto,
        serie_documento,
        numero_documento,
        nome_na_arvore,
        avancados,
        de,
        ate,
    }) = &comando.acao
    else {
        return None;
    };
    Some(buscar(
        cli,
        comando,
        termo.as_ref().map_or("", NumeroProcesso::as_str),
        *pagina,
        *todas,
        FiltrosDaPesquisa {
            tipo: tipo.as_deref(),
            descricao: descricao.as_deref(),
            observacao: observacao.as_deref(),
            contato_pedido: interessado.as_deref(),
            assunto: assunto.as_deref(),
            considerar_documentos: *considerar_documentos,
            texto: texto.as_deref(),
            serie_documental: serie_documento.as_deref(),
            numero_documento: numero_documento.as_deref(),
            nome_na_arvore: nome_na_arvore.as_deref(),
            avancados: Some(avancados.as_ref()),
            de: *de,
            ate: *ate,
            ..Default::default()
        },
        continuacao,
    ))
}

#[cfg(test)]
#[path = "processo_buscar_cli/tests.rs"]
mod tests;
