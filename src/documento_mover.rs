//! Movimentação Web: oferta do nó, consulta do destino, um POST e duas árvores.
use crate::acao_do_sei::{AcaoAjaxDoSei, AcaoDoSei};
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::arvore_processo::{ArvoreLida, DestinoDoMovido, EnderecoDaArvore, barra_do_no};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, consulta_do_controlador,
    derivar_consulta_ajax, derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso,
    abrir_arvore_pelo_trabalho, abrir_arvore_pelo_trabalho_com_html, abrir_documento_com_unidade,
    obter_processo, reler_arvore_publicada, reler_arvore_publicada_com_unidade,
};
use crate::visao_do_controle::EnvioDoControle as _;
use anyhow::{Context, Result, ensure};

mod arvore_documental;
pub(crate) use arvore_documental::{
    alvo as alvo_documental, url_neutra as url_de_arvore_processual,
    url_valida as url_de_arvore_documental,
};

const MOVER: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::DocumentoMover,
    formulario: "frmDocumentoMover",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmMover"),
    campos_ocultos_exigidos: &["hdnIdProcedimentoDestino"],
    campos_ocultos_reescritos: &["hdnIdProcedimentoDestino"],
    campos_usuario: &[
        "txtProcedimentoDestino",
        "txtIdentificacaoProcedimentoDestino",
        "txaMotivo",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::DocumentoMovido,
    },
};
const IDENTIFICAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::ProtocoloRi1023,
    campos: &["idProcedimento"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "GO a152c0306b45, passo 39; Todos movimentacao.py",
    },
};

pub(crate) struct Pedido<'a> {
    pub(crate) numero: &'a crate::documento::NumeroDocumento,
    pub(crate) processo: Option<&'a NumeroProcesso>,
    pub(crate) para: &'a NumeroProcesso,
    pub(crate) motivo: &'a str,
    pub(crate) unidade: Option<&'a str>,
    pub(crate) confirmar: bool,
}

#[derive(serde::Serialize)]
pub(crate) struct Movimentacao {
    pub(crate) numero: String,
    pub(crate) id_documento: String,
    pub(crate) processo_origem: String,
    pub(crate) id_origem: String,
    pub(crate) processo_destino: String,
    pub(crate) id_destino: String,
    pub(crate) motivo: String,
    pub(crate) confirmado: bool,
    pub(crate) alterado: bool,
    pub(crate) requisicoes: u8,
    pub(crate) resposta_post_reconhecida: Option<bool>,
}

fn conferir_url(instalacao: &Instalacao, url: &str, processo: &str, doc: &str) -> Result<String> {
    conferir_endereco_relativo_por(instalacao, url, MOVER.acao, "id_procedimento", processo)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        url,
        MOVER.acao,
        "id_documento",
        doc,
    )?)
}

fn oferta(instalacao: &Instalacao, html: &str, processo: &str, doc: &str) -> Result<String> {
    let barra = barra_do_no(html, doc)?.context("Barra do documento ausente")?;
    let dom = crate::tela_html::arvore(&barra);
    let links: Vec<_> = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|url| menciona_acao(url, MOVER.acao))
        .collect();
    let [url] = links.as_slice() else {
        anyhow::bail!("MovimentacaoNaoOferecidaOuAmbigua");
    };
    conferir_url(instalacao, url, processo, doc)
}

fn conferir_tela(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    doc: &str,
) -> Result<()> {
    let dom = crate::tela_html::arvore(tela.html);
    let form = localizar_formulario(&dom, MOVER.formulario)?;
    conferir_url(
        instalacao,
        form.atributo("action").context("Action ausente")?,
        processo,
        doc,
    )?;
    for nome in [
        "txtProcedimentoDestino",
        "txtIdentificacaoProcedimentoDestino",
        "hdnIdProcedimentoDestino",
        "txaMotivo",
        "sbmMover",
    ] {
        ensure!(
            form.descendentes()
                .filter(|n| n.atributo("name") == Some(nome) && !n.presente("disabled"))
                .count()
                == 1,
            "Controle de movimentação ausente, desabilitado ou repetido"
        );
        ensure!(
            form.descendentes()
                .filter(|n| n.atributo("name") == Some(nome))
                .count()
                == 1,
            "Controle de movimentação repetido"
        );
    }
    Ok(())
}

fn url_ajax(html: &str) -> Result<&str> {
    // Forma da declaração observada pelo Todos; não executa JavaScript.
    let mut partes = html
        .split("new infraAjaxComplementar('txtProcedimentoDestino','")
        .skip(1);
    let url = partes
        .next()
        .and_then(|p| p.split_once('\'').map(|(url, _)| url))
        .context("Consulta de destino não publicada na forma observada")?;
    ensure!(partes.next().is_none(), "Consulta de destino ambígua");
    Ok(url)
}

