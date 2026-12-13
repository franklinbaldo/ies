//! Criação pelo cadastro publicado no nó de um documento já publicado.
use super::campos_extras::{CamposExtrasCriacao, derivar_submissao_criacao, validar_campos_extras};
use super::confirmacao::{FotoDaCriacao, postar_e_verificar_com};
use super::fluxo::validar_nivel_de_confirmacao;
use super::{cadastro_oferece_salvar, conferir_cadastro, fluxo::CADASTRAR};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::dominio::NivelDeAcesso;
use crate::formulario_web::{
    ErroSubmissaoFormulario, OperacaoDeFormulario, SubmissaoDerivada, TelaServida,
    derivar_submissao, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, siglas_abertas};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    ArvoreDoLote, abrir_para_escrever, reler_arvore_publicada, reler_arvore_publicada_com_unidade,
};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context as _, ensure};
use serde_json::json;

pub(super) const ACAO: AcaoDoSei = AcaoDoSei::PublicacaoGerarRelacionada;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    campos_ocultos_exigidos: &[
        "hdnFlagDocumentoCadastro",
        "hdnIdSerie",
        "hdnIdDocumento",
        "hdnIdProcedimento",
    ],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
    ],
    ..CADASTRAR
};
const OPERACAO_TEXTO_PADRAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    campos_ocultos_exigidos: &[
        "hdnFlagDocumentoCadastro",
        "hdnIdSerie",
        "hdnIdDocumento",
        "hdnIdProcedimento",
        "hdnIdTextoPadrao",
    ],
    campos_ocultos_reescritos: &["hdnFlagDocumentoCadastro", "hdnIdTextoPadrao"],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtTextoPadrao",
    ],
    ..CADASTRAR
};
const OPERACAO_MODELO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    campos_ocultos_exigidos: &[
        "hdnFlagDocumentoCadastro",
        "hdnIdSerie",
        "hdnIdDocumento",
        "hdnIdProcedimento",
    ],
    campos_usuario: &[
        "txtDescricao",
        "txtNumero",
        "txtNomeArvore",
        "txaObservacoes",
        "rdoNivelAcesso",
        "selHipoteseLegal",
        "rdoTextoInicial",
        "txtProtocoloDocumentoTextoBase",
    ],
    ..CADASTRAR
};

pub(super) fn oferta(html: &str, documento: &str) -> anyhow::Result<Option<String>> {
    let Some(barra) = barra_do_no(html, documento)? else {
        return Ok(None);
    };
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let url = links.next().map(str::to_owned);
    ensure!(
        links.next().is_none(),
        "Oferta de documento relacionado ambígua."
    );
    Ok(url)
}

fn valor_oculto(form: Elemento<'_>, nome: &str) -> Option<String> {
    let mut campos = form
        .descendentes()
        .filter(|no| no.atributo("name") == Some(nome));
    let campo = campos.next()?;
    if campos.next().is_some()
        || campo.nome() != "input"
        || campo.atributo("type") != Some("hidden")
        || campo.presente("disabled")
    {
        return None;
    }
    campo.atributo("value").map(str::to_owned)
}

