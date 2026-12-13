//! Disponibilização integral para um contato oferecido pelo SEI.
use super::liberacao_oferta::{ACAO, AUTOCOMPLETE, COMPLEMENTO, FORMULARIO, destino};
use super::{UsoDaLista, abrir_lista, ler_lista, mesmo_escopo, texto};
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_consulta_ajax, derivar_submissao_com_action,
    enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::EnvioDoProcesso;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::{arvore, javascript::url_de_autocomplete};
use crate::transporte::decodificar_resposta_xml;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context, ensure};

const CONTATO: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::ContatoAutoCompletarAcessoExterno,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "processo-acesso-externo-pen1, autocomplete de contato",
    },
};
const DADOS: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::AcessoExternoDadosDestinatario,
    campos: &["id_procedimento", "id_contato"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "processo-acesso-externo-pen1, XML de complementos do contato",
    },
};
const OCULTOS: &[&str] = &[
    "hdnIdContato",
    "hdnEmailDestinatario",
    "hdnIdParticipante",
    "hdnIdUsuarioExterno",
    "hdnFlag",
];
const OCULTOS_REESCRITOS: &[&str] = &[
    "hdnIdContato",
    "hdnEmailDestinatario",
    "hdnIdParticipante",
    "hdnIdUsuarioExterno",
    "hdnFlag",
    "hdnProtocolos",
];
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: OCULTOS,
    campos_ocultos_reescritos: OCULTOS_REESCRITOS,
    campos_usuario: &[
        "selEmailUnidade",
        "txtDestinatario",
        "txtEmailDestinatario",
        "txaMotivo",
        "rdoTipo",
        "txtDias",
        "pwdSenha",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::LiberacaoDeAcessoExterno,
    },
};

pub(super) fn remetente(tela: &TelaServida<'_>, pedido: Option<&str>) -> anyhow::Result<String> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let mut selecoes = form.com_id("selEmailUnidade");
    let select = selecoes.next().context("RemetentesDaUnidadeAusentes")?;
    ensure!(
        select.nome() == "select" && !select.presente("disabled") && selecoes.next().is_none(),
        "RemetentesDaUnidadeInvalidos"
    );
    let boas: Vec<_> = select
        .elementos("option")
        .filter(|opcao| !opcao.presente("disabled"))
        .filter_map(|opcao| {
            let valor = opcao.atributo("value")?;
            (!valor.is_empty() && valor != "null").then_some((valor, opcao))
        })
        .collect();
    let candidatos: Vec<_> = boas
        .iter()
        .filter(|(valor, opcao)| match pedido {
            Some(pedido) => *valor == pedido || texto(*opcao).eq_ignore_ascii_case(pedido),
            None => boas.len() == 1 || opcao.presente("selected"),
        })
        .collect();
    let [(valor, _)] = candidatos.as_slice() else {
        anyhow::bail!(
            "Remetente não identificado de forma única. Confira a oferta da unidade e use --de"
        );
    };
    Ok((*valor).to_owned())
}

fn consultar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    rede: &mut Contador<'_, impl EnvioDoProcesso>,
    cookie: &str,
    consulta: &ConsultaAjax,
    prefixo: &str,
    campos: &[(&str, &str)],
) -> anyhow::Result<RespostaAjax> {
    let dom = arvore(tela.html);
    let url = url_de_autocomplete(&dom, prefixo).context("ConsultaAoDestinatarioNaoOferecida")?;
    let post = derivar_consulta_ajax(consulta, instalacao, tela, &url, campos)?;
    let resposta = rede.post(post, cookie)?;
    let xml = decodificar_resposta_xml(resposta.resposta)?;
    Ok(RespostaAjax::ler(xml.as_str())?)
}

pub(super) struct Contato {
    pub(super) id: String,
    pub(super) nome: String,
    pub(super) participante: String,
    pub(super) externo: String,
    pub(super) email: String,
}

