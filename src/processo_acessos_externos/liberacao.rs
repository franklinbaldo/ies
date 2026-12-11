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
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: OCULTOS,
    campos_ocultos_reescritos: OCULTOS,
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
    let campos = [
        ("selEmailUnidade", dados.remetente),
        ("txtDestinatario", contato.nome.as_str()),
        ("hdnIdContato", contato.id.as_str()),
        ("hdnIdParticipante", contato.participante.as_str()),
        ("hdnIdUsuarioExterno", contato.externo.as_str()),
        ("txtEmailDestinatario", contato.email.as_str()),
        ("hdnEmailDestinatario", contato.email.as_str()),
        ("txaMotivo", dados.motivo),
        ("rdoTipo", "I"),
        ("hdnFlag", "1"),
        ("txtDias", dias.as_str()),
        ("pwdSenha", dados.senha),
    ];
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
        acao:
            Some(ProcessoAcao::LiberarAcessoExterno {
                numero,
                destinatario,
                email,
                dias,
                motivo,
                de,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let motivo = motivo.trim();
        ensure!(!motivo.is_empty(), "MotivoDeLiberacaoVazio");
        let credenciais = if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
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
                },
            )?;
            let resposta =
                enviar_submissao_via(post, sessao.cookie, |post, cookie| rede.post(post, cookie))
                    .context("LiberacaoDeAcessoExternoIncerta")?;
            let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
                anyhow::bail!("LiberacaoDeAcessoExternoIncerta");
            };
            ensure!(
                aceite_302(redir.localizacao(), redir.url_do_envio(), processo),
                "LiberacaoDeAcessoExternoIncerta"
            );
            let (depois, _) = obter_tela(&mut rede, &lista.cookie, &lista.url)
                .context("LiberacaoDeAcessoExternoIncerta")?;
            let resultado = ler_lista(&instalacao, &depois, processo)
                .context("LiberacaoDeAcessoExternoIncerta")?;
            if lista.de_oferta_guardada {
                ensure!(
                    resultado.confere_escopo(&lista.url),
                    "LiberacaoDeAcessoExternoIncerta"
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
                anyhow::bail!("LiberacaoDeAcessoExternoIncerta");
            };
            id_liberado = Some(liberado.id.clone());
        }
        let estado = if id_liberado.is_some() {
            EstadoLiberacao::Liberado
        } else {
            EstadoLiberacao::Previa
        };
        if cli.json {
            let mut valor = serde_json::to_value(ReciboLiberacao {
                processo: numero.as_str(),
                estado,
                destinatario: &contato.nome,
                id_acesso_externo: id_liberado.as_deref(),
                dias: *dias,
                requisicoes: rede.feitas(),
                id_contato: &contato.id,
                email: &contato.email,
                id_remetente: &remetente,
                motivo,
            })?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if id_liberado.is_none() {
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
                "Acesso externo ao processo {} para {} por {} dia(s). Estado {}.",
                numero.as_str(),
                contato.nome,
                dias,
                estado.codigo()
            );
        }
        Ok(())
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoLiberacao {
    Previa,
    Liberado,
}

impl EstadoLiberacao {
    const fn codigo(self) -> &'static str {
        match self {
            Self::Previa => "previa",
            Self::Liberado => "liberado",
        }
    }
}

#[derive(serde::Serialize)]
struct ReciboLiberacao<'a> {
    processo: &'a str,
    estado: EstadoLiberacao,
    destinatario: &'a str,
    id_acesso_externo: Option<&'a str>,
    dias: u32,
    requisicoes: u8,
    id_contato: &'a str,
    email: &'a str,
    id_remetente: &'a str,
    motivo: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_liberacao_acesso_externo_preserva_json_legado() {
        for (estado, texto, id) in [
            (EstadoLiberacao::Previa, "previa", None),
            (EstadoLiberacao::Liberado, "liberado", Some("88")),
        ] {
            let novo = serde_json::to_value(ReciboLiberacao {
                processo: "00001.000001/2026-01",
                estado,
                destinatario: "Fulano",
                id_acesso_externo: id,
                dias: 7,
                requisicoes: 3,
                id_contato: "10",
                email: "f@exemplo.br",
                id_remetente: "1",
                motivo: "Vista",
            })
            .unwrap();
            let legado = serde_json::json!({
                "processo": "00001.000001/2026-01",
                "estado": texto,
                "destinatario": "Fulano",
                "id_acesso_externo": id,
                "dias": 7,
                "requisicoes": 3,
                "id_contato": "10",
                "email": "f@exemplo.br",
                "id_remetente": "1",
                "motivo": "Vista",
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}
