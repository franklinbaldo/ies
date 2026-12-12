//! Agendamento no formulário servido, confirmado pela lista relida do documento.
use super::{ler, link};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    DocumentoNaArvoreAberto, PedidoDoAnexo, PedidoDoDocumento, ResolvidoPor,
    abrir_documento_com_unidade, abrir_documento_na_arvore,
};
use crate::tela_html::{Elemento, arvore};
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};

const AGENDAR: AcaoDoSei = AcaoDoSei::PublicacaoAgendar;
const FORM: &str = "frmPublicacaoCadastro";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AGENDAR,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarPublicacao"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdPublicacao",
        "hdnStaEstado",
        "hdnStaTipoVeiculoPublicacao",
        "hdnStaMotivo",
        "hdnIdVeiculoPublicacao",
        "hdnDtaDisponibilizacao",
    ],
    campos_ocultos_reescritos: &[
        "hdnStaMotivo",
        "hdnIdVeiculoPublicacao",
        "hdnDtaDisponibilizacao",
    ],
    campos_usuario: &[
        "txtDocumento",
        "txtIdentificacaoDocumento",
        "selStaMotivo",
        "selVeiculoPublicacao",
        "txtDisponibilizacao",
        "txaResumo",
        "txtPaginaIO",
        "txtDataIO",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AgendamentoDePublicacao,
    },
};

#[derive(Clone, Copy)]
struct Documento<'a> {
    processo: &'a str,
    id: &'a str,
    numero: &'a str,
}

fn documento(aberto: &DocumentoNaArvoreAberto) -> Documento<'_> {
    Documento {
        processo: &aberto.processo.id,
        id: &aberto.id_documento,
        numero: &aberto.numero,
    }
}

struct Pedido<'a> {
    data: String,
    resumo: &'a str,
    veiculo: Option<&'a str>,
    motivo: &'a str,
}

struct Plano {
    submissao: SubmissaoDerivada,
    veiculo: String,
    motivo: String,
}

pub(crate) fn data_da_publicacao(valor: &str) -> anyhow::Result<DataCivil> {
    DataCivil::ler(valor)
        .or_else(|| crate::cli_unidade_aux::data_do_acervo(valor).ok())
        .context("Use uma data civil em DD/MM/AAAA ou AAAA-MM-DD")
}

fn url_da_tela(instalacao: &Instalacao, href: &str, doc: Documento<'_>) -> anyhow::Result<String> {
    conferir_endereco_relativo_por(instalacao, href, AGENDAR, "id_procedimento", doc.processo)?;
    let url = conferir_endereco_relativo_por(instalacao, href, AGENDAR, "id_documento", doc.id)?;
    let (_, query) = href.split_once('?').context("Agendamento sem consulta")?;
    ensure!(
        ConsultaDoControlador::ler(query)?.unico("arvore") == Ok("1"),
        "Agendamento fora da árvore"
    );
    Ok(url)
}

fn oferta(instalacao: &Instalacao, html: &str, doc: Documento<'_>) -> anyhow::Result<String> {
    let barra = barra_do_no(html, doc.id)?.context("Barra do documento ausente")?;
    let dom = arvore(&barra);
    let mut agenda = None;
    for href in dom.elementos("a").filter_map(|no| no.atributo("href")) {
        ensure!(
            !menciona_acao(href, AcaoDoSei::PublicacaoListar),
            "O documento já oferece uma lista de publicações"
        );
        if menciona_acao(href, AGENDAR) {
            ensure!(
                agenda.replace(href).is_none(),
                "Oferta de agendamento ambígua"
            );
        }
    }
    url_da_tela(
        instalacao,
        agenda.context("Agendamento não oferecido na barra do documento")?,
        doc,
    )
}

fn controle<'a>(form: Elemento<'a>, nome: &str, tipo: &str) -> anyhow::Result<Elemento<'a>> {
    let mut controles = form.com_id(nome);
    let no = controles
        .next()
        .filter(|no| {
            no.nome() == tipo && no.atributo("name") == Some(nome) && !no.presente("disabled")
        })
        .with_context(|| format!("Controle de agendamento ausente ou inválido: {nome}"))?;
    ensure!(
        controles.next().is_none(),
        "Controle de agendamento ambíguo: {nome}"
    );
    Ok(no)
}

