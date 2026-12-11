//! Fluxo do cancelamento: abre o documento, confere o formulário observado,
//! prévia sem POST, uma escrita e uma nova leitura (sem retries/redirects).
use super::erro::{ErroCancelar, FalhaDoCancelamento, VerificacaoDoCancelamento as Ver};
use super::ler_link_cancelar;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{Cancelamento, ProcessoNaArvore};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento::NumeroDocumento;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, localizar_formulario, tentar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{
    Contador, FalhaDaTela, leitura as pedido_do_processo, obter_tela,
};
use crate::processo_obter::{
    DocumentoNaArvoreAberto, EnvioDoProcesso, ErroDocumentoObter, ErroProcessoObter, PedidoDoAnexo,
    PedidoDoDocumento, SessaoDoProcesso, abrir_documento_com_unidade, abrir_documento_na_arvore,
    reler_arvore_publicada_com_unidade, reler_documento_com_unidade, reler_documento_publicado,
};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::EnvioDoControle as _;

/// O navegador envia o botão sbmSalvar e o motivo (GO SEI 5.0/UFRJ 4.1).
const CANCELAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoCancelar,
    formulario: "frmDocumentoCancelar",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmSalvar"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaMotivo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::CancelamentoDoDocumento,
    },
};

pub(crate) struct PedidoDoCancelamento<'a> {
    pub(crate) numero: &'a NumeroDocumento,
    pub(crate) processo: Option<&'a NumeroProcesso>,
    pub(crate) unidade: Option<&'a str>,
    pub(crate) motivo: &'a str,
    pub(crate) confirmar: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ResultadoDaVerificacao {
    Previa,
    Cancelado {
        falha_do_envio: Option<FalhaDoCancelamento>,
    },
}

impl ResultadoDaVerificacao {
    pub(crate) fn cancelado(&self) -> bool {
        matches!(self, Self::Cancelado { .. })
    }

