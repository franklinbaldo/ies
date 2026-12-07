//! Cancelamento sintético na geradora pelo formulário da lista.
use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe,
};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao_com_action, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;
use crate::{
    Cli,
    bloco::{self, ListaComLinks, ListaDeBlocos, TipoBloco},
    bloco_detalhe::BlocoDetalhado,
    bloco_estado::EstadoDoBloco,
    configuracao, controle_reconhecido, transporte,
};

const ORIGEM: &str = "https://sei.test/sei";
const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaCancelarDisponibilizacaoSintetico;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmBlocoLista",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraItemId", "hdnInfraItensSelecionados"],
    campos_ocultos_reescritos: &["hdnInfraItemId"],
    campos_usuario: &[
        "txtPalavrasPesquisaBloco",
        "selGrupoBloco",
        "selUnidadeGeradora",
        "chkSinEstadoGerado",
        "chkSinEstadoDisponibilizado",
        "chkSinEstadoRecebido",
        "chkSinEstadoRetornado",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DisponibilizacaoDoBlocoCancelada,
    },
};

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    unidade: String,
    lista: ListaDeBlocos,
    cadastro: CadastroConfirmacao,
    detalhe: BlocoDetalhado,
}

fn selecionar(lista: &ListaDeBlocos, alvo: &str) -> Result<String, FalhaLeitura> {
    if lista.itens.len() != lista.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let mut ids = lista.itens.iter().filter(|b| b.numero == alvo);
    let id = ids.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    if ids.next().is_some() {
        return Err(FalhaLeitura::IdentidadeDoBlocoAmbigua);
    }
    Ok(id.numero.clone())
}

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    numero: &str,
    action_observada: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    anyhow::ensure!(
        instalacao.host() == "sei.test"
            && tela
                .url
                .starts_with("https://sei.test/sei/controlador.php?")
            && !numero.is_empty()
            && numero.bytes().all(|b| b.is_ascii_digit()),
        FalhaLeitura::NaoConfirmado
    );
    // Aproveitar a guarda do perfil padrão existente; não introduzir
    // requisito de lista integral para confirmação positiva posterior.
    anyhow::ensure!(
        crate::bloco::escopo_criacao(tela.html),
        FalhaLeitura::NaoConfirmado
    );
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    for nome in ["hdnInfraItemId", "hdnInfraItensSelecionados"] {
        let mut nos = form
            .descendentes()
            .filter(|n| n.atributo("name") == Some(nome));
        let no = nos.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(
            nos.next().is_none()
                && no.nome() == "input"
                && no.atributo("type") == Some("hidden")
                && !no.presente("disabled")
                && no.atributo("value") == Some(""),
            FalhaLeitura::NaoConfirmado
        );
    }
    anyhow::ensure!(
        !form.descendentes().any(|n| n
            .atributo("name")
            .is_some_and(|v| v.starts_with("chkInfraItem"))
            && n.presente("checked")),
        FalhaLeitura::NaoConfirmado
    );
    let s = derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("hdnInfraItemId", numero),
            ("txtPalavrasPesquisaBloco", ""),
            ("selGrupoBloco", ""),
            ("selUnidadeGeradora", ""),
            ("chkSinEstadoGerado", "on"),
            ("chkSinEstadoDisponibilizado", "on"),
            ("chkSinEstadoRecebido", "on"),
            ("chkSinEstadoRetornado", "on"),
        ],
        Some(action_observada),
    )?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        q.sem_chaves_repetidas()
            && q.acao_de_origem() == Ok(AcaoDoSei::BlocoAssinaturaListar.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .filter(|n| n.as_str() == "hdnInfraItemId")
                .count()
                == 1
            && !s
                .nomes_dos_campos()
                .iter()
                .any(|n| n == "sbmPesquisar" || n.starts_with("chkInfraItem")),
        FalhaLeitura::NaoConfirmado
    );
    Ok(s)
}

const AVISO_EFEITO_INCERTO: &str = "Cancelamento da disponibilização não confirmado; a escrita pode ter ocorrido. Consulte lista, detalhe e destinos na geradora e, quando necessário, as receptoras. Não repita --confirmar antes de verificar o efeito";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO_EFEITO_INCERTO)
}

struct Observado {
    foto: Foto,
    submissao: Option<SubmissaoDerivada>,
}

