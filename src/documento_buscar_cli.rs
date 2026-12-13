//! `ies documento buscar TERMO [--pagina N]` (contracts/cli/documento-buscar.md):
//! valida o termo (saída 2 antes de ler a configuração), lê os arquivos
//! privados da sessão e publica a resposta observada da pesquisa Web em
//! documentos, pelas mesmas peças de `ies processo buscar`.
use crate::colheita_do_controle::Colheita;
use crate::documento_obter_cli::falha_da_leitura;
use crate::indice_local::{self, IndiceLocal};
use crate::pesquisa_web::continuacao::Opcoes as OpcoesDeContinuacao;
use crate::pesquisa_web::documentos::{DataObservada, EmDocumentos, RespostaDeDocumentos};
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::filtros::FiltrosDaPesquisa;
use crate::pesquisa_web::fluxo::todas::{BuscaTodasRealizada, buscar_todas};
use crate::pesquisa_web::fluxo::{
    BuscaRealizada, ContatoSelecionado, PedidoDeBusca, SessaoDaBusca, buscar_continuando,
};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain, configuracao, relogin_cli, transporte};
use serde_json::{Value, json};

/// Termo da pesquisa em documentos: texto opaco do campo Protocolo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum TermoDeDocumentoInvalido {
    Vazio,
    Controle,
}

/// Controles recusados antes de aparar (trim os apagaria); sem normalizar.
pub(crate) fn validar_termo(termo: &str) -> Result<&str, TermoDeDocumentoInvalido> {
    if termo.chars().any(char::is_control) {
        return Err(TermoDeDocumentoInvalido::Controle);
    }
    let termo = termo.trim();
    if termo.is_empty() {
        return Err(TermoDeDocumentoInvalido::Vazio);
    }
    Ok(termo)
}

/// O termo validado e aparado, para o `value_parser` do clap (saída 2).
pub(crate) fn termo_de_documento(termo: &str) -> Result<String, TermoDeDocumentoInvalido> {
    validar_termo(termo).map(str::to_owned)
}

/// Argumentos de leitura de `ies documento DOC` que não combinam com `buscar`.
fn opcoes_de_leitura_presentes(comando: &Documento) -> bool {
    !comando.numeros.is_empty()
        || comando.processo.is_some()
        || comando.versao.is_some()
        || comando.html_privado.is_some()
        || comando.saida.is_some()
        || comando.ocultar_inacessiveis
        || comando.com_propriedades
}

/// O JSON da resposta observada; nunca HTML, links, cookies ou `infra_hash`.
#[cfg(test)]
pub(crate) fn json_da_busca(termo: &str, busca: &BuscaRealizada<RespostaDeDocumentos>) -> Value {
    json_da_resposta(
        termo,
        &busca.unidade,
        &busca.resposta,
        busca.contato_avancado.as_ref(),
        usize::from(busca.requisicoes),
    )
}

fn json_da_resposta(
    termo: &str,
    unidade: &str,
    resposta: &RespostaDeDocumentos,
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
        // O 302 só traz os ids internos: número SEI e NUP não são inventados.
        RespostaDeDocumentos::DocumentoUnico {
            documento,
            processo,
            ..
        } => json!({
            "resultado": "documento_unico",
            "documento": {"id": documento},
            "processo": {"id": processo.as_str()},
        }),
        RespostaDeDocumentos::Lista(lista) => json!({
            "resultado": "lista",
            "total_declarado": lista.total_declarado,
            "faixa_observada": {"inicio": lista.faixa.inicio, "fim": lista.faixa.fim},
            "linhas_ausentes_da_faixa": lista.linhas_ausentes_da_faixa,
            "documentos": lista
                .documentos
                .iter()
                .map(|d| {
                    let (campo, data) = match &d.data {
                        DataObservada::Inclusao(valor) => ("inclusao", valor),
                        DataObservada::Data(valor) => ("data", valor),
                    };
                    let mut documento = json!({
                        "numero_sei": d.numero_sei,
                        "rotulo": d.rotulo,
                        "processo": d.processo.as_str(),
                        "unidade": d.unidade,
                        "anexo": d.anexo,
                    });
                    documento[campo] = json!(data);
                    documento
                })
                .collect::<Vec<_>>(),
        }),
        // Resposta observada para esta conta/unidade, não inexistência.
        RespostaDeDocumentos::SemResultado => json!({
            "resultado": "sem_resultado",
            "total_declarado": 0,
            "documentos": [],
        }),
    };
    if let (Some(objeto), Value::Object(campos)) = (valor.as_object_mut(), extra) {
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
    resposta: &RespostaDeDocumentos,
    contato_avancado: Option<&ContatoSelecionado>,
    requisicoes: usize,
) -> String {
    let detalhe = match resposta {
        RespostaDeDocumentos::DocumentoUnico {
            documento,
            processo,
            ..
        } => format!(
            "um documento (id interno {documento}, processo de id interno {})",
            processo.as_str()
        ),
        RespostaDeDocumentos::Lista(lista) => {
            let numeros: Vec<String> = lista
                .documentos
                .iter()
                .map(|d| format!("{} ({}, {})", d.numero_sei, d.rotulo, d.processo.as_str()))
                .collect();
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
                numeros.join("; ")
            )
        }
        RespostaDeDocumentos::SemResultado => {
            "nenhum resultado para esta conta e unidade (não prova inexistência)".to_owned()
        }
    };
    let criterio = if let Some(contato) = contato_avancado {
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
    format!(
        "IES: pesquisa em documentos {criterio} na unidade {unidade}: {detalhe} ({requisicoes} requisições)."
    )
}

