//! Prévia Web do documento externo PDF (#332): lê lista e cadastro recarregado.
//! A única escrita de documento segue desabilitada até upload + cadastro + releitura.
use super::FalhaPdf;
use super::cadastro::FalhaCadastroExterno;
use super::cadastro_envio::{FormatoExterno, OpcoesCadastro};
use super::confirmacao::FalhaConfirmacao;
use super::escolha::ErroEscolhaExterna;
use super::fluxo_confirmar::CampoExigidoDoCadastro;
use super::{
    PdfLocal,
    cadastro::{CadastroExterno, observar_cadastro_arquivo},
    confirmacao::FotoProcesso,
    escolha::{EscolhaExterna, escolher_externo, identificar_tipo},
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::ErroLinkIncluirDocumento;
use crate::arvore_processo::MotivoAbertoEm;
use crate::arvore_processo::endereco::EnderecoRecusado;
use crate::arvore_processo::endereco::conferir_endereco_com_identidade_repetida;
use crate::formulario_web::{
    CodificacaoDaTela, ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario,
    ErroSubmissaoFormulario, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{
    Contador, FalhaDaTela, leitura, obter_tela, siglas_abertas,
};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle as _;

const ESCOLHER_EXTERNO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoEscolherTipo,
    formulario: "frmDocumentoEscolherTipo",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnIdSerie"],
    campos_ocultos_reescritos: &["hdnIdSerie"],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "Todos tests/test_documento_juntar_010.py: escolher(-1) navega ao cadastro",
    },
};

const RECARREGAR_TIPO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoReceber,
    formulario: "frmDocumentoCadastro",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnIdSerie", "hdnFlagDocumentoCadastro"],
    campos_ocultos_reescritos: &["hdnIdSerie"],
    campos_usuario: &["selSerie"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "Todos documento_externo.py: recarga tipo com flag 1 não cadastra documento",
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NivelAcessoExterno<'a> {
    pub(crate) nivel: crate::dominio::NivelDeCriacao,
    pub(crate) hipotese_legal: Option<&'a str>,
}

impl NivelAcessoExterno<'_> {
    #[cfg(test)]
    pub(crate) fn publico() -> Self {
        Self {
            nivel: crate::dominio::NivelDeCriacao::Publico,
            hipotese_legal: None,
        }
    }
}

pub(crate) struct PreviaExterna {
    pub(crate) unidade: String,
    pub(crate) id_tipo: String,
    pub(crate) limite_pdf_bytes: u64,
    pub(crate) campos_oferecidos: Vec<String>,
    pub(crate) tipos_conferencia: Vec<(String, String)>,
    pub(crate) formato: FormatoExterno,
    pub(crate) tipo_conferencia: Option<String>,
    pub(crate) nivel: crate::dominio::NivelDeCriacao,
    pub(crate) hipotese_legal: Option<String>,
}

/// Material exato da mesma navegação que ofereceu a prévia ao usuário.
/// URLs assinadas e HTML não são expostos na apresentação nem em Debug.
pub(crate) struct CadastroPreparado {
    pub(crate) previa: PreviaExterna,
    pub(crate) cadastro: CadastroExterno,
    pub(crate) url_cadastro: String,
    pub(crate) html_cadastro: crate::tela_html::HtmlServido,
    pub(crate) codificacao: CodificacaoDaTela,
    pub(crate) foto_antes: FotoProcesso,
    pub(crate) endereco_da_arvore: Option<crate::arvore_processo::EnderecoDaArvore>,
    pub(crate) id_hipotese_legal: Option<String>,
}