fn opcoes<'a>(select: Elemento<'a>) -> impl Iterator<Item = (&'a str, String)> {
    select.elementos("option").filter_map(|no| {
        let id = no.atributo("value")?;
        (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && !no.presente("disabled")).then(
            || {
                (
                    id,
                    no.texto().split_whitespace().collect::<Vec<_>>().join(" "),
                )
            },
        )
    })
}

fn escolher<'a>(select: Elemento<'a>, pedido: Option<&str>) -> anyhow::Result<(&'a str, String)> {
    use crate::indice_local::chave_da_unidade as chave;
    let opcoes: Vec<_> = opcoes(select).collect();
    let nome = pedido.map(chave).filter(|nome| !nome.is_empty());
    let mut candidatas = opcoes
        .iter()
        .filter(|(_, rotulo)| nome.as_ref().is_none_or(|nome| chave(rotulo) == *nome));
    let escolhida = candidatas
        .next()
        .context("Opção de agendamento não oferecida")?;
    ensure!(
        candidatas.next().is_none(),
        "Escolha uma opção publicada sem ambiguidade"
    );
    Ok(escolhida.clone())
}

fn escolher_veiculo<'a>(
    select: Elemento<'a>,
    pedido: Option<&str>,
    inicial: &str,
) -> anyhow::Result<(&'a str, String)> {
    let escolhido = if pedido.is_some() {
        escolher(select, pedido)?
    } else {
        let mut candidatas = opcoes(select).filter(|(id, _)| *id == inicial);
        let primeira = candidatas.next().context("Veículo inicial não oferecido")?;
        ensure!(candidatas.next().is_none(), "Veículo inicial ambíguo");
        primeira
    };
    ensure!(
        escolhido.0 == inicial,
        "Somente o veículo inicial publicado está coberto pelo agendamento"
    );
    Ok(escolhido)
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    doc: Documento<'_>,
    unidade: Option<&str>,
    pedido: &Pedido<'_>,
) -> anyhow::Result<Plano> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    let action = form
        .atributo("action")
        .context("Ação do cadastro ausente")?;
    url_da_tela(instalacao, action, doc)?;
    let (_, consulta) = action.split_once('?').context("Ação sem consulta")?;
    ensure!(
        ConsultaDoControlador::ler(consulta)?.acao_de_origem() == Ok(AGENDAR.como_na_url()),
        "Origem do envio do agendamento divergente"
    );
    ensure!(
        controle(form, "txtDocumento", "input")?.atributo("value") == Some(doc.numero)
            && controle(form, "hdnIdPublicacao", "input")?.atributo("value") == Some(""),
        "O formulário não corresponde a um novo agendamento do documento"
    );
    let inicial = controle(form, "hdnIdVeiculoPublicacao", "input")?
        .atributo("value")
        .context("Veículo inicial ausente")?;
    let (id_veiculo, veiculo) = escolher_veiculo(
        controle(form, "selVeiculoPublicacao", "select")?,
        pedido.veiculo,
        inicial,
    )?;
    let (id_motivo, motivo) = escolher(
        controle(form, "selStaMotivo", "select")?,
        Some(pedido.motivo),
    )?;
    ensure!(
        !controle(form, "selVeiculoIO", "select")?
            .elementos("option")
            .any(|no| {
                no.atributo("value")
                    .is_some_and(|v| !v.is_empty() && v != "null")
            }),
        "Agendamento pela Imprensa Nacional fora do formulário observado"
    );
    let identificacao = controle(form, "txtIdentificacaoDocumento", "input")?
        .atributo("value")
        .context("Identificação do documento ausente")?;
    let campos = [
        ("txtDocumento", doc.numero),
        ("txtIdentificacaoDocumento", identificacao),
        ("selVeiculoPublicacao", id_veiculo),
        ("hdnIdVeiculoPublicacao", id_veiculo),
        ("selStaMotivo", id_motivo),
        ("hdnStaMotivo", id_motivo),
        ("txtDisponibilizacao", pedido.data.as_str()),
        ("hdnDtaDisponibilizacao", pedido.data.as_str()),
        ("txaResumo", pedido.resumo),
        ("txtPaginaIO", ""),
        ("txtDataIO", ""),
    ];
    Ok(Plano {
        submissao: derivar_submissao(&OPERACAO, instalacao, tela, unidade, &campos)?,
        veiculo,
        motivo,
    })
}