pub(super) struct DadosDoEnvio<'a> {
    pub(super) remetente: &'a str,
    pub(super) contato: &'a Contato,
    pub(super) motivo: &'a str,
    pub(super) dias: u32,
    pub(super) senha: &'a str,
    pub(super) hdn_protocolos: Option<&'a str>,
}

pub(super) fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: Option<&str>,
    url: &str,
    dados: DadosDoEnvio<'_>,
) -> anyhow::Result<SubmissaoDerivada> {
    let relativo = url
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .context("DestinoDeLiberacaoDivergente")?;
    let contato = dados.contato;
    let dias = dados.dias.to_string();
    let mut campos = vec![
        ("selEmailUnidade", dados.remetente),
        ("txtDestinatario", contato.nome.as_str()),
        ("hdnIdContato", contato.id.as_str()),
        ("hdnIdParticipante", contato.participante.as_str()),
        ("hdnIdUsuarioExterno", contato.externo.as_str()),
        ("txtEmailDestinatario", contato.email.as_str()),
        ("hdnEmailDestinatario", contato.email.as_str()),
        ("txaMotivo", dados.motivo),
        (
            "rdoTipo",
            if dados.hdn_protocolos.is_some() {
                "P"
            } else {
                "I"
            },
        ),
        ("hdnFlag", "1"),
        ("txtDias", dias.as_str()),
        ("pwdSenha", dados.senha),
    ];
    if let Some(protocolos) = dados.hdn_protocolos {
        campos.push(("hdnProtocolos", protocolos));
    }
    let post = derivar_submissao_com_action(
        &OPERACAO,
        instalacao,
        tela,
        unidade,
        &campos,
        Some(relativo),
    )?;
    ensure!(post.url() == url, "DestinoDeLiberacaoDivergente");
    Ok(post)
}

fn resolver_contato(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    rede: &mut Contador<'_, impl EnvioDoProcesso>,
    cookie: &str,
    processo: &str,
    nome: &str,
    email_pedido: Option<&str>,
) -> anyhow::Result<Contato> {
    let resposta = consultar(
        instalacao,
        tela,
        rede,
        cookie,
        &CONTATO,
        AUTOCOMPLETE,
        &[("palavras_pesquisa", nome)],
    )?;
    ensure!(
        resposta.raiz_tem_nome("itens"),
        "AutocompleteDeAcessoExternoIlegivel"
    );
    let contatos: Vec<_> = resposta
        .elementos("item")
        .into_iter()
        .filter_map(|item| Some((item.atributo("id")?, item.atributo("descricao")?)))
        .filter(|(id, rotulo)| {
            !id.is_empty()
                && id.bytes().all(|b| b.is_ascii_digit())
                && (rotulo.eq_ignore_ascii_case(nome)
                    || rotulo
                        .rsplit_once(" (")
                        .is_some_and(|(n, _)| n.eq_ignore_ascii_case(nome)))
        })
        .collect();
    let [(id, rotulo)] = contatos.as_slice() else {
        anyhow::bail!("Destinatário não identificado de forma única no autocomplete");
    };
    let resposta = consultar(
        instalacao,
        tela,
        rede,
        cookie,
        &DADOS,
        COMPLEMENTO,
        &[("id_procedimento", processo), ("id_contato", id)],
    )?;
    ensure!(
        resposta.raiz_tem_nome("complementos"),
        "ComplementoDeAcessoExternoIlegivel"
    );
    let complementos = resposta.elementos("complemento");
    let campo = |nome| -> anyhow::Result<&str> {
        let mut valores = complementos
            .iter()
            .filter(|no| no.atributo("nome") == Some(nome));
        let valor = valores.next().context("CampoDeComplementoAusente")?;
        ensure!(valores.next().is_none(), "CampoDeComplementoRepetido");
        Ok(valor.texto().trim())
    };
    let participante = campo("IdParticipante")?;
    let externo = campo("IdUsuarioExterno")?;
    ensure!(
        [participante, externo]
            .iter()
            .all(|v| v.bytes().all(|b| b.is_ascii_digit())),
        "IdentidadeDeComplementoInvalida"
    );
    let cadastrado = campo("Email")?;
    let email = if externo.is_empty() {
        email_pedido.context("Informe --email para um contato sem usuário externo cadastrado")?
    } else {
        ensure!(
            email_pedido.is_none_or(|pedido| pedido.eq_ignore_ascii_case(cadastrado)),
            "O e-mail solicitado diverge do cadastro do usuário externo"
        );
        cadastrado
    };
    ensure!(
        !email.chars().any(char::is_whitespace)
            && !email.chars().any(char::is_control)
            && email
                .split_once('@')
                .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@')),
        "EmailDeAcessoExternoInvalido"
    );
    Ok(Contato {
        id: (*id).to_owned(),
        nome: (*rotulo).to_owned(),
        participante: participante.to_owned(),
        externo: externo.to_owned(),
        email: email.to_owned(),
    })
}

