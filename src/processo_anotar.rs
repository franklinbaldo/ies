//! Prévia e registro único de anotação a partir do formulário servido.
//! A releitura da mesma identidade ocorre após o POST, sem retry.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::MotivoAbertoEm;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ErroSubmissaoFormulario, FalhaNaTentativa, RespostaDoEnvio, TelaServida,
    consulta_do_controlador, derivar_submissao, tentar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{
    Contador, FalhaDaTela, leitura, obter_tela, siglas_abertas,
};
use crate::processo_enviar::REGISTRAR_ANOTACAO;
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle as _;

/// Intenção exclusiva de consulta, registro ou retirada.
pub(crate) enum Intencao<'a> {
    Consulta,
    Registro {
        texto: Option<&'a str>,
        prioridade: Option<bool>,
        alterar: bool,
        confirmar: bool,
    },
    Retirada {
        confirmar: bool,
    },
}

pub(crate) struct Previa {
    pub(crate) nup: String,
    pub(crate) id_procedimento: String,
    pub(crate) unidade: String,
    pub(crate) texto: String,
    pub(crate) prioridade: bool,
    pub(crate) anotacao_antes: String,
    pub(crate) prioridade_antes: bool,
    pub(crate) requisicoes: u8,
    pub(crate) alterado: bool,
}

/// `--texto` vazio ou só com espaços.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) struct TextoDaAnotacaoVazio;

/// `--texto`: o clap recusa o vazio (saída 2) antes da sessão.
pub(crate) fn texto_da_anotacao(texto: &str) -> Result<String, TextoDaAnotacaoVazio> {
    if texto.trim().is_empty() {
        Err(TextoDaAnotacaoVazio)
    } else {
        Ok(texto.to_owned())
    }
}