/// Erro de `ies documento incluir-externo`: cada variante é o fato que a
/// navegação até o cadastro, ou a sequência de upload, detectou.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroIncluirExterno {
    Abertura(#[from] ErroProcessoObter),
    Transporte(#[from] FalhaTransporte),
    Tela(#[from] FalhaDaTela),
    UnidadeNaoPublicada,
    AbertoEmNaoLido(MotivoAbertoEm),
    ProcessoNaoAbertoNaUnidade,
    LinkDeIncluirDocumento(#[from] ErroLinkIncluirDocumento),
    LinkNaoPublicado,
    EscolhaNaoConferida(#[source] ErroEscolhaExterna),
    EscolhaSemRedirecionamento,
    RedirecionamentoSemLocalizacao,
    DestinoDoExternoRecusado(EnderecoRecusado),
    TipoNaoOferecido(#[source] ErroEscolhaExterna),
    RecargaDoTipoSemHtml,
    TipoNaoRecarregado,
    CadastroNaoConferido(#[source] FalhaCadastroExterno),
    Formulario(#[from] ErroSubmissaoFormulario),
    CodificacaoNaoPublicada,
    Pdf(#[from] FalhaPdf),
    /// O endereço de upload da tela não é `controlador.php?acao=documento_upload_anexo`
    /// com um `infra_hash` único, em caracteres seguros.
    EnderecoDeUploadRecusado,
    /// O endereço de upload traz `id_procedimento` de outro processo (ou repetido).
    UploadParaOutroProcesso,
    OrigemDaSessaoNaoInterpretada,
    /// A consulta do endereço de upload tem chave ou valor fora da forma canônica.
    ConsultaDoUploadForaDaForma(
        #[source] crate::consulta_do_controlador::ErroConsultaDoControlador,
    ),
    CampoDoCadastroNaoOferecido(CampoExigidoDoCadastro),
    DigitalizadoExigeConferencia,
    ConferenciaExigeFormatoDigitalizado,
    TipoConferenciaNaoOferecido,
    NivelRestritoNaoOferecido,
    HipoteseExigeNivelRestrito,
    NivelRestritoSemHipotese,
    Hipotese(#[from] crate::processo_criar_hipotese::ErroHipotese),
    Confirmacao(#[from] FalhaConfirmacao),
}

pub(crate) fn conferir_destino(
    instalacao: &Instalacao,
    location: &str,
    id_procedimento: &str,
) -> Result<String, ErroIncluirExterno> {
    let base = format!("{}/", instalacao.url_base());
    let relativo = location.strip_prefix(&base).unwrap_or(location);
    // SEI 4.0.9 (UnB) repete id_procedimento no link Externo da lista.
    conferir_endereco_com_identidade_repetida(
        instalacao,
        relativo,
        AcaoDoSei::DocumentoReceber,
        id_procedimento,
    )
    .map_err(ErroIncluirExterno::DestinoDoExternoRecusado)
}

pub(crate) fn validar_opcoes_externas(
    opcoes: OpcoesCadastro<'_>,
) -> Result<(), ErroIncluirExterno> {
    match (opcoes.formato, opcoes.tipo_conferencia) {
        (FormatoExterno::Digitalizado, None) => {
            Err(ErroIncluirExterno::DigitalizadoExigeConferencia)
        }
        (FormatoExterno::NatoDigital, Some(_)) => {
            Err(ErroIncluirExterno::ConferenciaExigeFormatoDigitalizado)
        }
        _ => Ok(()),
    }
}

/// Lê a árvore, escolhe Externo, recarrega o tipo e confere o cadastro do arquivo.
/// Em nenhuma condição envia upload ou cadastro definitivo.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn executar_previa<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade_pedida: Option<&str>,
    tipo: &str,
    pdf: &PdfLocal,
    acesso: NivelAcessoExterno<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<PreviaExterna, ErroIncluirExterno> {
    executar_previa_com_opcoes(
        sessao,
        nup,
        unidade_pedida,
        tipo,
        pdf,
        acesso,
        OpcoesCadastro::default(),
        indice,
        envio,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn executar_previa_com_opcoes<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade_pedida: Option<&str>,
    tipo: &str,
    pdf: &PdfLocal,
    acesso: NivelAcessoExterno<'_>,
    opcoes: OpcoesCadastro<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<PreviaExterna, ErroIncluirExterno> {
    preparar_previa_com_opcoes(
        sessao,
        nup,
        unidade_pedida,
        tipo,
        pdf,
        acesso,
        opcoes,
        indice,
        envio,
    )
    .map(|preparo| preparo.previa)
}

fn conferir_restrito_oferecido(
    html: &crate::tela_html::HtmlServido,
) -> Result<(), ErroIncluirExterno> {
    let dom = crate::tela_html::arvore(html);
    let formularios = dom.com_id("frmDocumentoCadastro").collect::<Vec<_>>();
    let [formulario] = formularios.as_slice() else {
        return Err(ErroIncluirExterno::NivelRestritoNaoOferecido);
    };
    let controles = dom.com_id("optRestrito").collect::<Vec<_>>();
    let [controle] = controles.as_slice() else {
        return Err(ErroIncluirExterno::NivelRestritoNaoOferecido);
    };
    if !formulario
        .descendentes()
        .any(|elemento| elemento == *controle)
        || !controle.nome().eq_ignore_ascii_case("input")
        || controle.atributo("name") != Some("rdoNivelAcesso")
        || controle.atributo("value") != Some("1")
        || controle.presente("disabled")
    {
        return Err(ErroIncluirExterno::NivelRestritoNaoOferecido);
    }
    Ok(())
}

/// POST de recarga do tipo: consulta de cadastro, nunca upload ou gravação definitiva.
fn recarregar_tipo<V: EnvioDoProcesso>(
    instalacao: &Instalacao,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    tela: &TelaServida<'_>,
    unidade: &str,
    id_tipo: &str,
) -> Result<crate::tela_html::HtmlServido, ErroIncluirExterno> {
    let submissao = derivar_submissao(
        &RECARREGAR_TIPO,
        instalacao,
        tela,
        Some(unidade),
        &[("selSerie", id_tipo), ("hdnIdSerie", id_tipo)],
    )?;
    let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
        rede.post(post, cookie)
    })?;
    let RespostaDoEnvio::Html(recarregado) = resposta else {
        return Err(ErroIncluirExterno::RecargaDoTipoSemHtml);
    };
    Ok(recarregado)
}

pub(crate) struct CadastroInicial {
    pub(crate) unidade: String,
    pub(crate) cookie: crate::transporte::sessao::CookieLido,
    pub(crate) destino: String,
    pub(crate) html: crate::tela_html::HtmlServido,
    pub(crate) mime: String,
    pub(crate) arvore: crate::arvore_processo::ArvoreLida,
    pub(crate) endereco_da_arvore: Option<crate::arvore_processo::EnderecoDaArvore>,
}

pub(crate) fn abrir_cadastro_inicial<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade_pedida: Option<&str>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
) -> Result<CadastroInicial, ErroIncluirExterno> {
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let (aberto, acoes) =
        abrir_para_escrever(sessao, &leitura(nup, unidade_pedida, true), indice, rede)?;
    let unidade = aberto
        .unidade
        .ok_or(ErroIncluirExterno::UnidadeNaoPublicada)?;
    let abertas =
        siglas_abertas(&aberto.arvore.aberto_em).map_err(ErroIncluirExterno::AbertoEmNaoLido)?;
    if !abertas.contains(&unidade) {
        return Err(ErroIncluirExterno::ProcessoNaoAbertoNaUnidade);
    }
    let link = acoes.incluir?.ok_or(ErroIncluirExterno::LinkNaoPublicado)?;
    let cookie = acoes.cookie.clone();
    let (lista, mime_lista) = obter_tela(rede, &cookie, link.as_str())?;
    let id_procedimento = &aberto.arvore.processo.id;
    let destino = match escolher_externo(&lista).map_err(ErroIncluirExterno::EscolhaNaoConferida)? {
        EscolhaExterna::Url(relativo) => conferir_destino(&instalacao, &relativo, id_procedimento)?,
        EscolhaExterna::Formulario => {
            let codificacao = codificacao_da_tela(&mime_lista)
                .ok_or(ErroIncluirExterno::CodificacaoNaoPublicada)?;
            let servida = TelaServida {
                url: link.as_str(),
                html: &lista,
                codificacao,
            };
            let submissao = derivar_submissao(
                &ESCOLHER_EXTERNO,
                &instalacao,
                &servida,
                Some(unidade.as_str()),
                &[("hdnIdSerie", "-1")],
            )?;
            let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
                rede.post(post, cookie)
            })?;
            let RespostaDoEnvio::Redirecionamento(redirecionado) = resposta else {
                return Err(ErroIncluirExterno::EscolhaSemRedirecionamento);
            };
            conferir_destino(
                &instalacao,
                redirecionado
                    .localizacao()
                    .ok_or(ErroIncluirExterno::RedirecionamentoSemLocalizacao)?,
                id_procedimento,
            )?
        }
    };
    let (html, mime) = obter_tela(rede, &cookie, &destino)?;
    Ok(CadastroInicial {
        unidade,
        cookie,
        destino,
        html,
        mime,
        arvore: aberto.arvore,
        endereco_da_arvore: acoes.endereco_da_arvore,
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn preparar_previa_com_opcoes<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade_pedida: Option<&str>,
    tipo: &str,
    pdf: &PdfLocal,
    acesso: NivelAcessoExterno<'_>,
    opcoes: OpcoesCadastro<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<CadastroPreparado, ErroIncluirExterno> {
    validar_opcoes_externas(opcoes)?;
    if acesso.hipotese_legal.is_some() && acesso.nivel != crate::dominio::NivelDeCriacao::Restrito {
        return Err(ErroIncluirExterno::HipoteseExigeNivelRestrito);
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let inicial = abrir_cadastro_inicial(sessao, nup, unidade_pedida, indice, &mut rede)?;
    let unidade = inicial.unidade;
    let cookie = inicial.cookie;
    let destino = inicial.destino;
    let cadastro = inicial.html;
    let mime_cadastro = inicial.mime;
    let id_tipo =
        identificar_tipo(&cadastro, tipo).map_err(ErroIncluirExterno::TipoNaoOferecido)?;
    let codificacao =
        codificacao_da_tela(&mime_cadastro).ok_or(ErroIncluirExterno::CodificacaoNaoPublicada)?;
    let servida = TelaServida {
        url: &destino,
        html: &cadastro,
        codificacao,
    };
    let recarregado =
        recarregar_tipo(&instalacao, sessao, &mut rede, &servida, &unidade, &id_tipo)?;
    let observado =
        observar_cadastro_arquivo(&recarregado, tipo, &pdf.extensao(), pdf.tamanho_bytes)
            .map_err(ErroIncluirExterno::CadastroNaoConferido)?;
    if observado.id_tipo != id_tipo {
        return Err(ErroIncluirExterno::TipoNaoRecarregado);
    }
    let tipo_conferencia = if opcoes.formato == FormatoExterno::Digitalizado {
        let pedido = opcoes
            .tipo_conferencia
            .ok_or(ErroIncluirExterno::DigitalizadoExigeConferencia)?;
        let id_conf = observado
            .resolver_conferencia(pedido)
            .ok_or(ErroIncluirExterno::TipoConferenciaNaoOferecido)?;
        observado
            .tipos_conferencia
            .iter()
            .find(|(valor, _)| valor == id_conf)
            .map(|(_, rotulo)| rotulo.clone())
    } else {
        None
    };
    let id_hipotese_legal = if acesso.nivel == crate::dominio::NivelDeCriacao::Restrito {
        conferir_restrito_oferecido(&recarregado)?;
        let tela_recarregada = TelaServida {
            url: &destino,
            html: &recarregado,
            codificacao,
        };
        let mut requisicoes_ajax = 0u32;
        Some(crate::processo_criar_hipotese::resolver(
            &mut rede,
            &instalacao,
            &tela_recarregada,
            &cookie,
            &mut requisicoes_ajax,
            acesso.hipotese_legal,
        )?)
    } else {
        None
    };
    let foto_antes = FotoProcesso::da_arvore(&inicial.arvore);
    let previa = PreviaExterna {
        unidade,
        id_tipo: observado.id_tipo.clone(),
        limite_pdf_bytes: observado.limite_pdf_bytes,
        campos_oferecidos: observado.campos_oferecidos.clone(),
        tipos_conferencia: observado.tipos_conferencia.clone(),
        formato: opcoes.formato,
        tipo_conferencia,
        nivel: acesso.nivel,
        hipotese_legal: id_hipotese_legal.clone(),
    };
    Ok(CadastroPreparado {
        previa,
        cadastro: observado,
        url_cadastro: destino,
        html_cadastro: recarregado,
        codificacao,
        foto_antes,
        endereco_da_arvore: inicial.endereco_da_arvore,
        id_hipotese_legal,
    })
}

#[cfg(test)]
#[path = "tests_fluxo.rs"]
mod tests;
