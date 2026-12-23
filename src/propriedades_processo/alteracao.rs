//! Alteração cadastral (#877).
//! Confirmação na bancada e no perfil público de assunto observado no PEN3.
use super::tela::{
    ALTERAR_CADASTRO, ajustar_assunto_pen3, espacos, normalizar_quebras, pares_de_alteracao,
};
use super::{ErroPropriedades, FonteDasPropriedades, PropriedadesLidas, ler_propriedades};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::EnderecoRecusado;
use crate::arvore_processo::{conferir_endereco_relativo, ler_link_das_propriedades};
use crate::formulario_web::{
    EfeitoAvaliado, ErroSubmissaoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, Propriedades, SessaoDoProcesso, abrir_para_escrever,
    obter_processo,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};

#[path = "alteracao_assunto.rs"]
mod assunto;
pub(crate) use assunto::{ErroAssunto, resolver as resolver_assunto};

#[path = "alteracao_nivel.rs"]
mod nivel;

#[path = "alteracao_recarga.rs"]
mod recarga;
use recarga::recarregar_tipo;

#[path = "alteracao_releitura.rs"]
mod releitura;

#[path = "alteracao_cli.rs"]
mod cli;
pub(crate) use cli::{AlterarArgs, tentar_alterar};

#[path = "alteracao_composta.rs"]
mod composta;

