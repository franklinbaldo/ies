use super::destinos::{
    cadastro::{self, CadastroConfirmacao},
    confirmacao::ler_detalhe,
};
use super::oferta_lista;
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
use crate::origem_de_treinamento::Escrita;
use crate::tela_html::arvore;
use crate::{
    Cli,
    bloco::{self, ListaDeBlocos, TipoBloco},
    bloco_detalhe::BlocoDetalhado,
    bloco_estado::EstadoDoBloco,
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
    let eh_sintetica = oferta_lista::eh_sintetica(sessao.origem());
    let mut abertura = Abertura::nova(sessao, colheita, envio);
    let (unidade, lista_aberta) = abertura.lista(TipoBloco::Assinatura, esperada)?;
    let url_lista = lista_aberta.tela.url.clone();
    let lista = lista_aberta.lista;
    let instalacao = lista_aberta.tela.instalacao;
    let cookie = sessao.cookie().valor()?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&lista_aberta.tela.mime)
        .ok_or(FalhaLeitura::NaoConfirmado)?;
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
    // Cadastro tem link independente de disponibilizar. Sua presença NÃO autoriza a escrita.
    let cadastro = match lista.url_de_alteracao(&instalacao, &url_lista, &numero) {
        Ok(url) => {
            let html = transporte::decodificar_resposta(envio.get(&url, cookie)?)?;
            Some(cadastro::ler_confirmacao(&html, &numero)?)
        }
        Err(bloco::ErroBloco::LinkDeBlocosAusente) if !inicial && !eh_sintetica => None,
        Err(erro) => return Err(erro.into()),
    };
    // Mesmo se cadastro não for válido, tentar detalhe independente.
    let detalhe = ler_detalhe(&instalacao, &url_lista, &lista, &numero, cookie, envio)?;
    let submissao = if inicial {
        anyhow::ensure!(
            detalhe.estado == EstadoDoBloco::Gerado
                && !detalhe.itens.is_empty()
                && cadastro.as_ref().is_some_and(|c| !c.destinos.is_empty()),
            "BlocoNaoElegivel"
        );
        match lista.url_de_disponibilizacao(&instalacao, &url_lista, &numero) {
            Ok(url) => {
                let resposta = envio.get(&url, cookie)?;
                let codificacao = crate::pagina_do_controle::codificacao_da_tela(&resposta.mime)
                    .ok_or(FalhaLeitura::NaoConfirmado)?;
                let html = transporte::decodificar_resposta(resposta)?;
                Some(derivar(
                    &instalacao,
                    &TelaServida {
                        url: &url,
                        html: &html,
                        codificacao,
                    },
                    &unidade,
                    &numero,
                )?)
            }
            Err(bloco::ErroBloco::LinkDeBlocosAusente) if !eh_sintetica => {
                let oferta = oferta_lista::extrair_oferta_na_linha(
                    &lista_aberta.tela.html,
                    &lista,
                    &instalacao,
                    &url_lista,
                    &numero,
                    "acaoDisponibilizar",
                    ACAO,
                    AcaoDoSei::BlocoDisponibilizar,
                )?;
                Some(oferta_lista::derivar_submissao_na_lista(
                    &instalacao,
                    &TelaServida {
                        url: &url_lista,
                        html: &lista_aberta.tela.html,
                        codificacao,
                    },
                    &unidade,
                    &numero,
                    oferta.action(),
                    AcaoDoSei::BlocoDisponibilizar,
                    EstadoDoProcesso::BlocoDisponibilizado,
                )?)
            }
            Err(erro) => return Err(erro.into()),
        }
    } else {
        // Ausência estrita da ação, não qualquer erro de resolver uma ação presente.
        anyhow::ensure!(
            lista.sem_acao_disponibilizar(&numero)?,
            "AcaoAindaOferecida"
        );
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
    oferta_lista::exigir_escrita_ou_sintetica(Escrita::BlocoDisponibilizar, sessao.origem())?;
    let eh_sintetica = oferta_lista::eh_sintetica(sessao.origem());
    let Observado {
        foto: mut esperada,
        submissao,
    } = observar(sessao, colheita, unidade, alvo, None, true, envio)?;
    let numero = esperada.detalhe.numero.clone();
    if confirmar {
        let s = submissao.ok_or(FalhaLeitura::NaoConfirmado)?;
        let resposta = enviar_submissao_via(s, sessao.cookie(), |s, c| envio.post(s, c))
            .map_err(|erro| anyhow::Error::new(erro).context(AVISO_EFEITO_INCERTO))?;
        let RespostaDoEnvio::Redirecionamento(r) = resposta else {
            return Err(efeito_incerto());
        };
        let location_ok = oferta_lista::location_lista_aceita(
            r.localizacao(),
            ACAO,
            AcaoDoSei::BlocoDisponibilizar,
            Some(&numero),
            eh_sintetica,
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
        if !eh_sintetica && depois.foto.cadastro.is_none() {
            esperada.cadastro = None;
        }
        if !location_ok || depois.foto != esperada {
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
