//! Candidato R490: cancelamento sintético na geradora; contrato de formulário a alinhar com Polvo.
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
    derivar_submissao, enviar_submissao_via,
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
    formulario: "frmBlocoCancelarDisponibilizacaoSintetico",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCancelarDisponibilizacaoBloco"),
    campos_ocultos_exigidos: &["hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[],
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
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    let mut ids = form
        .descendentes()
        .filter(|n| n.atributo("name") == Some("hdnIdBloco"));
    let id = ids.next().ok_or(FalhaLeitura::NaoConfirmado)?;
    anyhow::ensure!(
        ids.next().is_none()
            && id.nome() == "input"
            && id.atributo("type") == Some("hidden")
            && !id.presente("disabled")
            && id.atributo("value") == Some(numero),
        "IdentidadeDoBloco"
    );
    let s = derivar_submissao(&OPERACAO, instalacao, tela, Some(unidade), &[])?;
    let (_, query) = s.url().split_once('?').ok_or(FalhaLeitura::NaoConfirmado)?;
    let q = ConsultaDoControlador::ler(query)?;
    anyhow::ensure!(
        query.split('&').count() == 4
            && q.sem_chaves_repetidas()
            && q.unico("id_bloco") == Ok(numero)
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && s.nomes_dos_campos()
                .iter()
                .map(String::as_str)
                .eq(["hdnIdBloco", "sbmCancelarDisponibilizacaoBloco"]),
        "FormularioCancelarDisponibilizacaoInvalido"
    );
    let corpo = format!("hdnIdBloco={numero}&sbmCancelarDisponibilizacaoBloco=Cancelar");
    anyhow::ensure!(
        s.corpo() == corpo.as_bytes(),
        "CorpoCancelarDisponibilizacaoInvalido"
    );
    Ok(s)
}

const AVISO_EFEITO_INCERTO: &str = "Cancelamento da disponibilização não confirmado; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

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
    let html = transporte::decodificar_resposta(envio.get(&url_lista, cookie)?)?;
    let lista: ListaComLinks = bloco::ler_lista(&html, TipoBloco::Assinatura)?;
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
        let resposta = envio.get(&url, cookie)?;
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
            .ok_or(FalhaLeitura::NaoConfirmado)?;
        let html = transporte::decodificar_resposta(resposta)?;
        Some(derivar(
            &controle.instalacao,
            &TelaServida {
                url: &url,
                html: &html,
                codificacao,
            },
            &unidade,
            &numero,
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
            "IES: bloco {} da unidade {} com disponibilização cancelada e conferida na bancada sintética.",
            recibo.bloco, recibo.unidade
        );
    } else {
        println!(
            "IES: prévia de cancelamento da disponibilização do bloco {} da unidade {}; nenhum POST.",
            recibo.bloco, recibo.unidade
        );
    }
    Ok(())
}
