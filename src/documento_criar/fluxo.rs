//! Prévia Web e confirmação de documento interno (#246).
//! O formulário é derivado da tela servida, sem executar JS nem repetir escrita.
use super::confirmacao::{ErroConfirmacaoDaCriacao, FotoDaCriacao, postar_e_verificar};
use super::guarda_script::cadastro_oferece_salvar;
use super::{
    EscolhaDoDocumento, cadastro_redirecionado, conferir_cadastro, conferir_tipo, escolha_do_tipo,
    filtro_de_todos, tipos_oferecidos,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{ErroLinkIncluirDocumento, MotivoAbertoEm};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDeSessao, EstadoDoProcesso, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio,
    TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{
    Contador, FalhaDaTela, leitura, obter_tela, siglas_abertas,
};
use crate::processo_obter::{
    ArvoreDoLote, EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle as _;

// A forma de documento_gerar observada no Todos 323eb01 e em
// docs/como-o-sei-funciona/inclusao-documento-interno.md: submit() reescreve
// hdnFlagDocumentoCadastro para "2". Nenhum JavaScript é executado.
// Na UFRJ (SEI 4.1.5), escolher(id) só abre o cadastro do tipo:
// POST de navegação observado, sem inclusão de documento.
// Exibir todos somente quando a lista curta não mostrou o tipo. POST de
// leitura da lista, nunca de criação; exige o script observado da tela.
pub(super) const FILTRAR_TIPOS: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoEscolherTipo,
    formulario: "frmDocumentoEscolherTipo",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFiltroSerie"],
    campos_ocultos_reescritos: &["hdnFiltroSerie"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

pub(super) const ESCOLHER_TIPO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoEscolherTipo,
    formulario: "frmDocumentoEscolherTipo",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnIdSerie"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "docs/como-o-sei-funciona/inclusao-documento-interno.md: escolher(id) abre cadastro",
    },
};

pub(super) const CADASTRAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro"],
    campos_usuario: &["txtDescricao", "rdoNivelAcesso", "selHipoteseLegal"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(super) const CADASTRAR_TEXTO_PADRAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie", "hdnIdTextoPadrao"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro", "hdnIdTextoPadrao"],
    campos_usuario: &[
        "txtDescricao",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtTextoPadrao",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(super) const CADASTRAR_MODELO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoGerar,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnFlagDocumentoCadastro", "hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro"],
    campos_usuario: &[
        "txtDescricao",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtProtocoloDocumentoTextoBase",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoCriadoNoProcesso,
    },
};

pub(crate) struct PedidoCriacao<'a> {
    pub(crate) nup: &'a NumeroProcesso,
    pub(crate) unidade: Option<&'a str>,
    pub(crate) tipo: &'a str,
    pub(crate) descricao: Option<&'a str>,
    pub(crate) nivel: Option<crate::dominio::NivelDeAcesso>,
    pub(crate) hipotese_legal: Option<&'a str>,
    pub(crate) texto_padrao: Option<&'a str>,
    pub(crate) modelo: Option<&'a crate::documento::NumeroDocumento>,
}

/// O resultado não permite representar uma confirmação sem número SEI.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EstadoCriacao {
    Previa,
    Criado {
        numero_sei: String,
        arvore: Box<ArvoreDoLote>,
    },
}