fn validar_cadastro_relacionada(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
    descricao: Option<&str>,
    nivel: Option<NivelDeAcesso>,
    exigir_nenhum: bool,
) -> anyhow::Result<(String, String)> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, OPERACAO.formulario)?;
    let tipo = dom
        .com_id("lblSerieTitulo")
        .next()
        .context("Tipo ausente do cadastro.")?;
    let tipo = super::nome_visivel(&tipo.texto());
    ensure!(!tipo.is_empty(), "Tipo vazio no cadastro.");
    let mut descricoes = form.com_id("txtDescricao");
    let campo_descricao = descricoes
        .next()
        .context("Descrição ausente do cadastro.")?;
    ensure!(
        descricoes.next().is_none()
            && campo_descricao.nome() == "input"
            && campo_descricao.atributo("name") == Some("txtDescricao")
            && !campo_descricao.presente("disabled"),
        "Descrição inválida no cadastro."
    );
    let descricao_efetiva = descricao.map(str::to_owned).unwrap_or_else(|| {
        campo_descricao
            .atributo("value")
            .unwrap_or_default()
            .to_owned()
    });
    let nivel_efetivo = nivel.unwrap_or(NivelDeAcesso::Publico);
    conferir_cadastro(html, &tipo, Some(&descricao_efetiva), Some(nivel_efetivo))?;
    ensure!(
        valor_oculto(form, "hdnIdDocumento").as_deref() == Some(documento)
            && valor_oculto(form, "hdnIdProcedimento").as_deref() == Some(processo),
        "O cadastro pertence a outro documento ou processo."
    );
    ensure!(
        valor_oculto(form, "hdnIdSerie")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
            && valor_oculto(form, "hdnFlagDocumentoCadastro").as_deref() == Some("1"),
        "Identidade do cadastro inválida."
    );
    ensure!(
        form.com_id("optPublico").any(|no| no.presente("checked")) && cadastro_oferece_salvar(html),
        "O cadastro público não oferece gravação."
    );
    if exigir_nenhum {
        let mut texto_inicial = form.descendentes().filter(|no| {
            no.atributo("name") == Some("rdoTextoInicial")
                && no.presente("checked")
                && !no.presente("disabled")
        });
        ensure!(
            texto_inicial.next().is_some_and(|no| {
                no.nome() == "input"
                    && no.atributo("type") == Some("radio")
                    && no.atributo("value") == Some("N")
            }) && texto_inicial.next().is_none(),
            "O cadastro não oferece criação com texto inicial vazio."
        );
    }
    let action = form
        .atributo("action")
        .context("Ação de cadastro ausente.")?;
    conferir_endereco_relativo_por(instalacao, action, ACAO, "id_procedimento", processo)?;
    let (_, consulta) = action
        .split_once('?')
        .context("Consulta de cadastro ausente.")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        consulta.acao_de_origem() == Ok(ACAO.como_na_url())
            && consulta.unico("arvore") == Ok("1")
            && consulta.valores("id_documento").next().is_none(),
        "A ação do cadastro diverge da criação relacionada."
    );
    Ok((tipo, descricao_efetiva))
}

#[cfg(test)]
pub(super) fn cadastro(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
) -> anyhow::Result<(String, String)> {
    validar_cadastro_relacionada(instalacao, html, processo, documento, None, None, true)
}

#[cfg(test)]
pub(super) fn submissao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: Option<&str>,
    descricao: &str,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        unidade,
        &[
            ("hdnFlagDocumentoCadastro", "2"),
            ("rdoNivelAcesso", "0"),
            ("rdoTextoInicial", "N"),
            ("txtDescricao", descricao),
        ],
    )
}

#[expect(clippy::too_many_arguments)]
fn submissao_completa(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: Option<&str>,
    descricao: &str,
    nivel: NivelDeAcesso,
    hipotese: Option<&str>,
    texto_padrao: Option<&super::texto_padrao::TextoPadrao>,
    modelo: Option<&str>,
    extras: CamposExtrasCriacao<'_>,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    if extras.vazio()
        && nivel == NivelDeAcesso::Publico
        && texto_padrao.is_none()
        && modelo.is_none()
    {
        return derivar_submissao(
            &OPERACAO,
            instalacao,
            tela,
            unidade,
            &[
                ("hdnFlagDocumentoCadastro", "2"),
                ("rdoNivelAcesso", "0"),
                ("rdoTextoInicial", "N"),
                ("txtDescricao", descricao),
            ],
        );
    }
    let nivel_valor = if nivel == NivelDeAcesso::Restrito {
        "1"
    } else {
        "0"
    };
    let mut campos = vec![
        ("hdnFlagDocumentoCadastro", "2"),
        ("rdoNivelAcesso", nivel_valor),
        ("txtDescricao", descricao),
    ];
    if let Some(id_hipotese) = hipotese {
        campos.push(("selHipoteseLegal", id_hipotese));
    }
    let operacao = if let Some(tp) = texto_padrao {
        campos.push(("rdoTextoInicial", "T"));
        campos.push(("txtTextoPadrao", tp.nome.as_str()));
        campos.push(("hdnIdTextoPadrao", tp.id.as_str()));
        &OPERACAO_TEXTO_PADRAO
    } else if let Some(mod_num) = modelo {
        campos.push(("rdoTextoInicial", "D"));
        campos.push(("txtProtocoloDocumentoTextoBase", mod_num));
        &OPERACAO_MODELO
    } else {
        campos.push(("rdoTextoInicial", "N"));
        &OPERACAO
    };
    derivar_submissao_criacao(operacao, instalacao, tela, unidade, &campos, extras)
}