fn observar<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    esperada: Option<&str>,
    alvo: &str,
    lexical: Option<&str>,
    inicial: bool,
    envio: &mut V,
) -> anyhow::Result<Observado> {
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if esperada.is_some_and(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") != unidade) {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let url_lista = bloco::link_do_menu(
        &controle.instalacao,
        &controle.url,
        &controle.html,
        TipoBloco::Assinatura,
    )?;
    let cookie = sessao.cookie().valor()?;
    let resposta = envio.get(&url_lista, cookie)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
    let html_lista = transporte::decodificar_resposta(resposta)?;
    let lista: ListaComLinks = bloco::ler_lista(&html_lista, TipoBloco::Assinatura)?;
    let numero = selecionar(&lista.lista, alvo)?;
    anyhow::ensure!(lexical.is_none_or(|n| n == numero), "IdentidadeDoBloco");
    if inicial {
        anyhow::ensure!(
            lista
                .lista
                .itens
                .iter()
                .any(|b| b.numero == numero && b.estado == EstadoDoBloco::Disponibilizado),
            "BlocoNaoElegivel"
        );
    }
    // Cadastro tem link independente de cancelar. Sua presença NÃO autoriza a escrita.
    let url = lista.url_de_alteracao(&controle.instalacao, &url_lista, &numero)?;
    let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
    let cadastro = cadastro::ler_confirmacao(&html, &numero);
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe(
        &controle.instalacao,
        &url_lista,
        &lista,
        &numero,
        cookie,
        envio,
    );
    let (cadastro, detalhe) = (cadastro?, detalhe?);
    let submissao = if inicial {
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Disponibilizado
                && !detalhe.itens.is_empty()
                && !cadastro.destinos.is_empty(),
            "BlocoNaoElegivel"
        );
        let url = lista.url_de_cancelamento_disponibilizacao(
            &controle.instalacao,
            &url_lista,
            &numero,
        )?;
        let href = lista.href_do_bloco(&numero)?;
        let dom = arvore(&html_lista);
        let tabela = dom
            .com_id("tblBlocos")
            .next()
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        let mut linhas = tabela.elementos("tr").filter(|linha| {
            linha
                .elementos("a")
                .any(|a| a.atributo("href") == Some(href))
        });
        let linha = linhas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(linhas.next().is_none(), FalhaLeitura::NaoConfirmado);
        let mut ofertas = linha.elementos("a").filter(|a| {
            a.atributo("onclick")
                .is_some_and(|v| v.contains("acaoCancelarDisponibilizacao"))
        });
        let oferta = ofertas.next().ok_or(FalhaLeitura::NaoConfirmado)?;
        let esperado = format!("acaoCancelarDisponibilizacao('{numero}');");
        anyhow::ensure!(
            oferta.atributo("onclick") == Some(esperado.as_str()) && ofertas.next().is_none(),
            FalhaLeitura::NaoConfirmado
        );
        let action = oferta.atributo("href").ok_or(FalhaLeitura::NaoConfirmado)?;
        anyhow::ensure!(
            bloco::resolver_link(&controle.instalacao, &url_lista, action, ACAO, None)? == url,
            FalhaLeitura::NaoConfirmado
        );
        Some(derivar(
            &controle.instalacao,
            &TelaServida {
                url: &url_lista,
                html: &html_lista,
                codificacao,
            },
            &unidade,
            &numero,
            action,
        )?)
    } else {
        // Ausência estrita da ação, não qualquer erro de resolver uma ação presente.
        anyhow::ensure!(
            lista.sem_acao_cancelar_disponibilizacao(&numero)?,
            "AcaoAindaOferecida"
        );
        // A oferta de redistribuição deve reaparecer, sem navegar nela.
        lista.url_de_disponibilizacao(&controle.instalacao, &url_lista, &numero)?;
        None
    };
    Ok(Observado {
        foto: Foto {
            unidade,
            lista: lista.lista,
            cadastro,
            detalhe,
        },
        submissao,
    })
}

#[derive(serde::Serialize)]
struct Recibo {
    bloco: String,
    unidade: String,
    antes: &'static str,
    pretendido: &'static str,
    cancelado: bool,
    #[serde(skip_serializing)]
    destinos_cadastrados: usize,
    #[serde(skip_serializing)]
    documentos: usize,
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: Option<&str>,
    alvo: &str,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Recibo> {
    anyhow::ensure!(sessao.origem() == ORIGEM, "OrigemNaoSintetica");
    let Observado {
        foto: mut esperada,
        submissao,
    } = observar(sessao, unidade, alvo, None, true, envio)?;
    let numero = esperada.detalhe.numero.clone();
    if confirmar {
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        // Aceite sintético exato; nunca seguir Location. Releitura inclusive se 302 sem efeito.
        let location_ok = r.localizacao().is_some_and(|l| {
            l == format!(
                "controlador.php?acao=bloco_assinatura_listar&acao_origem={}",
                ACAO.como_na_url()
            )
        });
        let depois = observar(
            sessao,
            Some(&esperada.unidade),
            alvo,
            Some(&numero),
            false,
            envio,
        )
        .map_err(|erro| erro.context(AVISO_EFEITO_INCERTO))?;
        let linha = esperada
            .lista
            .itens
            .iter_mut()
            .find(|b| b.numero == numero)
            .ok_or_else(efeito_incerto)?;
        linha.estado = EstadoDoBloco::Gerado;
        esperada.detalhe.estado = EstadoDoBloco::Gerado;
        if !location_ok || depois.foto != esperada {
            return Err(efeito_incerto());
        }
    }
    Ok(Recibo {
        bloco: numero,
        unidade: esperada.unidade,
        antes: "Disponibilizado",
        pretendido: "Gerado",
        cancelado: confirmar,
        destinos_cadastrados: esperada.cadastro.destinos.len(),
        documentos: esperada.detalhe.itens.len(),
    })
}

pub(super) fn executar(cli: &Cli, alvo: &str, confirmar: bool) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let recibo = executar_via(
        &sessao,
        cli.unidade.as_deref(),
        alvo,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if confirmar {
        println!(
            "IES: bloco {} da unidade {}: Disponibilizado → Gerado, conferido na geradora (bancada sintética). {} destino(s) cadastrado(s) e {} documento(s) preservados na geradora.",
            recibo.bloco, recibo.unidade, recibo.destinos_cadastrados, recibo.documentos
        );
    } else {
        println!(
            "IES: prévia do bloco {} da unidade {}: Disponibilizado → Gerado; pretende recolher o bloco das receptoras e preservar {} destino(s) cadastrado(s) e {} documento(s) na geradora. Nenhum POST.",
            recibo.bloco, recibo.unidade, recibo.destinos_cadastrados, recibo.documentos
        );
    }
    Ok(())
}