pub(crate) fn aceite_302(localizacao: Option<&str>, origem: &str, processo: &str) -> bool {
    localizacao
        .and_then(|url| consulta_do_controlador(url, origem))
        .and_then(|consulta| ConsultaDoControlador::ler(consulta).ok())
        .is_some_and(|consulta| {
            consulta.sem_chaves_repetidas()
                && consulta.acao() == Ok(super::ACAO.como_na_url())
                && consulta.unico("id_procedimento") == Ok(processo)
        })
}

pub(crate) fn tentar_liberar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::LiberarAcessoExterno(args)),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let crate::processo_acessos_externos::LiberarAcessoExternoArgs {
        numero,
        destinatario,
        email,
        dias,
        motivo,
        de,
        documentos,
        confirmar,
    } = args;
    Some(com_sessao(cli, |sessao, indice| {
        let motivo = motivo.trim();
        ensure!(!motivo.is_empty(), "MotivoDeLiberacaoVazio");
        let credenciais = if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::ProcessoLiberarAcessoExterno,
                sessao.origem,
            )?;
            Some(crate::documento_assinar_cli::credenciais(sessao.origem)?)
        } else {
            None
        };
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let lista = abrir_lista(
            sessao,
            numero,
            cli.unidade.as_deref(),
            indice,
            &mut rede,
            UsoDaLista::Liberacao,
        )?;
        let processo = &lista.id_processo;
        let tela = TelaServida {
            url: &lista.url,
            html: &lista.html,
            codificacao: codificacao_da_tela(&lista.mime)
                .context("CharsetDeAcessoExternoInesperado")?,
        };
        let url =
            destino(&instalacao, &lista.html, processo).context("LiberacaoDeAcessoNaoOferecida")?;
        if lista.de_oferta_guardada {
            ensure!(
                mesmo_escopo(&lista.url, &url),
                "EscopoDaLiberacaoDivergente"
            );
        }
        let remetente = remetente(&tela, de.as_deref())?;
        let selecionados = if documentos.is_empty() {
            Vec::new()
        } else {
            let url_lupa = super::protocolos::url_lupa_protocolos(&instalacao, &tela, processo)?;
            super::protocolos::selecionar_protocolos(
                &mut rede,
                &lista.cookie,
                &url_lupa,
                documentos,
            )?
        };
        let hdn_protocolos = (!selecionados.is_empty()).then(|| {
            crate::formulario_web::valor_da_lupa(
                selecionados
                    .iter()
                    .map(|p| (p.id_documento.as_str(), p.rotulo.as_str())),
            )
        });
        let contato = resolver_contato(
            &instalacao,
            &tela,
            &mut rede,
            &lista.cookie,
            processo,
            destinatario.trim(),
            email.as_deref(),
        )?;
        let mut id_liberado = None;
        if let Some(credenciais) = credenciais {
            let post = derivar(
                &instalacao,
                &tela,
                lista.sigla.as_deref(),
                &url,
                DadosDoEnvio {
                    remetente: &remetente,
                    contato: &contato,
                    dias: *dias,
                    motivo,
                    senha: credenciais.senha(),
                    hdn_protocolos: hdn_protocolos.as_deref(),
                },
            )?;
            id_liberado = Some(
                (|| -> anyhow::Result<String> {
                    let resposta = enviar_submissao_via(post, sessao.cookie, |post, cookie| {
                        rede.post(post, cookie)
                    })?;
                    match resposta {
                        RespostaDoEnvio::Redirecionamento(redir) => {
                            ensure!(
                                aceite_302(redir.localizacao(), redir.url_do_envio(), processo),
                                "RedirecionamentoDeLiberacaoForaDoEscopo"
                            );
                        }
                        RespostaDoEnvio::Html(html) => {
                            super::conferir_tela_apos_liberacao(&instalacao, &html, processo)?;
                        }
                    }
                    let (depois, _) = obter_tela(&mut rede, &lista.cookie, &lista.url)?;
                    let resultado = ler_lista(&instalacao, &depois, processo)?;
                    if lista.de_oferta_guardada {
                        ensure!(
                            resultado.confere_escopo(&lista.url),
                            "EscopoDaReleituraDeLiberacaoDivergente"
                        );
                    }
                    let novas: Vec<_> = resultado
                        .itens
                        .iter()
                        .filter(|item| {
                            !lista.itens.iter().any(|a| a.id == item.id)
                                && item.email.eq_ignore_ascii_case(&contato.email)
                                && item.cancelada_em.is_empty()
                                && !item.validade.is_empty()
                        })
                        .collect();
                    let [liberado] = novas.as_slice() else {
                        anyhow::bail!("NovoRegistroDeLiberacaoAusenteOuAmbiguo");
                    };
                    Ok(liberado.id.clone())
                })()
                .context("LiberacaoDeAcessoExternoIncerta")?,
            );
        }
        let estado = if id_liberado.is_some() {
            "liberado"
        } else {
            "previa"
        };
        let tipo = if selecionados.is_empty() {
            "integral"
        } else {
            "parcial"
        };
        let docs_json: Vec<&str> = selecionados.iter().map(|d| d.numero_sei.as_str()).collect();
        if cli.json {
            let mut valor = serde_json::json!({
                "processo": numero.as_str(), "estado": estado, "tipo": tipo,
                "documentos": docs_json, "destinatario": contato.nome,
                "id_acesso_externo": id_liberado, "dias": dias, "requisicoes": rede.feitas(),
                "id_contato": contato.id, "email": contato.email,
                "id_remetente": remetente, "motivo": motivo,
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if id_liberado.is_none() {
            if selecionados.is_empty() {
                println!(
                    "Prévia: liberar acesso externo integral ao processo {} para {:?} (contato {}, e-mail {:?}) por {} dia(s). Remetente: ID {:?}. Motivo: {:?}. Nenhum acesso liberado. Use --confirmar no treinamento.",
                    numero.as_str(),
                    contato.nome,
                    contato.id,
                    contato.email,
                    dias,
                    remetente,
                    motivo
                );
            } else {
                println!(
                    "Prévia: liberar acesso externo parcial ({}) ao processo {} para {:?} (contato {}, e-mail {:?}) por {} dia(s). Remetente: ID {:?}. Motivo: {:?}. Nenhum acesso liberado. Use --confirmar no treinamento.",
                    docs_json.join(", "),
                    numero.as_str(),
                    contato.nome,
                    contato.id,
                    contato.email,
                    dias,
                    remetente,
                    motivo
                );
            }
        } else {
            println!(
                "Acesso externo ({tipo}) ao processo {} para {} por {} dia(s). Estado {}.",
                numero.as_str(),
                contato.nome,
                dias,
                estado
            );
        }
        Ok(())
    }))
}
