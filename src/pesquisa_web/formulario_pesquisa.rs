//! Formulário `frmPesquisaProtocolo` observado offline nas instalações `unb` e `pen1`
//! (cassettes `processo-busca-*`, interação GET 1), apenas nomes e estrutura.
use super::filtros::{ErroFiltro, FiltrosDaPesquisa, campos_do_contato, derivar_campos};
use super::redirecionamento::{
    ErroRedirecionamentoDaPesquisa, UrlDeTrabalho, interpretar_redirecionamento,
};
use super::regras_formulario::{ErroRegraDoFormularioDePesquisa, PesquisarEm, ler_regras_da_tela};
use super::resposta::{ErroRespostaDaPesquisa, RespostaDaPesquisa, ler_resposta_html};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDeSessao, MarcadorDeResultado, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio,
    SubmissaoDerivada, TelaServida, derivar_submissao, localizar_formulario,
};
#[cfg(test)]
use crate::formulario_web::{RespostaDoPost, enviar_submissao_via};
use crate::instalacao::Instalacao;
use crate::transporte::FalhaTransporte;
#[cfg(test)]
use std::io::Read;

/// Ocultos exigidos na tela da pesquisa e na tela de resultado.
pub(crate) const CAMPOS_OCULTOS_DA_PESQUISA: &[&str] = &[
    "hdnInfraTipoPagina",
    "hdnIdUnidade",
    "hdnIdAssunto",
    "hdnIdAssinante",
    "hdnIdContato",
    "hdnIdUsuarioGerador1",
    "hdnIdUsuarioGerador2",
    "hdnIdUsuarioGerador3",
    "hdnInicio",
];

/// Controles de usuário que a operação preenche (rádio, órgãos e termo; em
/// documentos, também as caixas de tipo servidas marcadas).
pub(crate) const CAMPOS_USUARIO_DA_PESQUISA: &[&str] = &[
    "rdoPesquisarEm",
    "chkSinDocumentosGerados",
    "chkSinDocumentosRecebidos",
    "chkSinConsiderarDocumentos",
    "chkSinTramitacao",
    "chkSinRestringirOrgao",
    "selOrgaoPesquisa[]",
    "txtProtocoloPesquisa",
    "txtNumeroDocumentoPesquisa",
    "txtNomeArvoreDocumentoPesquisa",
    "txtDescricaoPesquisa",
    "txtObservacaoPesquisa",
    "txtContato",
    "chkSinInteressado",
    "chkSinRemetente",
    "chkSinDestinatario",
    "txtUnidade",
    "txtAssunto",
    "txtAssinante",
    "txtUsuarioGerador1",
    "txtUsuarioGerador2",
    "txtUsuarioGerador3",
    "q",
    "selTipoProcedimentoPesquisa",
    "selSeriePesquisa",
    "txtDataInicio",
    "txtDataFim",
    "selData",
    "txtDinValorInicio",
    "txtDinValorFim",
];

/// Respostas 200 reconhecidas: a tabela de resultado ou o aviso de que a
/// pesquisa não devolveu nada (`UnB` 4.0.9, 03/11/2026).
pub(crate) const MARCADORES_DA_RESPOSTA: ResultadoDoEnvio = ResultadoDoEnvio::UmDosMarcadores(&[
    MarcadorDeResultado {
        elemento: "table",
        classe: "pesquisaResultado",
    },
    MarcadorDeResultado {
        elemento: "div",
        classe: "pesquisaSemResultado",
    },
]);