/// Um erro por causa; o diagnóstico é derivado do tipo Rust.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroAnotar {
    Abertura(#[from] ErroProcessoObter),
    LinkDasAnotacoes(#[from] crate::arvore_processo::ErroLinkDasAnotacoes),
    LeituraDaAnotacao(#[from] crate::processo_enviar::ErroLeituraDaAnotacao),
    Transporte(#[from] FalhaTransporte),
    TelaRedirecionada,
    SessaoEncerrada(#[source] crate::erro_publico::SessaoEncerrada),
    UnidadeNaoPublicada,
    SituacaoNaoLida(MotivoAbertoEm),
    ProcessoForaDaUnidade,
    AnotacaoNaoOferecida,
    AnotacaoJaPresente,
    SalvarNaoOferecido,
    OrigemNaoAutorizada,
    CharsetNaoSuportado,
    Formulario(#[from] ErroSubmissaoFormulario),
    NaoConfirmado,
    RecusadoPeloSei {
        #[source]
        causa: ErroSubmissaoFormulario,
        anotacao_confere: Result<bool, Box<ErroAnotar>>,
    },
    NaoConfirmadoAposFalhaDoEnvio {
        #[source]
        causa: ErroSubmissaoFormulario,
        anotacao_confere: Result<bool, Box<ErroAnotar>>,
    },
    /// A tela não foi relida depois do POST único; o efeito fica incerto.
    ReleituraFalhou(#[source] FalhaDaTela),
}

/// A prévia não altera a anotação; confirmação tenta exatamente um POST.
pub(crate) fn executar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    intencao: &Intencao<'_>,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAnotar> {
    let mut rede = Contador::novo(envio);
    let (aberto, acoes) =
        abrir_para_escrever(sessao, &leitura(nup, unidade, true), indice, &mut rede)?;
    let unidade = aberto.unidade.ok_or(ErroAnotar::UnidadeNaoPublicada)?;
    let abertas = siglas_abertas(&aberto.arvore.aberto_em).map_err(ErroAnotar::SituacaoNaoLida)?;
    if !abertas.contains(&unidade) {
        return Err(ErroAnotar::ProcessoForaDaUnidade);
    }
    let id = aberto.arvore.processo.id;
    let url = acoes.anotacoes?.ok_or(ErroAnotar::AnotacaoNaoOferecida)?;
    let cookie = acoes.cookie.clone();
    let (html, mime) = obter_tela(&mut rede, &cookie, &url).map_err(|falha| match falha {
        FalhaDaTela::Transporte(erro) => ErroAnotar::Transporte(erro),
        FalhaDaTela::Redirecionada => ErroAnotar::TelaRedirecionada,
        FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
            ErroAnotar::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        }
    })?;
    let antes = crate::processo_enviar::ler_anotacao(&html, &id)?;
    let anotacao_antes = antes.texto;
    let prioridade_antes = antes.prioridade;
    let (texto_alvo, prioridade_alvo, confirmar, remover, alterar, texto_informado) =
        match intencao {
            Intencao::Consulta => (
                anotacao_antes.clone(),
                prioridade_antes,
                false,
                false,
                false,
                false,
            ),
            Intencao::Registro {
                texto,
                prioridade,
                alterar,
                confirmar,
            } => (
                texto.unwrap_or(&anotacao_antes).to_owned(),
                prioridade.unwrap_or(prioridade_antes),
                *confirmar,
                false,
                *alterar,
                texto.is_some(),
            ),
            Intencao::Retirada { confirmar } => {
                (String::new(), false, *confirmar, true, false, false)
            }
        };
    // Retirada com anotação comprovadamente vazia e sem prioridade dispensa POST.
    let alterado = if confirmar && (!remover || !anotacao_antes.is_empty() || prioridade_antes) {
        if !remover && texto_informado && !alterar && !anotacao_antes.trim().is_empty() {
            return Err(ErroAnotar::AnotacaoJaPresente);
        }
        if !crate::processo_enviar::salvar_oferecido(&html)? {
            return Err(ErroAnotar::SalvarNaoOferecido);
        }
        let instalacao =
            Instalacao::interpretar(sessao.origem).ok_or(ErroAnotar::OrigemNaoAutorizada)?;
        let codificacao = codificacao_da_tela(&mime).ok_or(ErroAnotar::CharsetNaoSuportado)?;
        let servida = TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let mut campos = vec![("txaDescricao", texto_alvo.as_str())];
        if prioridade_alvo {
            campos.push(("chkSinPrioridade", "on"));
        }
        let submissao = derivar_submissao(
            &REGISTRAR_ANOTACAO,
            &instalacao,
            &servida,
            None,
            &campos,
        )?;
        let resposta = tentar_submissao_via(submissao, sessao.cookie, |sub, cookie| {
            rede.post(sub, cookie)
        });
        let (resposta_aceita, falha_do_envio) = match resposta {
            Ok(RespostaDoEnvio::Redirecionamento(ref r)) => (
                redirecionamento_esperado(r.localizacao(), r.url_do_envio(), &id),
                None,
            ),
            Ok(_) => (false, None),
            Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => (
                false,
                Some(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem)),
            ),
            Err(FalhaNaTentativa::AposChamarTransporte(erro)) => (false, Some(erro)),
            Err(FalhaNaTentativa::AntesDoTransporte(erro)) => {
                return Err(ErroAnotar::Formulario(erro));
            }
        };
        // A resposta recusada não prova autoria, mesmo se um GET posterior
        // encontrar o estado desejado. Não repetir o POST em nenhum caso.
        let anotacao_confere = obter_tela(&mut rede, &cookie, &url)
            .map_err(ErroAnotar::ReleituraFalhou)
            .and_then(|(html, _)| {
                let lida = crate::processo_enviar::ler_anotacao(&html, &id)?;
                Ok(lida.texto == texto_alvo && lida.prioridade == prioridade_alvo)
            });
        if let Some(causa) = falha_do_envio {
            let anotacao_confere = anotacao_confere.map_err(Box::new);
            return Err(match causa {
                ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_) => {
                    ErroAnotar::RecusadoPeloSei {
                        causa,
                        anotacao_confere,
                    }
                }
                _ => ErroAnotar::NaoConfirmadoAposFalhaDoEnvio {
                    causa,
                    anotacao_confere,
                },
            });
        }
        let confere = anotacao_confere?;
        if !resposta_aceita || !confere {
            return Err(ErroAnotar::NaoConfirmado);
        }
        true
    } else {
        false
    };
    Ok(Previa {
        nup: nup.as_str().to_owned(),
        id_procedimento: id,
        unidade,
        texto: texto_alvo,
        prioridade: prioridade_alvo,
        anotacao_antes,
        prioridade_antes,
        requisicoes: rede.feitas(),
        alterado,
    })
}

/// O 302 não é seguido. A identidade e a ação precisam concordar.
pub(crate) fn redirecionamento_esperado(localizacao: Option<&str>, url: &str, id: &str) -> bool {
    let Some(consulta) = localizacao.and_then(|l| consulta_do_controlador(l, url)) else {
        return false;
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.acao_de_origem() == Ok(AcaoDoSei::AnotacaoRegistrar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(id)
}
#[cfg(test)]
mod acervo;