pub(crate) struct ResultadoCriacao {
    pub(crate) nup: String,
    pub(crate) tipo: String,
    pub(crate) unidade: String,
    pub(crate) descricao: Option<String>,
    pub(crate) nivel: Option<crate::dominio::NivelDeAcesso>,
    pub(crate) hipotese_legal: Option<String>,
    pub(crate) requisicoes: u8,
    pub(crate) texto_padrao: Option<super::texto_padrao::TextoPadrao>,
    pub(crate) modelo: Option<String>,
    pub(crate) estado: EstadoCriacao,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroDocumentoCriar {
    Abertura(#[from] ErroProcessoObter),
    OrigemNaoAutorizada,
    UnidadeNaoPublicada,
    SituacaoNaoLida(MotivoAbertoEm),
    ProcessoNaoAbertoNaUnidade,
    Link(#[from] ErroLinkIncluirDocumento),
    LinkNaoPublicado,
    TelaTransporte(#[from] FalhaTransporte),
    TelaRedirecionada,
    SessaoEncerrada(#[source] crate::erro_publico::SessaoEncerrada),
    ListaDeTipos(#[from] super::ErroListaDeTiposDocumento),
    Cadastro(#[from] super::cadastro::ErroCadastroDoDocumento),
    Formulario(#[from] ErroSubmissaoFormulario),
    Nivel(#[from] ErroNivelDeConfirmacao),
    Hipotese(#[from] crate::processo_criar_hipotese::ErroHipotese),
    SubmissaoNaoComprovada,
    ArvoreIncompleta,
    Confirmacao(#[from] ErroConfirmacaoDaCriacao),
    TextoPadrao(#[from] super::texto_padrao::ErroTextoPadrao),
    TextosIniciaisIncompativeis,
    Modelo(#[from] super::modelo::ErroModelo),
}

/// A falha da tela é traduzida para uma causa específica desta operação.
/// O transporte mantém a causa original; redirecionamento e login são fatos.
fn erro_da_tela(falha: FalhaDaTela) -> ErroDocumentoCriar {
    match falha {
        FalhaDaTela::Transporte(falha) => ErroDocumentoCriar::TelaTransporte(falha),
        FalhaDaTela::Redirecionada => ErroDocumentoCriar::TelaRedirecionada,
        FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
            ErroDocumentoCriar::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        }
    }
}

/// Pré-condição independente da sessão: nível público ou restrito com hipótese legal.
/// Uma única regra atende tanto a fronteira CLI quanto o núcleo de escrita.
pub(crate) fn validar_nivel_de_confirmacao(
    nivel: Option<crate::dominio::NivelDeAcesso>,
    hipotese_legal: Option<&str>,
) -> Result<(), ErroNivelDeConfirmacao> {
    if hipotese_legal.is_some() && nivel != Some(crate::dominio::NivelDeAcesso::Restrito) {
        return Err(ErroNivelDeConfirmacao::HipoteseExigeNivelRestrito);
    }
    match nivel {
        Some(crate::dominio::NivelDeAcesso::Publico) => Ok(()),
        Some(crate::dominio::NivelDeAcesso::Restrito) if hipotese_legal.is_some() => Ok(()),
        None => Err(ErroNivelDeConfirmacao::NivelNaoInformado),
        Some(crate::dominio::NivelDeAcesso::Restrito | crate::dominio::NivelDeAcesso::Sigiloso) => {
            Err(ErroNivelDeConfirmacao::NivelRestritoSemHipotese)
        }
    }
}

/// `--confirmar` sem nível válido e hipótese legal quando restrito: recusado antes da sessão.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroNivelDeConfirmacao {
    /// Confirmação exige `--nivel publico` ou `--nivel restrito --hipotese-legal ID#NOME`.
    NivelNaoInformado,
    /// Nível não público exige `--hipotese-legal ID#NOME` antes da escrita.
    NivelRestritoSemHipotese,
    /// `--hipotese-legal` exige `--nivel restrito`.
    HipoteseExigeNivelRestrito,
}

/// Abertura do processo, seleção e cadastro; na confirmação, um único POST
/// seguido de leitura fresca. A prévia nunca envia POST criador.
#[allow(clippy::too_many_lines)] // Fluxo sequencial com uma única fronteira de escrita.
pub(crate) fn executar_criacao<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoCriacao<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
    confirmar: bool,
) -> Result<ResultadoCriacao, ErroDocumentoCriar> {
    // A operação já sabe que não pode criar sem nível explícito ou sem
    // hipótese legal resolvida. Não abrir sequer o processo: GET pode ter
    // efeito de recebimento e não serve a uma escrita que será recusada.
    if pedido.modelo.is_some() && pedido.texto_padrao.is_some() {
        return Err(ErroDocumentoCriar::TextosIniciaisIncompativeis);
    }
    if pedido.hipotese_legal.is_some()
        && pedido.nivel != Some(crate::dominio::NivelDeAcesso::Restrito)
    {
        return Err(ErroDocumentoCriar::Nivel(
            ErroNivelDeConfirmacao::HipoteseExigeNivelRestrito,
        ));
    }
    if confirmar {
        validar_nivel_de_confirmacao(pedido.nivel, pedido.hipotese_legal)?;
    }
    if let Some(escrita) = if pedido.texto_padrao.is_some() {
        Some(crate::origem_de_treinamento::Escrita::DocumentoCriarTextoPadrao)
    } else if pedido.modelo.is_some() {
        Some(crate::origem_de_treinamento::Escrita::DocumentoCriarModelo)
    } else {
        None
    } {
        crate::origem_de_treinamento::exigir(escrita, sessao.origem)
            .map_err(|_| ErroDocumentoCriar::OrigemNaoAutorizada)?;
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroDocumentoCriar::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let (aberto, acoes) = abrir_para_escrever(
        sessao,
        &leitura(pedido.nup, pedido.unidade, true),
        indice,
        &mut rede,
    )?;
    let unidade = aberto
        .unidade
        .ok_or(ErroDocumentoCriar::UnidadeNaoPublicada)?;
    let abertas =
        siglas_abertas(&aberto.arvore.aberto_em).map_err(ErroDocumentoCriar::SituacaoNaoLida)?;
    if !abertas.contains(&unidade) {
        return Err(ErroDocumentoCriar::ProcessoNaoAbertoNaUnidade);
    }
    let link = acoes.incluir?.ok_or(ErroDocumentoCriar::LinkNaoPublicado)?;
    let cookie = acoes.cookie.clone();
    let (mut html_lista, mime_lista) =
        obter_tela(&mut rede, &cookie, link.as_str()).map_err(erro_da_tela)?;
    let mut tipos = tipos_oferecidos(&html_lista)?;
    // A lista inicial pode conter só os tipos recentes. Mesmo quando
    // o nome já aparece, a lista completa precisa confirmar sua unicidade:
    // outra série com o mesmo nome pode estar oculta pelo filtro.
    if filtro_de_todos(&html_lista)? {
        let codificacao =
            codificacao_da_tela(&mime_lista).ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
        let servida = TelaServida {
            url: link.as_str(),
            html: &html_lista,
            codificacao,
        };
        let submissao = derivar_submissao(
            &FILTRAR_TIPOS,
            &instalacao,
            &servida,
            Some(unidade.as_str()),
            &[("hdnFiltroSerie", "T")],
        )?;
        let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
            rede.post(post, cookie)
        })?;
        // A evidência conhecida é o HTML da lista completa. Nunca seguir
        // 302 desconhecido nem repetir o POST da mudança de filtro.
        let RespostaDoEnvio::Html(completa) = resposta else {
            return Err(ErroDocumentoCriar::SubmissaoNaoComprovada);
        };
        html_lista = completa;
        tipos = tipos_oferecidos(&html_lista)?;
    }
    conferir_tipo(pedido.tipo, &tipos)?;
    let escolha = escolha_do_tipo(
        &instalacao,
        &html_lista,
        &aberto.arvore.processo.id,
        pedido.tipo,
    )?;
    let url_do_cadastro = match escolha {
        EscolhaDoDocumento::Link(url) => url,
        EscolhaDoDocumento::Formulario(id_serie) => {
            let codificacao = codificacao_da_tela(&mime_lista)
                .ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
            let servida = TelaServida {
                url: link.as_str(),
                html: &html_lista,
                codificacao,
            };
            let submissao = derivar_submissao(
                &ESCOLHER_TIPO,
                &instalacao,
                &servida,
                Some(unidade.as_str()),
                &[("hdnIdSerie", id_serie.as_str())],
            )?;
            // Escolher o tipo só navega ao cadastro. 302 não é seguido
            // automaticamente; a Location assinada é validada antes do GET.
            let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
                rede.post(post, cookie)
            })?;
            let RespostaDoEnvio::Redirecionamento(redirect) = resposta else {
                return Err(ErroDocumentoCriar::SubmissaoNaoComprovada);
            };
            cadastro_redirecionado(
                &instalacao,
                redirect
                    .localizacao()
                    .ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?,
                &aberto.arvore.processo.id,
            )?
        }
    };
    let (html_cadastro, mime_cadastro) =
        obter_tela(&mut rede, &cookie, &url_do_cadastro).map_err(erro_da_tela)?;
    conferir_cadastro(&html_cadastro, pedido.tipo, pedido.descricao, pedido.nivel)?;
    let texto_padrao = if let Some(nome) = pedido.texto_padrao {
        let codificacao = codificacao_da_tela(&mime_cadastro)
            .ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
        let tela = TelaServida {
            url: &url_do_cadastro,
            html: &html_cadastro,
            codificacao,
        };
        Some(super::texto_padrao::resolver(
            &mut rede,
            &instalacao,
            &tela,
            &cookie,
            nome,
        )?)
    } else {
        None
    };
    let modelo = pedido
        .modelo
        .map(|numero| super::modelo::conferir(&html_cadastro, numero))
        .transpose()?;
    let id_hipotese = if pedido.nivel == Some(crate::dominio::NivelDeAcesso::Restrito) {
        let codificacao = codificacao_da_tela(&mime_cadastro)
            .ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
        let tela = TelaServida {
            url: &url_do_cadastro,
            html: &html_cadastro,
            codificacao,
        };
        let mut requisicoes_ajax = 0u32;
        Some(crate::processo_criar_hipotese::resolver(
            &mut rede,
            &instalacao,
            &tela,
            &cookie,
            &mut requisicoes_ajax,
            pedido.hipotese_legal,
        )?)
    } else {
        None
    };
    let previa = ResultadoCriacao {
        nup: pedido.nup.as_str().to_owned(),
        tipo: pedido.tipo.to_owned(),
        unidade,
        descricao: pedido.descricao.map(str::to_owned),
        nivel: pedido.nivel,
        hipotese_legal: id_hipotese.clone(),
        requisicoes: rede.feitas(),
        texto_padrao,
        modelo,
        estado: EstadoCriacao::Previa,
    };
    if !confirmar {
        return Ok(previa);
    }
    if !cadastro_oferece_salvar(&html_cadastro) {
        return Err(ErroDocumentoCriar::SubmissaoNaoComprovada);
    }
    // Pasta fechada oculta documentos: impossível provar uma criação única.
    if aberto.arvore.pastas_nao_carregadas() {
        return Err(ErroDocumentoCriar::ArvoreIncompleta);
    }
    let codificacao =
        codificacao_da_tela(&mime_cadastro).ok_or(ErroDocumentoCriar::SubmissaoNaoComprovada)?;
    let servida = TelaServida {
        url: &url_do_cadastro,
        html: &html_cadastro,
        codificacao,
    };
    let nivel_valor = if pedido.nivel == Some(crate::dominio::NivelDeAcesso::Restrito) {
        "1"
    } else {
        "0"
    };
    let mut campos = vec![
        ("hdnFlagDocumentoCadastro", "2"),
        ("rdoNivelAcesso", nivel_valor),
    ];
    if let Some(ref hipotese) = previa.hipotese_legal {
        campos.push(("selHipoteseLegal", hipotese.as_str()));
    }
    if let Some(descricao) = pedido.descricao {
        campos.push(("txtDescricao", descricao));
    }
    let operacao = if let Some(ref texto) = previa.texto_padrao {
        campos.push(("rdoTextoInicial", "T"));
        campos.push(("txtTextoPadrao", texto.nome.as_str()));
        campos.push(("hdnIdTextoPadrao", texto.id.as_str()));
        &CADASTRAR_TEXTO_PADRAO
    } else if let Some(ref modelo) = previa.modelo {
        campos.push(("rdoTextoInicial", "D"));
        campos.push(("txtProtocoloDocumentoTextoBase", modelo.as_str()));
        &CADASTRAR_MODELO
    } else {
        &CADASTRAR
    };
    let submissao = derivar_submissao(
        operacao,
        &instalacao,
        &servida,
        Some(previa.unidade.as_str()),
        &campos,
    )?;
    // O POST é consumido exatamente uma vez. Independentemente da resposta,
    // a conferência seguinte é uma nova leitura do processo, jamais retry.
    let foto_antes = FotoDaCriacao::da_arvore(&aberto.arvore);
    let mut arvore = None;
    let numero = postar_e_verificar(
        &mut rede,
        submissao,
        sessao.cookie,
        &foto_antes,
        pedido.tipo,
        crate::visao_do_controle::EnvioDoControle::post,
        |rede| {
            let (depois, acoes) = abrir_para_escrever(
                sessao,
                &leitura(pedido.nup, pedido.unidade, false),
                indice,
                rede,
            )?;
            arvore = Some(Box::new(ArvoreDoLote {
                nup: depois.arvore.processo.nup.clone(),
                id_procedimento: depois.arvore.processo.id.clone(),
                html: acoes.html_da_arvore,
                unidade: depois.unidade,
                resolvido_por: depois.resolvido_por,
            }));
            Ok(FotoDaCriacao::da_arvore(&depois.arvore))
        },
    )?;
    Ok(ResultadoCriacao {
        requisicoes: rede.feitas(),
        estado: EstadoCriacao::Criado {
            numero_sei: numero,
            arvore: arvore.ok_or(ErroConfirmacaoDaCriacao::NaoConfirmado)?,
        },
        ..previa
    })
}

#[cfg(test)]
#[path = "tests_fluxo.rs"]
mod tests;

#[cfg(test)]
#[path = "tests_confirmacao.rs"]
mod tests_confirmacao;

#[cfg(test)]
#[path = "tests_confirmacao_recusas.rs"]
mod tests_confirmacao_recusas;

#[cfg(test)]
#[path = "tests_integracao.rs"]
mod tests_integracao;
