//! A sequência de `ies processo concluir` (contracts/cli/processo-concluir.md):
//! abertura, decisão antes de escrever, uma escrita e a leitura de
//! verificação, com a tabela de reconciliação do contrato. Nenhum 302 é
//! seguido; nenhuma escrita é repetida.
use super::erro::{ErroConcluir, FalhaDoEnvio, VerificacaoPorLeitura};
use super::escrita::{
    Contador, FalhaDaTela, leitura, obter_tela, pela_funcao, siglas_abertas, verificar,
};
use super::tela::{
    CONCLUIR_PROCESSO, campos_do_envio_com_reabertura, conferir_tela_de_conclusao_com_reabertura,
    redirecionamento_esperado,
};
use super::{DesfechoDaConclusao, FormaDaConclusao, PedidoDaConclusao, ProcessoConcluido};
use crate::arvore_processo::{ConcluirNaBarra, ler_funcao_de_concluir};
use crate::formulario_web::{
    ErroSubmissaoFormulario, FalhaNaTentativa, RespostaDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, tentar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle as _;

/// Sem rede além da abertura na prévia; uma escrita, nunca repetida.
pub(crate) fn concluir_processo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDaConclusao<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<ProcessoConcluido, ErroConcluir> {
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroConcluir::Abertura(
        ErroProcessoObter::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    ))?;
    let mut rede = Contador::novo(envio);
    let leitura = |unidade_exigida| leitura(pedido.nup, pedido.unidade, unidade_exigida);
    let (aberto, acoes) = abrir_para_escrever(sessao, &leitura(true), indice, &mut rede)?;
    let concluir = acoes.concluir;
    let unidade = aberto
        .unidade
        .clone()
        .ok_or(ErroConcluir::UnidadeDaSessaoNaoPublicada)?;
    let aberto_em = siglas_abertas(&aberto.arvore.aberto_em)
        .map_err(|motivo| ErroConcluir::SituacaoDoProcessoNaoLidaAntesDeConcluir { motivo })?;
    let na_unidade = aberto_em.contains(&unidade);
    let id = aberto.arvore.processo.id;
    let desfecho = match (concluir?, na_unidade) {
        (None, false) => DesfechoDaConclusao::NaoAbertoNaUnidade {
            confirmado: pedido.confirmar,
        },
        (Some(_), false) => {
            return Err(ErroConcluir::UnidadeDaSessaoAusenteDaSituacao { aberto_em });
        }
        (None, true) => {
            return Err(ErroConcluir::ConclusaoNaoPublicadaNaBarra { aberto_em });
        }
        (Some(acao), true) => {
            let forma = match &acao {
                ConcluirNaBarra::PelaTela(_) => FormaDaConclusao::Tela,
                ConcluirNaBarra::PelaFuncao { .. } => FormaDaConclusao::Funcao,
            };
            if pedido.reabertura_programada.is_some() && forma == FormaDaConclusao::Funcao {
                return Err(ErroConcluir::ReaberturaProgramadaNaoOferecida);
            }
            if pedido.confirmar {
                let cookie = acoes.cookie.clone();
                let falha = escrever(
                    &mut rede,
                    sessao,
                    &instalacao,
                    &cookie,
                    acao,
                    &id,
                    &unidade,
                    pedido.reabertura_programada,
                )?;
                let verificacao = verificar(
                    sessao,
                    &leitura(false),
                    indice,
                    &mut rede,
                    acoes
                        .endereco_da_arvore
                        .as_ref()
                        .map(|url| (url, id.as_str())),
                );
                conciliar(forma, &aberto_em, &unidade, falha, verificacao)?
            } else {
                DesfechoDaConclusao::Previa { forma }
            }
        }
    };
    Ok(ProcessoConcluido {
        nup: pedido.nup.as_str().to_owned(),
        id_procedimento: id,
        unidade,
        aberto_em,
        reabertura_programada: pedido.reabertura_programada,
        requisicoes: rede.feitas(),
        desfecho,
    })
}

/// O único POST (forma `tela`) ou o GET que é a escrita (forma `funcao`).
/// `Ok(None)`: a resposta esperada; `Ok(Some(falha))`: o pedido saiu e a
/// resposta não é a esperada; `Err`: nada saiu.
#[allow(clippy::too_many_arguments)]
fn escrever<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    cookie: &str,
    acao: ConcluirNaBarra,
    id: &str,
    unidade: &str,
    reabertura_programada: Option<crate::processo_prazo::PrazoProgramado>,
) -> Result<Option<FalhaDoEnvio>, ErroConcluir> {
    match acao {
        ConcluirNaBarra::PelaTela(url) => {
            let submissao = derivar_pela_tela(
                rede,
                cookie,
                instalacao,
                url.as_str(),
                id,
                unidade,
                reabertura_programada,
            )?;
            enviar(rede, sessao, submissao, id)
        }
        ConcluirNaBarra::PelaFuncao { tela_do_no } => {
            let (html, _) = obter_tela(rede, cookie, tela_do_no.as_str()).map_err(da_tela)?;
            let url = ler_funcao_de_concluir(instalacao, &html, id)?;
            Ok(pela_funcao(
                rede,
                cookie,
                url.as_str(),
                FalhaDoEnvio::RedirecionamentoNaFuncao,
            ))
        }
    }
}