/// O servidor pode lembrar página/filtro da sessão
/// (docs/como-o-sei-funciona/tabelas-e-paginacao.md): não é consulta pura.
pub(crate) const PESQUISAR_PROTOCOLO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ProtocoloPesquisar,
    formulario: "frmPesquisaProtocolo",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmPesquisar"),
    campos_ocultos_exigidos: CAMPOS_OCULTOS_DA_PESQUISA,
    campos_ocultos_reescritos: &[
        "hdnIdUnidade",
        "hdnIdAssunto",
        "hdnIdAssinante",
        "hdnIdContato",
        "hdnIdUsuarioGerador1",
        "hdnIdUsuarioGerador2",
        "hdnIdUsuarioGerador3",
    ],
    campos_usuario: CAMPOS_USUARIO_DA_PESQUISA,
    resultado: MARCADORES_DA_RESPOSTA,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroPesquisaProtocolo {
    Filtro(#[from] ErroFiltro),
    RegraDoFormulario(#[from] ErroRegraDoFormularioDePesquisa),
    Submissao(#[from] ErroSubmissaoFormulario),
    Redirecionamento(#[from] ErroRedirecionamentoDaPesquisa),
    Resposta(#[from] ErroRespostaDaPesquisa),
}

impl ErroPesquisaProtocolo {
    /// A sessão do SEI acabou (decide o relogin único): por `match` no tipo, sem
    /// percorrer a cadeia `source()`.
    pub(crate) fn sessao_encerrada(&self) -> bool {
        match self {
            Self::Submissao(erro) => erro.sessao_encerrada(),
            Self::Filtro(_)
            | Self::RegraDoFormulario(_)
            | Self::Redirecionamento(_)
            | Self::Resposta(_) => false,
        }
    }
}

/// Deriva o POST da pesquisa por protocolo em processos, sem rede.
#[cfg(test)]
pub(crate) fn derivar_pesquisa_de_protocolo(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade_solicitada: &str,
    protocolo: &str,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let pedido = (unidade_solicitada, protocolo);
    derivar_pesquisa_em(PesquisarEm::Processos, instalacao, tela, pedido)
}

/// Deriva o POST da pesquisa por protocolo em `em`, sem rede. O rádio, as
/// caixas e os órgãos vêm da tela servida pelas regras de
/// `regras_formulario`; o chamador informa a unidade e o protocolo.
#[cfg(test)]
pub(crate) fn derivar_pesquisa_em(
    em: PesquisarEm,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (unidade_solicitada, protocolo): (&str, &str),
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let operacao = &PESQUISAR_PROTOCOLO;
    let pedido = (unidade_solicitada, protocolo, None);
    derivar_com(
        operacao,
        em,
        instalacao,
        tela,
        pedido,
        FiltrosDaPesquisa::default(),
    )
}

/// Os filtros integram o mesmo POST, sem GET adicional.
pub(crate) fn derivar_pesquisa_em_filtrada(
    em: PesquisarEm,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    pedido: (&str, &str),
    filtros: FiltrosDaPesquisa<'_>,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    derivar_com(
        &PESQUISAR_PROTOCOLO,
        em,
        instalacao,
        tela,
        (pedido.0, pedido.1, None),
        filtros,
    )
}

/// Deriva o POST de `navegar(inicio)` em processos.
#[cfg(test)]
pub(crate) fn derivar_pagina_da_pesquisa(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade_solicitada: &str,
    protocolo: &str,
    inicio: u64,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let pedido = (unidade_solicitada, protocolo);
    derivar_pagina_em(PesquisarEm::Processos, instalacao, tela, pedido, inicio)
}

/// Deriva o POST de `navegar(inicio)` a partir da tela de resultado: mesmas
/// regras do `onsubmit`, sem botão, com `hdnInicio = inicio`.
#[cfg(test)]
pub(crate) fn derivar_pagina_em(
    em: PesquisarEm,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (unidade_solicitada, protocolo): (&str, &str),
    inicio: u64,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let inicio = inicio.to_string();
    let operacao = &super::paginacao::PAGINAR_PESQUISA_DE_PROTOCOLO;
    let pedido = (unidade_solicitada, protocolo, Some(inicio.as_str()));
    derivar_com(
        operacao,
        em,
        instalacao,
        tela,
        pedido,
        FiltrosDaPesquisa::default(),
    )
}

pub(crate) fn derivar_pagina_em_filtrada(
    em: PesquisarEm,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    pedido: (&str, &str),
    inicio: u64,
    filtros: FiltrosDaPesquisa<'_>,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let inicio = inicio.to_string();
    derivar_com(
        &super::paginacao::PAGINAR_PESQUISA_DE_PROTOCOLO,
        em,
        instalacao,
        tela,
        (pedido.0, pedido.1, Some(inicio.as_str())),
        filtros,
    )
}

pub(super) fn ids_orgaos_da_tela(
    html: &crate::tela_html::HtmlServido,
    pedidos: &[String],
) -> Result<Vec<String>, ErroPesquisaProtocolo> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, PESQUISAR_PROTOCOLO.formulario)?;
    let tags: Vec<_> = form.descendentes().collect();
    super::regras_formulario::orgaos_selecionados(&tags, pedidos, false).map_err(Into::into)
}

pub(super) fn conferir_orgaos(
    html: &crate::tela_html::HtmlServido,
    esperados: &[String],
) -> Result<(), ErroPesquisaProtocolo> {
    let observados = ids_orgaos_da_tela(html, &[])?;
    conferir_ids_orgaos(&observados, esperados)
}

fn conferir_ids_orgaos(
    observados: &[String],
    esperados: &[String],
) -> Result<(), ErroPesquisaProtocolo> {
    let mut observados: Vec<_> = observados.iter().collect();
    let mut esperados: Vec<_> = esperados.iter().collect();
    observados.sort_unstable();
    esperados.sort_unstable();
    if observados != esperados {
        return Err(ErroRegraDoFormularioDePesquisa::OrgaosGeradoresDivergentesNaResposta.into());
    }
    Ok(())
}

fn derivar_com(
    operacao: &OperacaoDeFormulario,
    em: PesquisarEm,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (unidade_solicitada, protocolo, inicio): (&str, &str, Option<&str>),
    filtros: FiltrosDaPesquisa<'_>,
) -> Result<SubmissaoDerivada, ErroPesquisaProtocolo> {
    let excessiva = || {
        ErroPesquisaProtocolo::Submissao(ErroSubmissaoFormulario::Transporte(
            FalhaTransporte::RespostaExcessiva,
        ))
    };
    if tela.html.len() > crate::MAX_HTML_BYTES {
        return Err(excessiva());
    }
    // As recusas de instalação e unidade vêm de `derivar_submissao`, depois
    // destas regras; ler a tela em memória não tem efeito.
    let dom = crate::tela_html::arvore(tela.html);
    let form = localizar_formulario(&dom, operacao.formulario)?;
    if filtros.tipo_documental.is_some() && em != PesquisarEm::Documentos {
        return Err(ErroFiltro::CriterioNaoOferecidoPelaTela.into());
    }
    let paginando = inicio.is_some();
    let orgaos = if paginando && filtros.orgaos_resolvidos.is_some() {
        &[][..]
    } else {
        filtros
            .avancados
            .map_or(&[][..], |opcoes| opcoes.orgao_gerador.as_slice())
    };
    let assinante = filtros
        .selecoes
        .iter()
        .any(|s| s.oculto() == "hdnIdAssinante");
    let regras = ler_regras_da_tela(
        form,
        em,
        filtros.tipo_documental,
        orgaos,
        paginando,
        assinante,
    )?;
    if paginando && let Some(esperados) = filtros.orgaos_resolvidos {
        conferir_ids_orgaos(&regras.orgaos_selecionados, esperados)?;
    }
    if inicio.is_some() && filtros.tipo_documental.is_some() {
        let eco = ler_regras_da_tela(form, em, None, orgaos, paginando, assinante)?;
        if eco.caixas_de_documento != regras.caixas_de_documento {
            return Err(ErroFiltro::CriterioNaoOferecidoPelaTela.into());
        }
    }
    // O navegador conta `maxlength` em unidades UTF-16; termo maior não
    // seria digitável na tela servida e não sai em POST.
    let maxlength = regras.maxlength_do_termo;
    if usize::try_from(maxlength).is_ok_and(|maximo| protocolo.encode_utf16().count() > maximo) {
        return Err(ErroPesquisaProtocolo::RegraDoFormulario(
            ErroRegraDoFormularioDePesquisa::TermoAcimaDoMaxlengthDaTela { maxlength },
        ));
    }
    let mut campos = vec![("rdoPesquisarEm", regras.opcao.as_str())];
    campos.extend(
        regras
            .caixas_de_documento
            .iter()
            .map(|(nome, valor)| (*nome, valor.as_str())),
    );
    campos.push(("txtProtocoloPesquisa", protocolo));
    let mut extras = derivar_campos(form, em == PesquisarEm::Documentos, filtros)?;
    let tags: Vec<_> = form.descendentes().collect();
    extras.extend(super::selecoes::campos(
        &tags,
        filtros.selecoes,
        filtros.avancados,
        paginando,
    )?);
    if let Some(contato) = filtros.contato {
        if em != PesquisarEm::Processos {
            return Err(ErroFiltro::CriterioNaoOferecidoPelaTela.into());
        }
        let mut campos_contato = campos_do_contato(form, contato, inicio.is_some())?;
        if inicio.is_some() {
            // O ID já foi conferido no eco; navegar só reescreve hdnInicio.
            campos_contato.retain(|(nome, _)| *nome != "hdnIdContato");
        }
        extras.extend(campos_contato);
    }
    campos.extend(extras.iter().map(|(nome, valor)| (*nome, valor.as_str())));
    campos.extend(
        regras
            .orgaos_selecionados
            .iter()
            .map(|valor| ("selOrgaoPesquisa[]", valor.as_str())),
    );
    if let Some(inicio) = inicio {
        campos.push(("hdnInicio", inicio));
    }
    derivar_submissao(
        operacao,
        instalacao,
        tela,
        Some(unidade_solicitada),
        &campos,
    )
    .map_err(ErroPesquisaProtocolo::Submissao)
}

/// Resposta classificada, o HTML 200 (para a paginação) e, no 302, a URL
/// de trabalho conferida (só `ies processo NUP` a abre).
pub(crate) struct EnvioInterpretado<R = RespostaDaPesquisa> {
    pub(crate) resposta: R,
    pub(crate) html: Option<crate::tela_html::HtmlServido>,
    pub(crate) trabalho: Option<UrlDeTrabalho>,
}

/// A resposta do envio interpretada: o 302 vira o identificador e a URL
/// conferida (nunca seguida aqui) e o 200 é classificado.
pub(crate) fn interpretar_envio(
    resposta: RespostaDoEnvio,
    instalacao: &Instalacao,
) -> Result<EnvioInterpretado, ErroPesquisaProtocolo> {
    match resposta {
        RespostaDoEnvio::Html(html) => ler_resposta_html(&html)
            .map(|resposta| EnvioInterpretado {
                resposta,
                html: Some(html),
                trabalho: None,
            })
            .map_err(ErroPesquisaProtocolo::Resposta),
        RespostaDoEnvio::Redirecionamento(redirecionamento) => {
            interpretar_redirecionamento(redirecionamento, instalacao)
                .map(|p| EnvioInterpretado {
                    resposta: RespostaDaPesquisa::ProcessoUnico { id: p.id },
                    html: None,
                    trabalho: Some(p.trabalho),
                })
                .map_err(ErroPesquisaProtocolo::Redirecionamento)
        }
    }
}

/// Falha do envio; sem marcador reconhecido (nem tabela, nem aviso de
/// "sem resultado", nem validação) é `resposta_da_pesquisa_nao_reconhecida`.
pub(crate) fn falha_do_envio(erro: ErroSubmissaoFormulario) -> ErroPesquisaProtocolo {
    match erro {
        ErroSubmissaoFormulario::MarcadorDeResultadoAusenteNaResposta => {
            ErroPesquisaProtocolo::Resposta(
                ErroRespostaDaPesquisa::RespostaDaPesquisaNaoReconhecida,
            )
        }
        outro @ (ErroSubmissaoFormulario::EfeitoDaOperacaoNaoAvaliado
        | ErroSubmissaoFormulario::UnidadeDaTelaDiferenteDaSolicitada
        | ErroSubmissaoFormulario::UnidadeNaoInformada
        | ErroSubmissaoFormulario::FormulariosComMesmoIdentificadorNaTela
        | ErroSubmissaoFormulario::MetodoDoFormularioDiferenteDePost
        | ErroSubmissaoFormulario::EnctypeDoFormularioNaoUrlencoded
        | ErroSubmissaoFormulario::AcceptCharsetPublicadoNoFormulario
        | ErroSubmissaoFormulario::AcaoDoFormularioNaoEhUrlHttps
        | ErroSubmissaoFormulario::AcaoDoFormularioForaDaInstalacao
        | ErroSubmissaoFormulario::AcaoDoFormularioDiferenteDaOperacao
        | ErroSubmissaoFormulario::AcaoDoFormularioSemInfraHashUnico
        | ErroSubmissaoFormulario::ConsultaDaAcaoIlegivel(_)
        | ErroSubmissaoFormulario::CampoOcultoAusenteNoFormulario { .. }
        | ErroSubmissaoFormulario::CampoOcultoRepetidoNoFormulario { .. }
        | ErroSubmissaoFormulario::HdnAcaoPublicadoSemRegraDaOperacao
        | ErroSubmissaoFormulario::CampoForaDaListaDaOperacao { .. }
        | ErroSubmissaoFormulario::CampoNaoPublicadoPeloFormulario { .. }
        | ErroSubmissaoFormulario::CampoInformadoMaisDeUmaVez { .. }
        | ErroSubmissaoFormulario::CampoCriadoPeloScriptJaPublicado { .. }
        | ErroSubmissaoFormulario::ValorNaoRepresentavelNaCodificacao { .. }
        | ErroSubmissaoFormulario::TelaDeLoginRecebidaAposEnvio
        | ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_)
        | ErroSubmissaoFormulario::Transporte(_)
        | ErroSubmissaoFormulario::AcaoDoFormularioAusente
        | ErroSubmissaoFormulario::BotaoDeEnvioAusenteNoFormulario
        | ErroSubmissaoFormulario::BotoesDeEnvioRepetidosNoFormulario
        | ErroSubmissaoFormulario::FormularioAusenteNaTela
        | ErroSubmissaoFormulario::IdentificacaoDaUnidadeAusenteNaTela
        | ErroSubmissaoFormulario::IdentificacoesDaUnidadeRepetidasNaTela(_)) => {
            ErroPesquisaProtocolo::Submissao(outro)
        }
    }
}

/// Envia uma vez e interpreta a resposta; o 302 nunca é seguido. O fluxo do
/// comando usa as mesmas peças (`interpretar_envio`) guardando o HTML.
#[cfg(test)]
pub(crate) fn pesquisar_protocolo_via<R: Read, F>(
    submissao: SubmissaoDerivada,
    instalacao: &Instalacao,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    enviar: F,
) -> Result<RespostaDaPesquisa, ErroPesquisaProtocolo>
where
    F: FnOnce(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
{
    let resposta = enviar_submissao_via(submissao, cookie, enviar).map_err(falha_do_envio)?;
    interpretar_envio(resposta, instalacao).map(|e| e.resposta)
}

#[cfg(test)]
#[path = "tests_formulario_pesquisa.rs"]
mod tests;

#[cfg(test)]
#[path = "tests_pesquisa_envio.rs"]
mod tests_envio;