    pub(crate) fn falha_do_envio(&self) -> Option<&FalhaDoCancelamento> {
        match self {
            Self::Previa => None,
            Self::Cancelado { falha_do_envio } => falha_do_envio.as_ref(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DocumentoCancelado {
    pub(crate) numero: String,
    pub(crate) id_documento: String,
    pub(crate) processo: ProcessoNaArvore,
    pub(crate) unidade: String,
    pub(crate) motivo: String,
    pub(crate) resultado: ResultadoDaVerificacao,
    pub(crate) requisicoes: u8,
}

pub(crate) fn cancelar_documento<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoCancelamento<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<DocumentoCancelado, ErroCancelar> {
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(ErroCancelar::Abertura(
        ErroDocumentoObter::Processo(ErroProcessoObter::Transporte(
            FalhaTransporte::OrigemNaoAutorizada,
        )),
    ))?;
    let motivo = pedido.motivo;
    let mut rede = Contador::novo(envio);
    let leitura = PedidoDoDocumento {
        numero: pedido.numero,
        processo: pedido.processo,
        unidade: pedido.unidade,
        anexo: PedidoDoAnexo::default(),
    };
    let aberto = abrir_documento_com_unidade(sessao, &leitura, indice, &mut rede)
        .map_err(ErroCancelar::Abertura)?;
    if aberto.natureza.cancelamento.cancelado() {
        return Err(ErroCancelar::DocumentoJaCancelado);
    }
    let link = ler_link_cancelar(
        &instalacao,
        &aberto.html,
        &aberto.id_documento,
        &aberto.processo.id,
    )
    .map_err(ErroCancelar::Link)?
    .ok_or(ErroCancelar::CancelamentoNaoOferecido)?;
    let cookie = aberto.cookie.clone();
    let (html, mime) = obter_tela(&mut rede, &cookie, link.as_str()).map_err(|f| match f {
        FalhaDaTela::Transporte(falha) => ErroCancelar::Tela(falha),
        FalhaDaTela::Redirecionada => ErroCancelar::TelaRedirecionada,
        FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
            ErroCancelar::SessaoEncerrada
        }
    })?;
    let codificacao = codificacao_da_tela(&mime).ok_or(ErroCancelar::CharsetNaoSuportado)?;
    let tela = TelaServida {
        url: link.as_str(),
        html: &html,
        codificacao,
    };
    conferir_formulario(
        &instalacao,
        &tela,
        &aberto.processo.id,
        &aberto.id_documento,
    )?;
    // A unidade é parte da escrita: sem ela publicada, nada é enviado.
    let unidade = aberto
        .unidade
        .as_deref()
        .ok_or(ErroCancelar::UnidadeNaoPublicada)?;
    let sub = derivar_submissao(
        &CANCELAR,
        &instalacao,
        &tela,
        Some(unidade),
        &[("txaMotivo", motivo)],
    )
    .map_err(ErroCancelar::Formulario)?;
    let tentativa = if pedido.confirmar {
        let alvo = (aberto.processo.id.as_str(), aberto.id_documento.as_str());
        let falha = enviar(&mut rede, sessao, sub, alvo)?;
        // Uma falha na resposta pode ocorrer depois da escrita. Releia
        // para conferir o motivo registrado e faça apenas um POST.
        let verificacao = verificar(sessao, &leitura, indice, &mut rede, &aberto);
        Some((verificacao, falha))
    } else {
        None
    };
    let feito = DocumentoCancelado {
        numero: aberto.numero,
        id_documento: aberto.id_documento,
        processo: aberto.processo,
        unidade: unidade.to_owned(),
        motivo: motivo.to_owned(),
        resultado: ResultadoDaVerificacao::Previa,
        requisicoes: rede.feitas(),
    };
    match tentativa {
        Some((verificacao, falha)) => reconciliar(verificacao, feito, falha),
        None => Ok(feito),
    }
}

fn verificar<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    leitura: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
    aberto: &DocumentoNaArvoreAberto,
) -> Ver {
    if let (Some(unidade), Some(endereco), Ok(nup)) = (
        leitura.unidade,
        &aberto.arvore_publicada,
        NumeroProcesso::novo(&aberto.processo.nup),
    ) && aberto.unidade.as_deref() == Some(unidade)
    {
        let processo = pedido_do_processo(&nup, Some(unidade), false);
        match reler_arvore_publicada_com_unidade(
            sessao,
            &processo,
            indice,
            rede,
            endereco,
            &aberto.processo.id,
        ) {
            Ok(Some(arvore)) => return verificar_arvore(arvore, leitura, aberto),
            Err(erro) => return Ver::LeituraFalhou(ErroDocumentoObter::Processo(erro)),
            Ok(None) => {}
        }
    }
    if !indice.ligado() {
        match reler_documento_publicado(sessao, leitura, indice, rede, aberto) {
            Ok(Some(depois)) => {
                return Ver::Lida {
                    cancelamento: depois.natureza.cancelamento,
                };
            }
            Err(erro) => return Ver::LeituraFalhou(erro),
            Ok(None) => {}
        }
    }
    let depois = if indice.ligado() {
        abrir_documento_na_arvore(sessao, leitura, indice, rede)
    } else {
        reler_documento_com_unidade(sessao, leitura, indice, rede, aberto)
    };
    match depois {
        Ok(depois)
            if depois.id_documento == aberto.id_documento
                && depois.processo.id == aberto.processo.id =>
        {
            Ver::Lida {
                cancelamento: depois.natureza.cancelamento,
            }
        }
        Ok(_) => Ver::DocumentoDiferenteNaReleitura,
        Err(erro) => Ver::LeituraFalhou(erro),
    }
}

fn verificar_arvore(
    arvore: crate::arvore_processo::ArvoreLida,
    pedido: &PedidoDoDocumento<'_>,
    aberto: &DocumentoNaArvoreAberto,
) -> Ver {
    if arvore.processo.id != aberto.processo.id {
        return Ver::DocumentoDiferenteNaReleitura;
    }
    let mut documentos = arvore
        .documentos
        .iter()
        .filter(|documento| documento.numero_sei.as_deref() == Some(pedido.numero.as_str()));
    let Some(documento) = documentos.next() else {
        return Ver::LeituraFalhou(ErroDocumentoObter::DocumentoAusenteDaArvore);
    };
    if documentos.next().is_some() {
        return Ver::LeituraFalhou(ErroDocumentoObter::NumeroSeiRepetidoNaArvore);
    }
    if documento.id != aberto.id_documento {
        return Ver::DocumentoDiferenteNaReleitura;
    }
    Ver::Lida {
        cancelamento: documento.natureza.cancelamento.clone(),
    }
}

fn reconciliar(
    verificacao: Ver,
    mut feito: DocumentoCancelado,
    falha: Option<FalhaDoCancelamento>,
) -> Result<DocumentoCancelado, ErroCancelar> {
    if let Some(FalhaDoCancelamento::Envio(
        causa @ crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(_),
    )) = falha
    {
        return Err(ErroCancelar::CancelamentoRecusadoPeloSei {
            causa,
            verificacao: Box::new(verificacao),
        });
    }
    match verificacao {
        Ver::Lida {
            cancelamento: Cancelamento::Cancelado { motivo: ref lido },
        } if lido == &feito.motivo => {
            feito.resultado = ResultadoDaVerificacao::Cancelado {
                falha_do_envio: falha,
            };
            Ok(feito)
        }
        Ver::Lida {
            cancelamento: Cancelamento::Ativo,
        } => Err(ErroCancelar::CancelamentoNaoAplicado {
            falha_do_envio: falha,
        }),
        outra @ (Ver::Lida { .. } | Ver::LeituraFalhou(_) | Ver::DocumentoDiferenteNaReleitura) => {
            Err(ErroCancelar::NaoConfirmado {
                falha_do_envio: falha,
                verificacao: Box::new(outra),
            })
        }
    }
}

/// Antes do envio, mesmo que `derivar_submissao` tenha validado a ação,
/// confere as duas identidades nela e exige um textarea editável único.
pub(super) fn conferir_formulario(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    documento: &str,
) -> Result<(), ErroCancelar> {
    use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
    let dom = crate::tela_html::arvore(tela.html);
    let form = localizar_formulario(&dom, CANCELAR.formulario).map_err(ErroCancelar::Formulario)?;
    let action = form
        .atributo("action")
        .map(str::to_owned)
        .ok_or(ErroCancelar::FormularioDeOutroDocumento)?;
    conferir_endereco_relativo_por(
        instalacao,
        &action,
        CANCELAR.acao,
        "id_procedimento",
        processo,
    )
    .map_err(ErroCancelar::EnderecoDoProcessoRecusado)?;
    conferir_endereco_relativo_por(
        instalacao,
        &action,
        CANCELAR.acao,
        "id_documento",
        documento,
    )
    .map_err(ErroCancelar::EnderecoDoDocumentoRecusado)?;
    let mut motivos = 0;
    for tag in form.descendentes() {
        let nome = tag.atributo("name");
        if nome == Some("txaMotivo") {
            if tag.nome() != "textarea" || tag.presente("disabled") {
                return Err(ErroCancelar::MotivoNaoPublicadoNaTela);
            }
            motivos += 1;
        }
    }
    if motivos != 1 {
        return Err(ErroCancelar::MotivoNaoPublicadoNaTela);
    }
    Ok(())
}

/// O 302 aceito tem a ação, a identidade do processo/documento e o marcador
/// `atualizar_arvore=1` exatamente uma vez; Location nunca é seguido.
pub(crate) fn localizacao_aceita(
    localizacao: &str,
    enviado: &str,
    id_proc: &str,
    id_doc: &str,
) -> bool {
    let Some(consulta) = consulta_do_controlador(localizacao, enviado) else {
        return false;
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        return false;
    };
    consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
        && consulta.unico("id_procedimento") == Ok(id_proc)
        && consulta.unico("id_documento") == Ok(id_doc)
        && consulta.unico("atualizar_arvore") == Ok("1")
}

fn enviar<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    submissao: SubmissaoDerivada,
    (processo, documento): (&str, &str),
) -> Result<Option<FalhaDoCancelamento>, ErroCancelar> {
    let resposta = tentar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c));
    match resposta {
        Ok(RespostaDoEnvio::Redirecionamento(r)) => Ok((!r
            .localizacao()
            .is_some_and(|loc| localizacao_aceita(loc, r.url_do_envio(), processo, documento)))
        .then_some(FalhaDoCancelamento::RedirecionamentoNaoReconhecido)),
        Ok(RespostaDoEnvio::Html(_)) => Ok(Some(FalhaDoCancelamento::RespostaSemRedirecionamento)),
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
            Ok(Some(FalhaDoCancelamento::Envio(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
            )))
        }
        Err(FalhaNaTentativa::AposChamarTransporte(erro)) => {
            Ok(Some(FalhaDoCancelamento::Envio(erro)))
        }
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => Err(ErroCancelar::Formulario(erro)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn destino_do_302_precisa_do_documento_e_do_marcador() {
        let post = "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_cancelar";
        assert!(localizacao_aceita(
            "controlador.php?acao=arvore_visualizar&id_procedimento=10&id_documento=21&atualizar_arvore=1",
            post,
            "10",
            "21"
        ));
        assert!(!localizacao_aceita(
            "controlador.php?acao=arvore_visualizar&id_procedimento=10&id_documento=99&atualizar_arvore=1",
            post,
            "10",
            "21"
        ));
        assert!(!localizacao_aceita(
            "controlador.php?acao=arvore_visualizar&id_procedimento=10&id_documento=21",
            post,
            "10",
            "21"
        ));
        assert!(!localizacao_aceita(
            "https://dominio-estranho.example/controlador.php?acao=arvore_visualizar&id_procedimento=10&id_documento=21&atualizar_arvore=1",
            post,
            "10",
            "21"
        ));
    }
}
