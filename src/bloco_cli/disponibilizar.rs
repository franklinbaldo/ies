use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe,
};
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao, abertura::Abertura};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::tela_html::arvore;
use crate::{
    Cli, bloco::ListaDeBlocos, bloco_detalhe::BlocoDetalhado, bloco_estado::EstadoDoBloco,
    configuracao, transporte,
};

const ACAO: AcaoDoSei = AcaoDoSei::BlocoAssinaturaDisponibilizarSintetico;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmBlocoDisponibilizarSintetico",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmDisponibilizarBloco"),
    campos_ocultos_exigidos: &["hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::BlocoDisponibilizado,
    },
};

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    unidade: String,
    lista: ListaDeBlocos,
    filtrada: bool,
    cadastro: Option<CadastroConfirmacao>,
    detalhe: BlocoDetalhado,
}

fn selecionar(lista: &ListaDeBlocos, alvo: u64) -> Result<String, FalhaLeitura> {
    if lista.itens.len() != lista.total_declarado {
        return Err(FalhaLeitura::NaoConfirmado);
    }
    let mut ids = lista
        .itens
        .iter()
        .filter(|b| b.numero.parse::<u64>() == Ok(alvo));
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
                .eq(["hdnIdBloco", "sbmDisponibilizarBloco"]),
        "FormularioDisponibilizarInvalido"
    );
    let corpo = format!("hdnIdBloco={numero}&sbmDisponibilizarBloco=Disponibilizar");
    anyhow::ensure!(s.corpo() == corpo.as_bytes(), "CorpoDisponibilizarInvalido");
    Ok(s)
}

const AVISO_EFEITO_INCERTO: &str = "Disponibilização não confirmada; a escrita pode ter ocorrido. Consulte o bloco antes de repetir";

fn efeito_incerto() -> anyhow::Error {
    anyhow::Error::new(FalhaLeitura::NaoConfirmado).context(AVISO_EFEITO_INCERTO)
}

struct Observado {
    foto: Foto,
    acao_usada: Option<AcaoDoSei>,
    submissao: Option<SubmissaoDerivada>,
}

fn observar<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    esperada: Option<&str>,
    alvo: u64,
    lexical: Option<&str>,
    inicial: bool,
    envio: &mut V,
) -> anyhow::Result<Observado> {
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let alvo_str = lexical
        .map(str::to_owned)
        .unwrap_or_else(|| alvo.to_string());
    let (unidade, instalacao, tela) =
        super::acao_lista::abrir_lista_assinatura_para_alvo(&mut abertura, esperada, &alvo_str)?;
    let url_lista = tela.url.clone();
    let lista = tela.lista;
    let cookie = sessao.cookie().valor()?;
    let numero = selecionar(&lista.lista, alvo)?;
    anyhow::ensure!(lexical.is_none_or(|n| n == numero), "IdentidadeDoBloco");
    if inicial {
        anyhow::ensure!(
            lista
                .lista
                .itens
                .iter()
                .any(|b| b.numero == numero && b.estado == EstadoDoBloco::Gerado),
            "BlocoNaoElegivel"
        );
    }
    // Cadastro tem link independente de disponibilizar no estado Gerado.
    // No SEI real em estado Disponibilizado, o link de alteração não é mais publicado.
    let cadastro = if inicial {
        let url = lista.url_de_alteracao(&instalacao, &url_lista, &numero)?;
        let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
        Some(cadastro::ler_confirmacao(&html, &numero))
    } else if let Ok(url) = lista.url_de_alteracao(&instalacao, &url_lista, &numero) {
        let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
        Some(cadastro::ler_confirmacao(&html, &numero))
    } else {
        None
    };
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe(&instalacao, &url_lista, &lista, &numero, cookie, envio);
    let (cadastro, detalhe) = (cadastro.transpose()?, detalhe?);
    let (acao_usada, submissao) = if inicial {
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Gerado
                && !detalhe.itens.is_empty()
                && cadastro.as_ref().is_some_and(|c| !c.destinos.is_empty()),
            "BlocoNaoElegivel"
        );
        if let Ok(url) = lista.url_de_disponibilizacao(&instalacao, &url_lista, &numero) {
            let resposta = envio.get(&url, cookie)?;
            let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
                .ok_or(FalhaLeitura::NaoConfirmado)?;
            let html_form = transporte::decodificar_resposta(resposta)?;
            let s = derivar(
                &instalacao,
                &TelaServida {
                    url: &url,
                    html: &html_form,
                    codificacao,
                },
                &unidade,
                &numero,
            )?;
            (Some(ACAO), Some(s))
        } else {
            let (acao, action) = super::acao_lista::resolver_acao_linha(
                &tela.html,
                &lista,
                &instalacao,
                &url_lista,
                &numero,
                super::acao_lista::AcaoLinhaSpec {
                    funcao_js: "acaoDisponibilizar",
                    real: AcaoDoSei::BlocoDisponibilizar,
                    sintetica: ACAO,
                },
            )
            .ok_or(FalhaLeitura::NaoConfirmado)?;
            let s = super::acao_lista::derivar_post_acao_lista(
                acao,
                EstadoDoProcesso::BlocoDisponibilizado,
                &instalacao,
                &TelaServida {
                    url: &url_lista,
                    html: &tela.html,
                    codificacao: tela.codificacao,
                },
                &unidade,
                &numero,
                &action,
            )?;
            (Some(acao), Some(s))
        }
    } else {
        // Ausência estrita da ação, não qualquer erro de resolver uma ação presente.
        anyhow::ensure!(
            lista.sem_acao_disponibilizar(&numero)?
                && super::acao_lista::ausencia_acao_linha(
                    &tela.html,
                    &lista,
                    &numero,
                    "acaoDisponibilizar",
                    AcaoDoSei::BlocoDisponibilizar,
                    ACAO,
                ),
            "AcaoAindaOferecida"
        );
        (None, None)
    };
    Ok(Observado {
        foto: Foto {
            unidade,
            lista: lista.lista,
            filtrada: tela.filtrada,
            cadastro,
            detalhe,
        },
        acao_usada,
        submissao,
    })
}