const ORIGEM_ASSUNTOS_PEN3: &str = "https://sei.orgao3.tramita.processoeletronico.gov.br/sei";

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroAlterar {
    OrigemNaoAutorizada,
    Abertura(#[from] ErroProcessoObter),
    Propriedades(#[from] ErroPropriedades),
    Interessado(#[from] crate::processo_criar_interessados::ErroInteressado),
    Assunto(#[from] assunto::ErroAssunto),
    Hipotese(#[from] crate::processo_criar_hipotese::ErroHipotese),
    Prioridade(#[from] super::prioridade::ErroPrioridade),
    AlteracaoNaoOferecida,
    Tela(#[from] FalhaDaTela),
    CharsetNaoSuportado,
    Formulario(#[from] ErroSubmissaoFormulario),
    ActionForaDaInstalacao,
    ActionRecusada(#[from] EnderecoRecusado),
    EscritaAindaNaoValidada,
    CadastroForaDoPerfilSintetico,
    AssuntoAusente,
    UltimoAssunto,
    AssuntoEmInclusaoERetirada,
    InteressadoEmInclusaoERetirada,
    RemocaoDeAssuntoProtegida,
    TipoNaoOferecidoOuAmbiguo,
    RecargaDoTipoDivergente,
    NaoConfirmadoPorDivergencia(Option<ErroSubmissaoFormulario>),
    NaoConfirmadoPorFalhaDeLeitura {
        envio: Option<ErroSubmissaoFormulario>,
        leitura: Box<ErroProcessoObter>,
    },
}

fn exigir_origem_de_confirmacao(origem: &str, _campo: Campo<'_>) -> Result<(), ErroAlterar> {
    if crate::origem_de_treinamento::exigir(
        crate::origem_de_treinamento::Escrita::ProcessoAlterar,
        origem,
    )
    .is_ok()
    {
        Ok(())
    } else {
        Err(ErroAlterar::EscritaAindaNaoValidada)
    }
}

#[derive(Clone, Copy)]
enum Campo<'a> {
    Especificacao,
    Observacao,
    Textos(&'a str),
    RetirarInteressado,
    IncluirInteressado(&'a str),
    IncluirAssunto(&'a str),
    RetirarAssunto,
    Nivel,
    Tipo,
    TipoComEspecificacao(&'a str),
}

impl Campo<'_> {
    fn perfil_assunto_pen3(self, origem: &str) -> bool {
        origem == ORIGEM_ASSUNTOS_PEN3
            && matches!(self, Self::IncluirAssunto(_) | Self::RetirarAssunto)
    }

    fn anterior(self, cadastro: &PropriedadesLidas, pedida: &str) -> String {
        match self {
            Self::Especificacao | Self::Textos(_) => cadastro.especificacao.clone(),
            Self::Nivel => nivel::anterior(cadastro),
            Self::Tipo | Self::TipoComEspecificacao(_) => {
                format!("{}#{}", cadastro.id_tipo, cadastro.tipo)
            }
            Self::Observacao => normalizar_quebras(&cadastro.observacoes),
            Self::RetirarInteressado | Self::IncluirInteressado(_) => cadastro
                .interessados
                .iter()
                .find(|i| i.id == pedida)
                .map_or_else(String::new, |i| i.id.clone()),
            Self::IncluirAssunto(_) | Self::RetirarAssunto => cadastro
                .assuntos
                .iter()
                .find(|a| a.id == pedida)
                .map_or_else(String::new, |a| a.id.clone()),
        }
    }

    fn necessaria(self, anterior: &str, pedida: &str) -> bool {
        match self {
            Self::RetirarInteressado | Self::RetirarAssunto => !anterior.is_empty(),
            Self::IncluirInteressado(_) | Self::IncluirAssunto(_) => anterior.is_empty(),
            Self::Especificacao
            | Self::Textos(_)
            | Self::Observacao
            | Self::Nivel
            | Self::Tipo
            | Self::TipoComEspecificacao(_) => anterior != pedida,
        }
    }

    fn atualizar(
        self,
        cadastro: &mut PropriedadesLidas,
        pedida: &str,
    ) -> Result<(), ErroPropriedades> {
        match self {
            Self::Especificacao => pedida.clone_into(&mut cadastro.especificacao),
            Self::Textos(observacao) => {
                pedida.clone_into(&mut cadastro.especificacao);
                observacao.clone_into(&mut cadastro.observacoes);
            }
            Self::Nivel => nivel::atualizar(cadastro, pedida)?,
            Self::Tipo | Self::TipoComEspecificacao(_) => {
                let (id, nome) = pedida
                    .split_once('#')
                    .ok_or(ErroPropriedades::TipoDoProcessoInconsistente)?;
                id.clone_into(&mut cadastro.id_tipo);
                nome.clone_into(&mut cadastro.tipo);
            }
            Self::Observacao => pedida.clone_into(&mut cadastro.observacoes),
            Self::RetirarInteressado => cadastro.interessados.retain(|i| i.id != pedida),
            Self::RetirarAssunto => cadastro.assuntos.retain(|a| a.id != pedida),
            Self::IncluirInteressado(nome) => cadastro.interessados.push(super::Interessado {
                id: pedida.to_owned(),
                nome: espacos(nome),
            }),
            Self::IncluirAssunto(rotulo) => cadastro
                .assuntos
                .push(super::tela::assunto_de_opcao(pedida, &espacos(rotulo))?),
        }
        Ok(())
    }
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    nup: &str,
    id: &str,
    campo: Campo<'_>,
    pedida: &str,
    unidade: Option<&str>,
) -> Result<(PropriedadesLidas, SubmissaoDerivada), ErroAlterar> {
    let antes = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
    if matches!(campo, Campo::RetirarAssunto) {
        if !antes.assuntos.iter().any(|a| a.id == pedida) {
            return Err(ErroAlterar::AssuntoAusente);
        }
        if antes.assuntos.iter().all(|a| a.id == pedida) {
            return Err(ErroAlterar::UltimoAssunto);
        }
        if assunto::assunto_bloqueado_na_tela(tela.html, pedida) {
            return Err(ErroAlterar::RemocaoDeAssuntoProtegida);
        }
    }
    let recarga_tipo = match campo {
        Campo::Tipo => true,
        Campo::TipoComEspecificacao(_) => pedida
            .split_once('#')
            .is_some_and(|(alvo, _)| alvo != antes.id_tipo),
        _ => false,
    };
    let mut pares = match campo {
        Campo::Especificacao => {
            pares_de_alteracao(tela.html, pedida, None, None, None, None, None)?
        }
        Campo::Textos(observacao) => {
            pares_de_alteracao(tela.html, pedida, Some(observacao), None, None, None, None)?
        }
        Campo::Observacao => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            Some(pedida),
            None,
            None,
            None,
            None,
        )?,
        Campo::RetirarInteressado => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            Some(pedida),
            None,
            None,
            None,
        )?,
        Campo::IncluirInteressado(nome) => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            Some((pedida, nome)),
            None,
            None,
        )?,
        Campo::IncluirAssunto(rotulo) => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            None,
            Some((pedida, rotulo)),
            None,
        )?,
        Campo::Nivel => nivel::pares(tela.html, &antes, pedida)?,
        Campo::TipoComEspecificacao(texto) if !recarga_tipo => {
            pares_de_alteracao(tela.html, texto, None, None, None, None, None)?
        }
        Campo::Tipo | Campo::TipoComEspecificacao(_) => {
            let (alvo, _) = pedida
                .split_once('#')
                .ok_or(ErroPropriedades::TipoDoProcessoInconsistente)?;
            let mut pares = pares_de_alteracao(
                tela.html,
                &antes.especificacao,
                None,
                None,
                None,
                None,
                None,
            )?;
            for (nome, valor) in &mut pares {
                match *nome {
                    "hdnFlagProcedimentoCadastro" => "1".clone_into(valor),
                    "selTipoProcedimento" => alvo.clone_into(valor),
                    _ => {}
                }
            }
            pares.push(("hdnIdTipoProcedimento", alvo.to_owned()));
            pares
        }
        Campo::RetirarAssunto => pares_de_alteracao(
            tela.html,
            &antes.especificacao,
            None,
            None,
            None,
            None,
            Some(pedida),
        )?,
    };
    if campo.perfil_assunto_pen3(&instalacao.url_base())
        && antes.nivel_de_acesso == super::NivelDeAcesso::Publico
        && antes.id_hipotese_legal.is_none()
        && antes.interessados.is_empty()
        && antes.observacoes.is_empty()
    {
        let inclusao = matches!(campo, Campo::IncluirAssunto(_))
            && !antes.assuntos.iter().any(|a| a.id == pedida);
        ajustar_assunto_pen3(tela.html, inclusao.then_some(pedida), &mut pares)?;
    }
    let refs: Vec<_> = pares.iter().map(|(n, v)| (*n, v.as_str())).collect();
    let operacao = if recarga_tipo {
        OperacaoDeFormulario {
            campos_ocultos_reescritos: &[
                "hdnFlagProcedimentoCadastro",
                "hdnIdTipoProcedimento",
                "hdnAssuntos",
                "hdnInteressadosProcedimento",
                "hdnIdAssunto",
            ],
            efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
                evidencia: "Recarga de tipo flag 1 na bancada sintética",
            },
            ..ALTERAR_CADASTRO
        }
    } else {
        ALTERAR_CADASTRO
    };
    let submissao = derivar_submissao(&operacao, instalacao, tela, unidade, &refs)?;
    let action = submissao
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .ok_or(ErroAlterar::ActionForaDaInstalacao)?;
    conferir_endereco_relativo(instalacao, action, AcaoDoSei::ProcedimentoAlterar, id)?;
    Ok((antes, submissao))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DesfechoAlteracao {
    Previa { necessaria: bool },
    SemMudanca,
    Alterado { reconciliado_por_leitura: bool },
}

impl DesfechoAlteracao {
    pub(super) fn necessaria(self) -> bool {
        matches!(
            self,
            Self::Previa { necessaria: true } | Self::Alterado { .. }
        )
    }

    pub(super) fn confirmado(self) -> bool {
        matches!(self, Self::SemMudanca | Self::Alterado { .. })
    }

    pub(super) fn alterado(self) -> bool {
        matches!(self, Self::Alterado { .. })
    }

    pub(super) fn reconciliado_por_leitura(self) -> bool {
        matches!(
            self,
            Self::Alterado {
                reconciliado_por_leitura: true
            }
        )
    }
}

struct Previa {
    id: String,
    anterior: String,
    pedida: String,
    observacao_anterior: Option<String>,
    especificacao_anterior: Option<String>,
    desfecho: DesfechoAlteracao,
    requisicoes: u8,
}

fn resolver_alvo<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    (nup, id): (&str, &str),
    alteracao: (Campo<'_>, &str),
) -> Result<Option<(String, String)>, ErroAlterar> {
    // Conferir a identidade antes de consultar o autocomplete. A consulta passa
    // pelo mesmo Contador das outras requisições; o contador da criação não é somado.
    let (campo, pedida) = alteracao;
    let resolvido = if matches!(campo, Campo::Nivel) {
        let _ = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
        nivel::consultar(rede, instalacao, tela, cookie, pedida)?;
        None
    } else if matches!(campo, Campo::IncluirInteressado(_)) {
        let _ = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
        let mut consultas = 0;
        let mut contatos = crate::processo_criar_interessados::resolver(
            rede,
            instalacao,
            tela,
            cookie,
            &[pedida.to_owned()],
            &mut consultas,
        )?;
        Some(
            contatos
                .pop()
                .ok_or(crate::processo_criar_interessados::ErroInteressado::NaoOferecido)?,
        )
    } else if matches!(campo, Campo::IncluirAssunto(_)) {
        let _ = ler_propriedades(tela.html, nup, id, FonteDasPropriedades::Alterar)?;
        Some(assunto::resolver(rede, instalacao, tela, cookie, pedida)?)
    } else {
        None
    };
    Ok(resolvido)
}

fn prever<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    alteracao: (Campo<'_>, &str),
    confirmar: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAlterar> {
    let (campo, pedida) = alteracao;
    if confirmar {
        exigir_origem_de_confirmacao(sessao.origem, campo)?;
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
    let tipo_resolvido = if matches!(campo, Campo::Tipo | Campo::TipoComEspecificacao(_)) {
        let _ = ler_propriedades(
            tela.html,
            numero.as_str(),
            &id,
            FonteDasPropriedades::Alterar,
        )?;
        Some(
            super::tela::tipo_oferecido(tela.html, pedida)
                .ok_or(ErroAlterar::TipoNaoOferecidoOuAmbiguo)?,
        )
    } else {
        None
    };
    let pedida = tipo_resolvido.as_deref().unwrap_or(pedida);
    let resolvido = resolver_alvo(
        &mut rede,
        &instalacao,
        &tela,
        &acoes.cookie,
        (numero.as_str(), &id),
        (campo, pedida),
    )?;
    let (campo, pedida) = match &resolvido {
        Some((id, rotulo)) if matches!(campo, Campo::IncluirAssunto(_)) => {
            (Campo::IncluirAssunto(rotulo), id.as_str())
        }
        Some((id, nome)) => (Campo::IncluirInteressado(nome.as_str()), id.as_str()),
        None => (campo, pedida),
    };
    let (antes, submissao) = preparar(
        &instalacao,
        &tela,
        numero.as_str(),
        &id,
        campo,
        pedida,
        aberto.unidade.as_deref(),
    )?;
    let anterior = campo.anterior(&antes, pedida);
    let observacao_anterior = if matches!(campo, Campo::Textos(_)) {
        Some(normalizar_quebras(&antes.observacoes))
    } else {
        None
    };
    let especificacao_anterior = match campo {
        Campo::TipoComEspecificacao(_) => Some(antes.especificacao.clone()),
        _ => None,
    };
    let necessaria = campo.necessaria(&anterior, pedida)
        || matches!(campo, Campo::Textos(obs) if observacao_anterior.as_deref() != Some(obs))
        || matches!(campo, Campo::TipoComEspecificacao(texto) if antes.especificacao != texto);
    let publico =
        antes.nivel_de_acesso == super::NivelDeAcesso::Publico && antes.id_hipotese_legal.is_none();
    let restrito = antes.nivel_de_acesso == super::NivelDeAcesso::Restrito
        && antes.id_hipotese_legal.is_some()
        && antes.hipotese_legal.is_some();
    if confirmar && !matches!(campo, Campo::Nivel | Campo::Tipo) && !publico && !restrito {
        return Err(ErroAlterar::CadastroForaDoPerfilSintetico);
    }
    let desfecho = match (confirmar, necessaria) {
        (false, _) => DesfechoAlteracao::Previa { necessaria },
        (true, false) => DesfechoAlteracao::SemMudanca,
        (true, true) => {
            let mut esperado = antes.clone();
            campo.atualizar(&mut esperado, pedida)?;
            let texto = match campo {
                Campo::TipoComEspecificacao(texto) => texto,
                _ => &antes.especificacao,
            };
            let submissao = if matches!(campo, Campo::Tipo | Campo::TipoComEspecificacao(_))
                && esperado.id_tipo != antes.id_tipo
            {
                recarregar_tipo(
                    sessao,
                    &mut rede,
                    submissao,
                    &instalacao,
                    (numero.as_str(), &id),
                    aberto.unidade.as_deref(),
                    (&mut esperado, texto),
                )?
            } else {
                submissao
            };
            if let Campo::TipoComEspecificacao(texto) = campo {
                texto.clone_into(&mut esperado.especificacao);
            }
            let reconciliado_por_leitura = releitura::enviar_e_reler(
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
            DesfechoAlteracao::Alterado {
                reconciliado_por_leitura,
            }
        }
    };
    Ok(Previa {
        id,
        anterior,
        pedida: pedida.to_owned(),
        observacao_anterior,
        especificacao_anterior,
        desfecho,
        requisicoes: rede.feitas(),
    })
}

// A confirmação do alvo usa identidade do formulário e da action, não o texto.
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "alteracao_tipo_acervo.rs"]
mod tipo_acervo;