fn oferta_no_escopo(
    instalacao: &Instalacao,
    controle: &str,
    url: &str,
    html: &crate::tela_html::HtmlServido,
    doc: Documento<'_>,
) -> bool {
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(controle, "infra_sistema"),
        id_decimal(controle, "infra_unidade_atual"),
    ) else {
        return false;
    };
    let dom = arvore(html);
    let mut forms = dom.com_id(FORM);
    let Some(form) = forms.next() else {
        return false;
    };
    let Some(action) = form.atributo("action") else {
        return false;
    };
    let Ok(action) = url_da_tela(instalacao, action, doc) else {
        return false;
    };
    forms.next().is_none()
        && form.nome() == "form"
        && crate::colheita_do_controle::compativel_com_unidade(url, sistema, unidade)
        && crate::colheita_do_controle::compativel_com_unidade(&action, sistema, unidade)
}

fn aceite(loc: &str, post: &str, doc: Documento<'_>) -> anyhow::Result<()> {
    let consulta = ConsultaDoControlador::ler(
        consulta_do_controlador(loc, post)
            .context("Redirecionamento de agendamento fora da origem")?,
    )?;
    ensure!(
        consulta.acao() == Ok(AcaoDoSei::ArvoreVisualizar.como_na_url())
            && consulta.acao_de_origem() == Ok(AGENDAR.como_na_url())
            && consulta.unico("id_documento") == Ok(doc.id)
            && consulta.unico("id_procedimento") == Ok(doc.processo)
            && consulta.unico("arvore") == Ok("1")
            && consulta.unico("atualizar_arvore") == Ok("1"),
        "Redirecionamento não confirmou o contexto do agendamento"
    );
    Ok(())
}

fn conferir_lista(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    doc: Documento<'_>,
    veiculo: &str,
    motivo: &str,
    pedido: &Pedido<'_>,
) -> anyhow::Result<()> {
    let itens = ler(instalacao, html, (doc.id, doc.processo), doc.numero)?;
    let [item] = itens.as_slice() else {
        anyhow::bail!("A releitura não publicou um único agendamento");
    };
    ensure!(
        item.veiculo == veiculo
            && item.motivo == motivo
            && item.data == pedido.data
            && item
                .resumo
                .split_whitespace()
                .eq(pedido.resumo.split_whitespace()),
        "A publicação relida diverge dos critérios de agendamento"
    );
    Ok(())
}

fn texto_previa(doc: Documento<'_>, veiculo: &str, motivo: &str, pedido: &Pedido<'_>) -> String {
    format!(
        "Prévia: agendar a publicação do documento {} no veículo {} para {}. Motivo: {:?}. Resumo: {:?}. Use --confirmar no treinamento.",
        doc.numero, veiculo, pedido.data, motivo, pedido.resumo
    )
}