#[cfg(test)]
fn humano(termo: &str, busca: &BuscaRealizada<RespostaDeDocumentos>) -> String {
    humano_da_resposta(
        termo,
        &busca.unidade,
        &busca.resposta,
        busca.contato_avancado.as_ref(),
        usize::from(busca.requisicoes),
    )
}

fn buscar(
    cli: &Cli,
    comando: &Documento,
    termo: &str,
    pagina: Option<u32>,
    todas: bool,
    filtros: FiltrosDaPesquisa<'_>,
    opcoes: &OpcoesDeContinuacao,
) -> anyhow::Result<()> {
    opcoes.conferir(filtros);
    filtros.conferir_avancados(true);
    if !opcoes.retomando() && termo.is_empty() && !filtros.tem_criterio_efetivo() {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::BuscaDeDocumentoSemCriterio);
    }
    if let (Some(de), Some(ate)) = (filtros.de, filtros.ate)
        && de > ate
    {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::PeriodoInvertido);
    }
    if opcoes_de_leitura_presentes(comando) {
        crate::uso_invalido::recusar(crate::uso_invalido::UsoInvalido::OpcoesDeLeituraComBuscar);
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
        crate::pesquisa_web::continuacao::PesquisarEm::Documentos,
    )?;
    let (pedido, filtros) = continuacao.parametros(pedido, filtros)?;
    let termo = pedido.termo;
    enum Desfecho {
        Pagina(Box<BuscaRealizada<RespostaDeDocumentos>>),
        Todas(Box<BuscaTodasRealizada<RespostaDeDocumentos>>),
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
            let busca = buscar_todas::<EmDocumentos, _>(
                &sessao,
                &pedido,
                filtros,
                &colheita,
                &mut EnvioHttps,
            )?;
            Desfecho::Todas(Box::new(busca))
        } else {
            let busca = buscar_continuando::<EmDocumentos, _>(
                &sessao,
                &pedido,
                filtros,
                &continuacao,
                &geracao,
                &colheita,
                &mut EnvioHttps,
            )?;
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
    let lido = relogin_cli::ler_reusando_controle(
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
    );
    let ((desfecho, origem, geracao, unidade_id), nota) = lido.map_err(falha_da_leitura)?;
    let (unidade, resposta, contato_avancado, requisicoes, proxima) = match desfecho {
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
                busca.contato_avancado,
                usize::from(busca.requisicoes),
                proxima,
            )
        }
        Desfecho::Todas(busca) => (
            busca.unidade,
            busca.resposta,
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
            contato_avancado.as_ref(),
            requisicoes,
        );
        if let Some(proxima) = &proxima {
            proxima.anexar_json(&mut valor);
        }
        if let (Some(objeto), Some(texto)) = (valor.as_object_mut(), filtros.texto) {
            objeto.insert("texto".to_owned(), json!(texto));
        }
        if let (Some(objeto), Some(numero)) = (valor.as_object_mut(), filtros.numero_documento) {
            objeto.insert("numero_documento".to_owned(), json!(numero));
        }
        if let (Some(objeto), Some(nome)) = (valor.as_object_mut(), filtros.nome_na_arvore) {
            objeto.insert("nome_na_arvore".to_owned(), json!(nome));
        }
        if let (Some(objeto), Some(tipo)) = (valor.as_object_mut(), filtros.tipo_documental) {
            objeto.insert("tipo_documental".to_owned(), json!(tipo.as_str()));
        }
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{}", serde_json::to_string_pretty(&valor)?);
    } else {
        relogin_cli::avisar(cli.json, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        if let Some(texto) = filtros.texto {
            println!("Texto livre: {texto:?}");
        }
        if let Some(numero) = filtros.numero_documento {
            println!("Número próprio do documento: {numero:?}");
        }
        if let Some(nome) = filtros.nome_na_arvore {
            println!("Nome na árvore: {nome:?}");
        }
        if let Some(tipo) = filtros.tipo_documental {
            println!("Tipo documental: {}", tipo.as_str());
        }
        println!(
            "{}",
            humano_da_resposta(
                termo,
                &unidade,
                &resposta,
                contato_avancado.as_ref(),
                requisicoes,
            )
        );
        if let Some(proxima) = &proxima {
            proxima.mostrar("documento");
        }
    }
    Ok(())
}

/// `Some` só para `ies documento buscar`.
pub(crate) fn tentar_buscar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(comando) = &cli.command else {
        return None;
    };
    let Some(DocumentoAcao::Buscar {
        continuacao,
        termo,
        texto,
        numero_documento,
        nome_na_arvore,
        tipo_documental,
        pagina,
        todas,
        tipo,
        assunto,
        descricao,
        observacao,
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
        termo.as_deref().unwrap_or_default(),
        *pagina,
        *todas,
        FiltrosDaPesquisa {
            texto: texto.as_deref(),
            numero_documento: numero_documento.as_deref(),
            nome_na_arvore: nome_na_arvore.as_deref(),
            tipo_documental: *tipo_documental,
            tipo: tipo.as_deref(),
            assunto: assunto.as_deref(),
            descricao: descricao.as_deref(),
            observacao: observacao.as_deref(),
            avancados: Some(avancados.as_ref()),
            de: *de,
            ate: *ate,
            ..Default::default()
        },
        continuacao,
    ))
}

#[cfg(test)]
#[path = "documento_buscar_cli/tests.rs"]
mod tests;