fn aceite(localizacao: &str, enviado: &str, origem: &str, doc: &str) -> bool {
    consulta_do_controlador(localizacao, enviado)
        .and_then(|q| ConsultaDoControlador::ler(q).ok())
        .is_some_and(|c| {
            c.acao() == Ok(MOVER.acao.como_na_url())
                && c.unico("resultado") == Ok("1")
                && c.unico("id_procedimento") == Ok(origem)
                && c.unico("id_documento").is_ok_and(|id| {
                    id.split_once('-')
                        .is_some_and(|(original, resto)| original == doc && !resto.is_empty())
                })
        })
}

fn oferta_do_destino<'a>(
    origem: &'a ArvoreLida,
    feito: &Movimentacao,
) -> Option<&'a DestinoDoMovido> {
    if origem.processo.id != feito.id_origem || origem.processo.nup != feito.processo_origem {
        return None;
    }
    origem.documentos_movidos.iter().find_map(|movido| {
        movido.destino.as_ref().filter(|destino| {
            movido
                .id
                .split_once('-')
                .is_some_and(|(id, _)| id == feito.id_documento)
                && !movido.presente_entre_os_documentos
                && movido.numero_sei.as_deref() == Some(feito.numero.as_str())
                && destino.id_procedimento == feito.id_destino
                && destino.numero == feito.processo_destino
        })
    })
}

fn arvore_processual_da_origem(
    aberto: &crate::processo_obter::DocumentoNaArvoreAberto,
) -> Option<&EnderecoDaArvore> {
    let endereco = aberto.arvore_publicada.as_ref()?;
    url_de_arvore_processual(endereco.as_str(), &aberto.processo.id).then_some(endereco)
}

fn comprovar(origem: &ArvoreLida, destino: &ArvoreLida, feito: &Movimentacao) -> Result<()> {
    ensure!(
        origem.processo.id == feito.id_origem
            && origem.processo.nup == feito.processo_origem
            && destino.processo.id == feito.id_destino
            && destino.processo.nup == feito.processo_destino,
        "MovimentacaoIncerta: identidade dos processos na releitura"
    );
    ensure!(
        origem.documentos_incluidos
            && !origem.pastas_nao_carregadas
            && destino.documentos_incluidos
            && !destino.pastas_nao_carregadas,
        "MovimentacaoIncerta: lista de documentos incompleta"
    );
    ensure!(
        !origem.documentos.iter().any(|d| d.id == feito.id_documento
            || d.numero_sei.as_deref() == Some(feito.numero.as_str())),
        "MovimentacaoIncerta: documento ainda presente na origem"
    );
    ensure!(
        oferta_do_destino(origem, feito).is_some(),
        "MovimentacaoIncerta: vínculo de saída não comprovado"
    );
    ensure!(
        destino.documentos.iter().any(|d| d.id == feito.id_documento
            && d.numero_sei.as_deref() == Some(feito.numero.as_str())),
        "MovimentacaoIncerta: documento não comprovado no destino"
    );
    Ok(())
}