pub(crate) fn tentar_criar_relacionada(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::CriarRelacionada {
                numero,
                processo,
                descricao,
                numero_documento,
                nome_arvore,
                observacao,
                nivel,
                hipotese_legal,
                texto_padrao,
                modelo,
                copia_editavel,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    if hipotese_legal.is_some() && *nivel != Some(NivelDeAcesso::Restrito) {
        return Some(Err(
            super::ErroNivelDeConfirmacao::HipoteseExigeNivelRestrito.into(),
        ));
    }
    let nivel_efetivo = nivel.unwrap_or(NivelDeAcesso::Publico);
    if *confirmar
        && let Err(erro) =
            validar_nivel_de_confirmacao(Some(nivel_efetivo), hipotese_legal.as_deref())
    {
        return Some(Err(erro.into()));
    }
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoCriarRelacionada,
                sessao.origem,
            )?;
        }
        let pasta_copia = if *confirmar {
            if let Some(pasta) = copia_editavel {
                crate::foto_documento::conferir_pasta(pasta)?;
                Some(pasta)
            } else {
                None
            }
        } else {
            None
        };
        let instalacao = Instalacao::interpretar(sessao.origem).context("Origem inválida.")?;
        let unidade = cli.unidade.as_deref();
        let extras = CamposExtrasCriacao {
            numero: numero_documento.as_deref(),
            nome_arvore: nome_arvore.as_deref(),
            observacao: observacao.as_deref(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let (aberto, acoes) =
            abrir_para_escrever(sessao, &leitura(processo, unidade, true), indice, &mut rede)?;
        let unidade_ativa = aberto.unidade.context("Unidade ausente da árvore.")?;
        ensure!(
            siglas_abertas(&aberto.arvore.aberto_em)
                .ok()
                .is_some_and(|siglas| siglas.contains(&unidade_ativa)),
            "O processo precisa estar aberto na unidade."
        );
        let id_processo = &aberto.arvore.processo.id;
        let mut candidatos = aberto
            .arvore
            .documentos
            .iter()
            .filter(|no| no.numero_sei.as_deref() == Some(numero.as_str()));
        let origem = candidatos
            .next()
            .context("Documento de origem ausente da árvore.")?;
        ensure!(candidatos.next().is_none(), "Documento de origem ambíguo.");
        let href = oferta(&acoes.html_da_arvore, &origem.id)?
            .context("O documento não oferece criação relacionada.")?;
        conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_procedimento", id_processo)?;
        let url =
            conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_documento", &origem.id)?;
        let (html, mime) = obter_tela(&mut rede, &acoes.cookie, &url)?;
        let (tipo, descricao_efetiva) = validar_cadastro_relacionada(
            &instalacao,
            &html,
            id_processo,
            &origem.id,
            descricao.as_deref(),
            *nivel,
            texto_padrao.is_none() && modelo.is_none(),
        )?;
        validar_campos_extras(&html, extras)?;
        let codificacao = codificacao_da_tela(&mime).context("Codificação do cadastro ausente.")?;
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let texto_resolvido = if let Some(nome) = texto_padrao {
            Some(super::texto_padrao::resolver(
                &mut rede,
                &instalacao,
                &tela,
                &acoes.cookie,
                nome,
            )?)
        } else {
            None
        };
        let modelo_resolvido = modelo
            .as_ref()
            .map(|num| super::modelo::conferir(&html, num))
            .transpose()?;
        let id_hipotese = if nivel_efetivo == NivelDeAcesso::Restrito {
            let mut requisicoes_ajax = 0u32;
            Some(crate::processo_criar_hipotese::resolver(
                &mut rede,
                &instalacao,
                &tela,
                &acoes.cookie,
                &mut requisicoes_ajax,
                hipotese_legal.as_deref(),
            )?)
        } else {
            None
        };
        let mut arvore_depois = None;
        let numero_novo = if *confirmar {
            let submissao = submissao_completa(
                &instalacao,
                &tela,
                Some(&unidade_ativa),
                &descricao_efetiva,
                nivel_efetivo,
                id_hipotese.as_deref(),
                texto_resolvido.as_ref(),
                modelo_resolvido.as_deref(),
                extras,
            )?;
            let antes = FotoDaCriacao::da_arvore(&aberto.arvore);
            Some(postar_e_verificar_com(
                &mut rede,
                submissao,
                sessao.cookie,
                &antes,
                &tipo,
                extras,
                EnvioDoControle::post,
                |rede| {
                    let pedido = leitura(processo, unidade, false);
                    if pasta_copia.is_none() {
                        let reler = if pedido.unidade.is_some() {
                            reler_arvore_publicada_com_unidade
                        } else {
                            reler_arvore_publicada
                        };
                        if let Some(endereco) = &acoes.endereco_da_arvore
                            && let Some(depois) =
                                reler(sessao, &pedido, indice, rede, endereco, id_processo)?
                        {
                            return Ok(FotoDaCriacao::da_arvore(&depois));
                        }
                    }
                    let (depois, novas_acoes) = abrir_para_escrever(sessao, &pedido, indice, rede)?;
                    arvore_depois = Some(ArvoreDoLote {
                        nup: depois.arvore.processo.nup.clone(),
                        id_procedimento: depois.arvore.processo.id.clone(),
                        html: novas_acoes.html_da_arvore,
                        unidade: depois.unidade,
                        resolvido_por: depois.resolvido_por,
                    });
                    Ok(FotoDaCriacao::da_arvore(&depois.arvore))
                },
            )?)
        } else {
            None
        };
        let copia = match (pasta_copia, &numero_novo, &arvore_depois) {
            (Some(pasta), Some(numero_sei), Some(lote)) => {
                Some(crate::documento_criar_cli::preparar_copia_editavel(
                    pasta, numero_sei, processo, sessao, indice, &mut rede, lote,
                ))
            }
            _ => None,
        };
        let copia_ok = copia.as_ref().and_then(|r| r.as_ref().ok());
        if cli.json {
            let mut valor = json!({
                "nup": processo.as_str(),
                "numero_documento_origem": numero.as_str(),
                "tipo": tipo,
                "descricao": descricao_efetiva,
                "nivel": nivel_efetivo,
                "unidade": unidade_ativa,
                "numero_sei": numero_novo,
                "confirmado": numero_novo.is_some(),
                "requisicoes": rede.feitas(),
            });
            if let Some(obj) = valor.as_object_mut() {
                if let Some(ref h) = id_hipotese {
                    obj.insert("hipotese_legal".to_owned(), json!(h));
                }
                if let Some(n) = extras.numero {
                    obj.insert("numero".to_owned(), json!(n));
                }
                if let Some(arv) = extras.nome_arvore {
                    obj.insert("nome_arvore".to_owned(), json!(arv));
                }
                if let Some(obs) = extras.observacao {
                    obj.insert("observacao".to_owned(), json!(obs));
                }
                if let Some(ref tp) = texto_resolvido {
                    obj.insert("texto_padrao".to_owned(), json!(tp));
                }
                if let Some(ref m) = modelo_resolvido {
                    obj.insert("modelo_solicitado".to_owned(), json!(m));
                }
                if let Some(c) = copia_ok {
                    obj.insert("copia_editavel".to_owned(), json!(c));
                }
            }
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(novo) = &numero_novo {
            println!(
                "Documento {tipo} {novo} criado a partir da publicação de {numero}.",
                numero = numero.as_str()
            );
            if let Some(c) = copia_ok {
                println!("Cópia editável preparada: {}", c.arquivo);
            }
        } else {
            println!(
                "Prévia de criação de {tipo} a partir da publicação de {}.",
                numero.as_str()
            );
        }
        if let Some(Err(erro)) = copia {
            return Err(erro);
        }
        Ok(())
    }))
}