pub(super) fn tentar_agendar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    use crate::{Documento as CliDocumento, DocumentoAcao, Domain};
    let Domain::Documento(CliDocumento {
        acao:
            Some(DocumentoAcao::AgendarPublicacao {
                numero,
                data,
                resumo,
                veiculo,
                motivo,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoAgendarPublicacao,
                sessao.origem,
            )?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
        let leitura = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let pedido = Pedido {
            data: data.to_string(),
            resumo: resumo.trim(),
            veiculo: veiculo.as_deref(),
            motivo,
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let tentou_arvore_indexada = *confirmar && leitura.unidade.is_none() && indice.ligado();
        let mut aberto = if tentou_arvore_indexada {
            crate::processo_obter::abrir_documento_na_arvore(sessao, &leitura, indice, &mut rede)?
        } else {
            abrir_documento_com_unidade(sessao, &leitura, indice, &mut rede)?
        };
        let mut url = oferta(&instalacao, &aberto.html, documento(&aberto))?;
        let (mut html, mut mime) = obter_tela(&mut rede, &aberto.cookie, &url)?;
        let formulario_no_escopo = oferta_no_escopo(
            &instalacao,
            sessao.url_do_controle,
            &url,
            &html,
            documento(&aberto),
        );
        let atalho_verificado = tentou_arvore_indexada
            && aberto.resolvido_por == ResolvidoPor::IndiceLink
            && formulario_no_escopo;
        if tentou_arvore_indexada && !atalho_verificado && aberto.unidade.is_none() {
            aberto = abrir_documento_com_unidade(sessao, &leitura, indice, &mut rede)?;
            url = oferta(&instalacao, &aberto.html, documento(&aberto))?;
            (html, mime) = obter_tela(&mut rede, &aberto.cookie, &url)?;
        }
        let doc = documento(&aberto);
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .context("Codificação do formulário de agendamento desconhecida")?,
        };
        let plano = preparar(&instalacao, &tela, doc, aberto.unidade.as_deref(), &pedido)?;
        let Plano {
            submissao,
            veiculo,
            motivo,
        } = plano;
        if *confirmar {
            (|| -> anyhow::Result<()> {
                let resposta =
                    enviar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c))?;
                let RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
                    anyhow::bail!("O agendamento não retornou o redirecionamento observado");
                };
                aceite(
                    resposta
                        .localizacao()
                        .context("O agendamento não retornou Location")?,
                    resposta.url_do_envio(),
                    doc,
                )?;
                let arvore_fresca = if atalho_verificado {
                    let releitura = abrir_documento_na_arvore(sessao, &leitura, indice, &mut rede)?;
                    ensure!(
                        releitura.resolvido_por == ResolvidoPor::IndiceLink
                            && releitura.numero == doc.numero
                            && releitura.id_documento == doc.id
                            && releitura.processo.id == doc.processo
                            && releitura.processo.nup == aberto.processo.nup,
                        "Documento, processo ou NUP divergente na releitura"
                    );
                    releitura.html
                } else {
                    super::reler_arvore(sessao, &leitura, indice, &mut rede, &aberto)?
                };
                let url_lista = link(&instalacao, &arvore_fresca, doc.id, doc.processo)?;
                let (lista, _) = obter_tela(&mut rede, &aberto.cookie, &url_lista)?;
                conferir_lista(&instalacao, &lista, doc, &veiculo, &motivo, &pedido)?;
                super::reuso::guardar(
                    &instalacao,
                    sessao,
                    &aberto.cookie,
                    indice,
                    doc.id,
                    &url_lista,
                );
                Ok(())
            })()
            .context(
                "Agendamento sem confirmação por releitura. Confira a lista antes de repetir",
            )?;
        }
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": doc.numero, "processo": aberto.processo.nup, "veiculo": veiculo,
                "motivo": motivo, "data": pedido.data, "resumo": pedido.resumo,
                "agendado": confirmar, "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if *confirmar {
            println!(
                "Publicação do documento {} agendada no veículo {} para {} e conferida na lista.",
                doc.numero, veiculo, pedido.data
            );
        } else {
            println!("{}", texto_previa(doc, &veiculo, &motivo, &pedido));
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn agendamento_sem_veiculo_usa_o_id_inicial_publicado() {
        let html = crate::tela_html::HtmlServido::de_teste(
            "<select><option value='7'>Diário</option><option value='007'>Boletim</option></select>",
        );
        let dom = arvore(&html);
        let select = dom.elementos("select").next().unwrap();
        let (id, nome) = escolher_veiculo(select, None, "007").unwrap();
        assert_eq!((id, nome.as_str()), ("007", "Boletim"));
        assert!(escolher_veiculo(select, Some("Boletim"), "007").is_ok());
        assert!(escolher_veiculo(select, Some("Diário"), "007").is_err());
        assert!(escolher_veiculo(select, None, "008").is_err());
    }

    #[test]
    fn previa_exibe_motivo_e_resumo_sem_injetar_linhas() {
        let doc = Documento {
            processo: "007",
            id: "008",
            numero: "0000101",
        };
        let pedido = Pedido {
            data: "29/02/2024".to_string(),
            resumo: "Resumo sintético\nSegunda linha",
            veiculo: None,
            motivo: "Publicação",
        };
        let texto = texto_previa(doc, "Boletim", "Publicação", &pedido);
        assert_eq!(
            texto,
            "Prévia: agendar a publicação do documento 0000101 no veículo Boletim para 29/02/2024. Motivo: \"Publicação\". Resumo: \"Resumo sintético\\nSegunda linha\". Use --confirmar no treinamento."
        );
        assert_eq!(texto.lines().count(), 1);
    }
}
