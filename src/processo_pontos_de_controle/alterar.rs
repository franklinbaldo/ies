//! Altera o ponto de controle publicado, com confirmação por releitura.
use super::{ACAO, Erro, PontosDeControle, ler_tela, link_dos_pontos_de_controle};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela};
use crate::processo_obter::abrir_para_escrever;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context, ensure};
use iesei::pontos_de_controle::Ponto;
use serde_json::json;

const SEM_PONTO: &str = "null";
const REMOVIDO: &str = "[Ponto de Controle removido]";
const INCERTO: &str = "AlteracaoDePontoDeControleIncerta";

const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmGerenciarSituacao",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmGerenciarSituacao"),
    campos_ocultos_exigidos: &["hdnIdProtocolo"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["selSituacao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::PontoDeControleDoProcesso,
    },
};

fn escolher<'a>(tela: &'a PontosDeControle, ponto: &str) -> anyhow::Result<&'a Ponto> {
    ensure!(!ponto.trim().is_empty(), "PontoDeControleVazio");
    if let Some(opcao) = tela.opcoes.iter().find(|opcao| opcao.id == ponto) {
        return Ok(opcao);
    }
    let chave = |texto: &str| {
        crate::indice_local::chave_da_unidade(
            &texto.split_whitespace().collect::<Vec<_>>().join(" "),
        )
    };
    let pedido = chave(ponto);
    let mut opcoes = tela
        .opcoes
        .iter()
        .filter(|opcao| chave(&opcao.rotulo) == pedido);
    let opcao = opcoes.next().context("PontoDeControleNaoOferecido")?;
    ensure!(opcoes.next().is_none(), "PontoDeControleAmbiguo");
    Ok(opcao)
}

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    selecionado: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    ler_tela(tela.html, instalacao, processo, tela.url)?;
    Ok(derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        None,
        &[("selSituacao", selecionado)],
    )?)
}

fn retorno_confere(
    instalacao: &Instalacao,
    processo: &str,
    url_envio: &str,
    localizacao: Option<&str>,
) -> anyhow::Result<()> {
    let (localizacao, ancora) = localizacao
        .and_then(|local| local.split_once('#'))
        .context(INCERTO)?;
    ensure!(ancora.strip_prefix("ID-") == Some(processo), INCERTO);
    let retorno = consulta_do_controlador(localizacao, url_envio).context(INCERTO)?;
    conferir_endereco_relativo(
        instalacao,
        &format!("controlador.php?{retorno}"),
        AcaoDoSei::ArvoreVisualizar,
        processo,
    )
    .context(INCERTO)?;
    let envio = url_envio.split_once('?').context(INCERTO)?.1;
    let envio = ConsultaDoControlador::ler(envio).context(INCERTO)?;
    let retorno = ConsultaDoControlador::ler(retorno).context(INCERTO)?;
    ensure!(
        retorno.sem_chaves_repetidas()
            && retorno.acao_de_origem() == Ok(ACAO.como_na_url())
            && retorno.unico("atualizar_arvore") == Ok("1")
            && retorno.unico("arvore") == Ok("1")
            && retorno.unico("infra_sistema") == envio.unico("infra_sistema")
            && retorno.unico("infra_unidade_atual") == envio.unico("infra_unidade_atual"),
        INCERTO
    );
    Ok(())
}

fn conferir_efeito(
    antes: &PontosDeControle,
    depois: &PontosDeControle,
    pedido: Option<&Ponto>,
) -> anyhow::Result<()> {
    let selecionado = pedido.map(|opcao| opcao.id.as_str());
    let historico_antes = antes.historico.as_deref().unwrap_or_default();
    let (novo, restantes) = depois
        .historico
        .as_deref()
        .and_then(<[_]>::split_first)
        .context(INCERTO)?;
    let rotulo = pedido.map_or(REMOVIDO, |opcao| opcao.rotulo.as_str());
    ensure!(
        depois.ponto_atual.as_deref() == selecionado
            && depois.opcoes == antes.opcoes
            && novo.ponto_de_controle == rotulo
            && restantes == historico_antes,
        INCERTO
    );
    Ok(())
}

pub(crate) fn tentar_alterar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::PontoDeControle {
                numero,
                ponto,
                retirar,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(crate::processo_concluir_cli::com_sessao(
        cli,
        |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
            }
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let unidade_esperada = cli.unidade.as_deref();
            let (aberto, acoes) = abrir_para_escrever(
                sessao,
                &leitura(numero, unidade_esperada, unidade_esperada.is_some()),
                indice,
                &mut rede,
            )?;
            let id = aberto.arvore.processo.id;
            let link =
                link_dos_pontos_de_controle(&instalacao, acoes.html_da_arvore.as_str(), &id)?;
            let (html, mime) = obter_tela(&mut rede, &acoes.cookie, &link).map_err(Erro::from)?;
            let antes = ler_tela(&html, &instalacao, &id, &link)?;
            let pedido = if *retirar {
                None
            } else {
                Some(escolher(
                    &antes,
                    ponto.as_deref().context("PontoDeControleAusente")?,
                )?)
            };
            let solicitado = pedido.map(|p| p.id.as_str());
            let estado = if antes.ponto_atual.as_deref() == solicitado {
                "sem_alteracao"
            } else {
                let tela = TelaServida {
                    url: &link,
                    html: &html,
                    codificacao: codificacao_da_tela(&mime)
                        .context("CharsetDePontoDeControleInesperado")?,
                };
                let post = derivar(&instalacao, &tela, &id, solicitado.unwrap_or(SEM_PONTO))?;
                if *confirmar {
                    let resposta = enviar_submissao_via(post, sessao.cookie, |post, cookie| {
                        rede.post(post, cookie)
                    })
                    .context(INCERTO)?;
                    let RespostaDoEnvio::Redirecionamento(retorno) = resposta else {
                        anyhow::bail!(INCERTO)
                    };
                    retorno_confere(
                        &instalacao,
                        &id,
                        retorno.url_do_envio(),
                        retorno.localizacao(),
                    )?;
                    let (nova, _) = obter_tela(&mut rede, &acoes.cookie, &link)
                        .map_err(Erro::from)
                        .context(INCERTO)?;
                    let depois = ler_tela(&nova, &instalacao, &id, &link).context(INCERTO)?;
                    conferir_efeito(&antes, &depois, pedido)?;
                    "confirmado"
                } else {
                    "previa"
                }
            };
            if cli.json {
                let mut saida = json!({
                    "nup": numero.as_str(), "id_procedimento": id, "unidade": aberto.unidade,
                    "ponto_anterior": antes.ponto_atual, "ponto_solicitado": solicitado,
                    "estado": estado, "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut saida, indice);
                println!("{saida}");
            } else {
                let rotulo = pedido.map_or("Sem ponto de controle", |p| p.rotulo.as_str());
                println!(
                    "Ponto de controle do processo {}: {rotulo} ({estado})",
                    numero.as_str()
                );
            }
            Ok(())
        },
    ))
}

#[cfg(test)]
mod acervo;