fn da_tela(falha: FalhaDaTela) -> ErroConcluir {
    match falha {
        FalhaDaTela::Transporte(falha) => ErroConcluir::TelaDaEscrita(falha),
        FalhaDaTela::Redirecionada => ErroConcluir::TelaDaEscritaRedirecionada,
        FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
            ErroConcluir::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        }
    }
}

/// Forma `tela`: GET da tela, conferência e derivação do POST (sem rede).
fn derivar_pela_tela<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    url: &str,
    id: &str,
    unidade: &str,
    reabertura_programada: Option<crate::processo_prazo::PrazoProgramado>,
) -> Result<SubmissaoDerivada, ErroConcluir> {
    let (html, mime) = obter_tela(rede, cookie, url).map_err(da_tela)?;
    let conferida = conferir_tela_de_conclusao_com_reabertura(&html, id)?;
    if let Some(reabertura) = reabertura_programada
        && !conferida.suporta_reabertura(reabertura)
    {
        return Err(ErroConcluir::ReaberturaProgramadaNaoOferecida);
    }
    let codificacao = codificacao_da_tela(&mime).ok_or(ErroConcluir::CharsetDaTelaNaoSuportado)?;
    let tela = TelaServida {
        url,
        html: &html,
        codificacao,
    };
    let campos = campos_do_envio_com_reabertura(&conferida, reabertura_programada);
    let pares: Vec<(&str, &str)> = campos.iter().map(|(k, v)| (*k, v.as_str())).collect();
    derivar_submissao(&CONCLUIR_PROCESSO, instalacao, &tela, Some(unidade), &pares)
        .map_err(ErroConcluir::Formulario)
}

/// Um único POST. `Ok(None)` indica o 302 esperado. `Ok(Some(falha))` indica
/// falha após chamar o transporte. `Err` indica falha antes dessa chamada.
fn enviar<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    submissao: SubmissaoDerivada,
    id: &str,
) -> Result<Option<FalhaDoEnvio>, ErroConcluir> {
    let resposta = tentar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c));
    match resposta {
        Ok(RespostaDoEnvio::Redirecionamento(r)) => {
            Ok(
                (!redirecionamento_esperado(r.localizacao(), r.url_do_envio(), id))
                    .then_some(FalhaDoEnvio::RedirecionamentoNaoReconhecido),
            )
        }
        Ok(RespostaDoEnvio::Html(_)) => Ok(Some(FalhaDoEnvio::RespostaSemRedirecionamento)),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => Ok(Some(FalhaDoEnvio::Envio(
            ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
        ))),
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => Ok(Some(FalhaDoEnvio::Envio(erro))),
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => Err(ErroConcluir::Formulario(erro)),
    }
}

/// Tabela de reconciliação do contrato.
fn conciliar(
    forma: FormaDaConclusao,
    aberto_em: &[String],
    unidade: &str,
    falha: Option<FalhaDoEnvio>,
    verificacao: VerificacaoPorLeitura,
) -> Result<DesfechoDaConclusao, ErroConcluir> {
    if let Some(
        falha_do_envio @ FalhaDoEnvio::Envio(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_)),
    ) = falha
    {
        return Err(ErroConcluir::ConclusaoRecusadaPeloSei {
            aberto_em: aberto_em.to_vec(),
            falha_do_envio,
            verificacao: Box::new(verificacao),
        });
    }
    let depois = match verificacao {
        VerificacaoPorLeitura::Lida(siglas) => siglas,
        nao_lida @ (VerificacaoPorLeitura::SituacaoNaoLida(_)
        | VerificacaoPorLeitura::LeituraFalhou(_)) => {
            return Err(ErroConcluir::NaoConfirmadoNaConclusao {
                aberto_em: aberto_em.to_vec(),
                falha_do_envio: falha,
                verificacao: Box::new(nao_lida),
            });
        }
    };
    if depois.iter().any(|sigla| sigla == unidade) {
        return Err(ErroConcluir::ConclusaoNaoAplicada {
            aberto_em: aberto_em.to_vec(),
            depois,
            falha_do_envio: falha,
        });
    }
    Ok(DesfechoDaConclusao::Concluido {
        forma,
        depois,
        reconciliado_por: falha,
    })
}