#[derive(serde::Serialize)]
struct Recibo {
    bloco: String,
    unidade: String,
    antes: &'static str,
    pretendido: &'static str,
    disponibilizado: bool,
}

fn executar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    unidade: Option<&str>,
    alvo: u64,
    confirmar: bool,
    envio: &mut V,
) -> anyhow::Result<Recibo> {
    let Observado {
        foto: mut esperada,
        acao_usada,
        submissao,
    } = observar(sessao, colheita, unidade, alvo, None, true, envio)?;
    let numero = esperada.detalhe.numero.clone();
    if confirmar {
        let acao_usada = acao_usada.ok_or(FalhaLeitura::NaoConfirmado)?;
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        let location_ok = super::acao_lista::location_lista_assinatura_ok(
            r.localizacao(),
            r.url_do_envio(),
            acao_usada,
        );
        let depois = observar(
            sessao,
            colheita,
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
        linha.estado = EstadoDoBloco::Disponibilizado;
        esperada.detalhe.estado = EstadoDoBloco::Disponibilizado;
        let lista_ok = if !depois.foto.filtrada && !esperada.filtrada {
            depois.foto.lista == esperada.lista
        } else {
            depois.foto.lista.itens.iter().find(|b| b.numero == numero) == Some(linha)
        };
        let cadastro_ok = depois
            .foto
            .cadastro
            .as_ref()
            .is_none_or(|c| esperada.cadastro.as_ref() == Some(c));
        if !location_ok
            || !lista_ok
            || depois.foto.unidade != esperada.unidade
            || !cadastro_ok
            || depois.foto.detalhe != esperada.detalhe
        {
            return Err(efeito_incerto());
        }
    }
    Ok(Recibo {
        bloco: numero,
        unidade: esperada.unidade,
        antes: "Gerado",
        pretendido: "Disponibilizado",
        disponibilizado: confirmar,
    })
}

pub(super) fn executar(cli: &Cli, alvo: u64, confirmar: bool) -> anyhow::Result<()> {
    let a = configuracao::arquivos_de_acesso()?;
    let sessao = ReferenciasDaSessao::ler(&a.url_controle, &a.origem, &a.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&a);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let recibo = executar_via(
        &sessao,
        &colheita,
        cli.unidade.as_deref(),
        alvo,
        confirmar,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&recibo)?);
    } else if confirmar {
        println!(
            "IES: bloco {} da unidade {} disponibilizado e conferido.",
            recibo.bloco, recibo.unidade
        );
    } else {
        println!(
            "IES: prévia de disponibilização do bloco {} da unidade {}; nenhum POST.",
            recibo.bloco, recibo.unidade
        );
    }
    Ok(())
}