pub(crate) fn mover<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &Pedido<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Movimentacao> {
    if pedido.confirmar {
        crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
    }
    let motivo = pedido.motivo.trim();
    ensure!(!motivo.is_empty(), "Motivo obrigatório");
    let instalacao = Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
    let mut rede = Contador::novo(envio);
    let aberto = abrir_documento_com_unidade(
        sessao,
        &PedidoDoDocumento {
            numero: pedido.numero,
            processo: pedido.processo,
            unidade: pedido.unidade,
            anexo: PedidoDoAnexo::default(),
        },
        indice,
        &mut rede,
    )?;
    ensure!(
        !aberto.natureza.cancelamento.cancelado(),
        "Documento cancelado"
    );
    let link = oferta(
        &instalacao,
        aberto.html.as_str(),
        &aberto.processo.id,
        &aberto.id_documento,
    )?;
    let cookie = aberto.cookie.clone();
    let (html, mime) = obter_tela(&mut rede, &cookie, &link)?;
    let tela = TelaServida {
        url: &link,
        html: &html,
        codificacao: codificacao_da_tela(&mime).context("Charset não suportado")?,
    };
    conferir_tela(
        &instalacao,
        &tela,
        &aberto.processo.id,
        &aberto.id_documento,
    )?;
    let consulta = derivar_consulta_ajax(
        &IDENTIFICAR,
        &instalacao,
        &tela,
        url_ajax(html.as_str())?,
        &[("idProcedimento", pedido.para.as_str())],
    )?;
    let resposta = rede.post(consulta, &cookie)?;
    let xml = crate::transporte::decodificar_resposta_xml(resposta.resposta)?;
    let destino = crate::processo_anexar::ler_destino(&xml)?;
    ensure!(
        destino.nup == pedido.para.as_str(),
        "NUP do destino diferente do solicitado"
    );
    ensure!(
        destino.id != aberto.processo.id && destino.nup != aberto.processo.nup,
        "Destino é a própria origem"
    );
    let unidade = aberto.unidade.as_deref().context("Unidade não publicada")?;
    let submissao = derivar_submissao(
        &MOVER,
        &instalacao,
        &tela,
        Some(unidade),
        &[
            ("txtProcedimentoDestino", &destino.nup),
            ("txtIdentificacaoProcedimentoDestino", &destino.tipo),
            ("hdnIdProcedimentoDestino", &destino.id),
            ("txaMotivo", motivo),
        ],
    )?;
    let trabalho_da_origem = if pedido.confirmar && !indice.ligado() {
        aberto.trabalho_da_origem(sessao).map(str::to_owned)
    } else {
        None
    };
    let arvore_da_abertura = arvore_processual_da_origem(&aberto).cloned();
    let mut feito = Movimentacao {
        numero: aberto.numero,
        id_documento: aberto.id_documento,
        processo_origem: aberto.processo.nup,
        id_origem: aberto.processo.id,
        processo_destino: destino.nup,
        id_destino: destino.id,
        motivo: motivo.to_owned(),
        confirmado: false,
        alterado: false,
        requisicoes: rede.feitas(),
        resposta_post_reconhecida: None,
    };
    if !pedido.confirmar {
        return Ok(feito);
    }
    // Um único envio, mesmo quando a resposta se perde. Nenhum retry.
    let origem_nup = NumeroProcesso::novo(&feito.processo_origem)?;
    let mut enviou = false;
    let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, c| {
        enviou = true;
        rede.post(post, c)
    });
    let falha = match resposta {
        Ok(RespostaDoEnvio::Redirecionamento(r))
            if r.localizacao().is_some_and(|loc| {
                aceite(loc, r.url_do_envio(), &feito.id_origem, &feito.id_documento)
            }) =>
        {
            None
        }
        Ok(_) => Some(anyhow::anyhow!("Resposta do POST não reconhecida")),
        Err(e) if enviou => Some(e.into()),
        Err(e) => return Err(e.into()),
    };
    feito.resposta_post_reconhecida = Some(falha.is_none());
    // As duas árvores são novas observações, inclusive após erro do POST.
    let origem = (|| {
        let reler = if pedido.unidade.is_some() {
            reler_arvore_publicada_com_unidade
        } else {
            reler_arvore_publicada
        };
        if let Some(endereco) = arvore_da_abertura.as_ref()
            && let Some(arvore) = reler(
                sessao,
                &leitura(&origem_nup, pedido.unidade, false),
                indice,
                &mut rede,
                endereco,
                &feito.id_origem,
            )?
        {
            return Ok(arvore);
        }
        if let Some(trabalho) = trabalho_da_origem.as_deref()
            && let Some(arvore) = abrir_arvore_pelo_trabalho(
                sessao,
                &leitura(&origem_nup, Some(unidade), true),
                indice,
                &mut rede,
                trabalho,
                &feito.id_origem,
            )?
        {
            return Ok(arvore);
        }
        obter_processo(
            sessao,
            &leitura(&origem_nup, pedido.unidade, false),
            indice,
            &mut rede,
        )
        .map(|aberto| aberto.arvore)
    })();
    let geracao = crate::sessao_login::geracao_da_sessao(&aberto.cookie);
    let unidade_link = crate::indice_local::unidade_dos_links(sessao.url_do_controle).ok();
    let arvore_destino_guardada = indice
        .id_por_nup(&instalacao, &feito.processo_destino)
        .as_deref()
        == Some(feito.id_destino.as_str())
        && unidade_link.as_deref().is_some_and(|unidade| {
            indice
                .link(
                    &instalacao,
                    crate::indice_local::ChaveDoLink {
                        geracao_sessao: &geracao,
                        unidade,
                        acao: AcaoDoSei::ProcedimentoVisualizar,
                        alvo: &feito.id_destino,
                    },
                )
                .is_some_and(|url| url_de_arvore_processual(url.url(), &feito.id_destino))
        });
    let mut arvore_documental = None;
    let destino = (|| {
        if !arvore_destino_guardada
            && let Some(oferta) = origem
                .as_ref()
                .ok()
                .and_then(|arvore| oferta_do_destino(arvore, &feito))
            && let Some(lida) = abrir_arvore_pelo_trabalho_com_html(
                sessao,
                &leitura(pedido.para, Some(unidade), false),
                &IndiceLocal::desligado(),
                &mut rede,
                oferta.trabalhar.as_str(),
                &oferta.id_procedimento,
            )?
        {
            arvore_documental = lida.endereco;
            return Ok(lida.arvore);
        }
        obter_processo(
            sessao,
            &leitura(pedido.para, pedido.unidade, false),
            indice,
            &mut rede,
        )
        .map(|aberto| aberto.arvore)
    })();
    let verificacao = (|| {
        comprovar(
            &origem.context("MovimentacaoIncerta: releitura da origem falhou")?,
            &destino.context("MovimentacaoIncerta: releitura do destino falhou")?,
            &feito,
        )
    })();
    if let Err(e) = verificacao {
        let causa = match falha {
            Some(f) => e.context(format!("MovimentacaoIncerta: falha do envio ({f})")),
            None => e,
        };
        return Err(causa.context(format!(
            "MovimentacaoIncerta: não repita a confirmação; confira o documento {} nas árvores dos processos {} (origem) e {} (destino)",
            feito.numero, feito.processo_origem, feito.processo_destino
        )));
    }
    if let (Some(endereco), Some(unidade)) = (arvore_documental, unidade_link.as_deref())
        && let (Ok(sistema), Ok(unidade_controle)) = (
            crate::consulta_do_controlador::id_decimal(sessao.url_do_controle, "infra_sistema"),
            crate::consulta_do_controlador::id_decimal(
                sessao.url_do_controle,
                "infra_unidade_atual",
            ),
        )
        && url_de_arvore_documental(
            endereco.as_str(),
            &feito.id_destino,
            &feito.id_documento,
            sistema,
            unidade_controle,
        )
    {
        indice.registrar_processo(&instalacao, &feito.processo_destino, &feito.id_destino);
        let alvo = alvo_documental(&feito.id_destino, &feito.id_documento);
        indice.guardar_link(
            &instalacao,
            crate::indice_local::ChaveDoLink {
                geracao_sessao: &geracao,
                unidade,
                acao: AcaoDoSei::ProcedimentoVisualizar,
                alvo: &alvo,
            },
            endereco.as_str(),
        );
        indice.registrar_documentos(
            &instalacao,
            &feito.id_destino,
            &[(feito.numero.as_str(), feito.id_documento.as_str())],
        );
    }
    feito.confirmado = true;
    feito.alterado = true;
    feito.requisicoes = rede.feitas();
    Ok(feito)
}

#[cfg(test)]
#[path = "documento_mover/acervo.rs"]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somente_arvore_neutra_e_inequivoca_do_processo_pode_ser_reusada() {
        let base = "https://sei.test/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10&infra_sistema=1&infra_unidade_atual=2&infra_hash=ASSINADO";
        assert!(url_de_arvore_processual(base, "10"));
        assert!(url_de_arvore_processual(
            &format!("{base}&id_documento="),
            "10"
        ));
        for url in [
            format!("{base}&id_documento=20"),
            format!("{base}&id_documento=&id_documento="),
            format!("{base}&id_protocolo=20"),
            format!("{base}&id_procedimento=10"),
            base.replace("procedimento_visualizar", "documento_visualizar"),
        ] {
            assert!(!url_de_arvore_processual(&url, "10"));
        }
        assert!(!url_de_arvore_processual(base, "11"));
    }

    #[test]
    fn link_serve_apenas_a_identidade_pedida() {
        let i = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let url = format!(
            "controlador.php?acao=documento_mover&id_procedimento=10&id_documento=21&infra_hash={}",
            "a".repeat(64)
        );
        assert!(conferir_url(&i, &url, "10", "21").is_ok());
        assert!(conferir_url(&i, &url, "11", "21").is_err());
        assert!(conferir_url(&i, &url, "10", "22").is_err());
    }

    #[test]
    fn aceite_exige_identidade_composta_e_mesma_origem() {
        let post = "https://sei.test/sei/controlador.php?acao=documento_mover";
        let loc = "controlador.php?acao=documento_mover&id_procedimento=10&id_documento=21-30&resultado=1";
        assert!(aceite(loc, post, "10", "21"));
        assert!(!aceite(loc, post, "10", "22"));
        assert!(!aceite(loc, post, "11", "21"));
        assert!(!aceite(&loc.replace("21-30", "21"), post, "10", "21"));
    }

    #[test]
    fn consulta_de_destino_unica() {
        let html = "new infraAjaxComplementar('txtProcedimentoDestino','controlador_ajax.php?acao_ajax=protocolo_RI1023');";
        assert_eq!(
            url_ajax(html).unwrap(),
            "controlador_ajax.php?acao_ajax=protocolo_RI1023"
        );
        assert!(url_ajax(&format!("{html}{html}")).is_err());
    }
}
