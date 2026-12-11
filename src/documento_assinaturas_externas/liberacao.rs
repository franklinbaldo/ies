//! Prévia e envio de uma liberação vinculada ao documento observado.
use super::liberacao_oferta::{ACAO, AUTOCOMPLETE, FORMULARIO, destino, remetente};
use super::{Lista, conferir_url, consultar_com, id_da_url, ler};
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, ConsultaAjax, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, Redirecionamento302, RespostaDoEnvio, ResultadoDoEnvio, TelaServida,
    consulta_do_controlador, derivar_consulta_ajax, derivar_submissao_com_action,
    enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento};
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::{Elemento, HtmlServido, arvore, javascript::url_de_autocomplete};
use crate::transporte::decodificar_resposta_xml;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};

const USUARIO: ConsultaAjax = ConsultaAjax {
    acao_ajax: AcaoAjaxDoSei::UsuarioExternoAutoCompletar,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "documento-assinatura-externa-ufrj, autocomplete de usuários externos",
    },
};
pub(super) const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnIdUsuario", "hdnProtocolos", "hdnSeries"],
    campos_ocultos_reescritos: &["hdnIdUsuario"],
    campos_usuario: &["selEmailUnidade", "txtUsuario", "txtDias", "pwdSenha"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::LiberacaoDeAssinaturaExterna,
    },
};

fn id_numerico(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

fn email_valido(email: &str) -> bool {
    !email.chars().any(|c| c.is_whitespace() || c.is_control())
        && email
            .split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@'))
}

fn resolver_usuario(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    rede: &mut Contador<'_, impl EnvioDoProcesso>,
    cookie: &str,
    email: &str,
) -> anyhow::Result<(String, String)> {
    let relativo = url_de_autocomplete(&arvore(tela.html), AUTOCOMPLETE)
        .context("AutocompleteDeUsuarioExternoNaoOferecido")?;
    let post = derivar_consulta_ajax(
        &USUARIO,
        instalacao,
        tela,
        &relativo,
        &[("palavras_pesquisa", email)],
    )?;
    let resposta = rede.post(post, cookie)?;
    let corpo = decodificar_resposta_xml(resposta.resposta)?;
    let xml = RespostaAjax::ler(corpo.as_str())?;
    ensure!(
        xml.raiz_tem_nome("itens"),
        "AutocompleteDeUsuarioExternoIlegivel"
    );
    let itens = xml.elementos("item");
    let candidatos: Vec<_> = itens
        .iter()
        .filter_map(|no| {
            let id = no.atributo("id")?;
            let rotulo = no.atributo("descricao")?;
            let (_, endereco) = rotulo.rsplit_once(" (")?;
            let endereco = endereco.strip_suffix(')')?;
            (id_numerico(id) && endereco.eq_ignore_ascii_case(email)).then_some((id, rotulo))
        })
        .collect();
    let [(id, rotulo)] = candidatos.as_slice() else {
        anyhow::bail!("Usuário externo não identificado de forma única pelo e-mail");
    };
    Ok(((*id).to_owned(), (*rotulo).to_owned()))
}

pub(super) fn conferir_escopo_do_formulario(tela: &TelaServida<'_>) -> anyhow::Result<()> {
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    for id in ["hdnProtocolos", "hdnSeries"] {
        let mut campos = form.com_id(id);
        let no = campos.next().context("EscopoDeAssinaturaExternaInvalido")?;
        ensure!(
            no.atributo("value") == Some("") && campos.next().is_none(),
            "EscopoDeAssinaturaExternaInvalido"
        );
    }
    ensure!(
        !form.elementos("input").any(|no| {
            matches!(
                no.atributo("name"),
                Some("chkSinProcesso" | "chkSinInclusao")
            ) && no.presente("checked")
        }) && !form.elementos("select").any(|no| {
            matches!(no.atributo("name"), Some("selProtocolos" | "selSeries"))
                && no
                    .elementos("option")
                    .any(|opcao| opcao.presente("selected"))
        }),
        "EscopoDeAssinaturaExternaInvalido"
    );
    Ok(())
}

fn area_da_lista(form: Elemento<'_>) -> anyhow::Result<Elemento<'_>> {
    let mut areas = form.com_id("divInfraAreaTabela");
    let area = areas.next().context("AreaDeAssinaturasExternasAusente")?;
    ensure!(
        areas.next().is_none() && area.nome() == "div",
        "AreaDeAssinaturasExternasInvalida"
    );
    Ok(area)
}

fn id_da_linha(linha: Elemento<'_>) -> Option<&str> {
    let celula = linha.elementos("td").next()?;
    let mut ancoras = celula.elementos("a").filter_map(|a| {
        let nome = a.atributo("name")?;
        let id = nome.strip_prefix("ID-")?;
        (id_numerico(id) && a.atributo("id")?.strip_prefix("lnkInfra") == Some(nome)).then_some(id)
    });
    let id = ancoras.next()?;
    ancoras.next().is_none().then_some(id)
}

pub(super) fn ancoras_anteriores(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
) -> anyhow::Result<Vec<String>> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    conferir_url(
        instalacao,
        form.atributo("action")
            .context("AcaoDeAssinaturasExternasAusente")?,
        identidade,
    )?;
    let area = area_da_lista(form)?;
    if area.descendentes().next().is_none()
        && area.texto().trim().is_empty()
        && form.com_id("hdnInfraNroItens").next().is_none()
    {
        return Ok(Vec::new());
    }
    let linhas = ler(instalacao, html, identidade)?;
    let mut ids: Vec<_> = area
        .elementos("tr")
        .filter_map(id_da_linha)
        .map(str::to_owned)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ensure!(
        ids.len() == linhas.len(),
        "IdentidadesDeAssinaturaExternaIncompletas"
    );
    Ok(ids)
}

pub(crate) fn id_do_redirecionamento(
    redir: &Redirecionamento302,
    identidade: (&str, &str),
) -> Option<String> {
    let (local, ancora) = redir.localizacao()?.split_once('#')?;
    let id = ancora.strip_prefix("ID-")?;
    let consulta =
        ConsultaDoControlador::ler(consulta_do_controlador(local, redir.url_do_envio())?).ok()?;
    (id_numerico(id)
        && consulta.sem_chaves_repetidas()
        && consulta.acao() == Ok(super::ACAO.como_na_url())
        && consulta.unico("acao_origem") == Ok(ACAO.como_na_url())
        && consulta.unico("arvore") == Ok("1")
        && consulta.unico("id_documento") == Ok(identidade.0)
        && consulta.unico("id_procedimento") == Ok(identidade.1))
    .then(|| id.to_owned())
}

pub(super) fn conferir_releitura(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
    id: &str,
    usuario: &str,
) -> anyhow::Result<()> {
    let linhas = ler(instalacao, html, identidade)?;
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let area = area_da_lista(form)?;
    let total = linhas.len();
    let palavra = if total == 1 { "registro" } else { "registros" };
    let legenda = format!("Lista de Liberações de Assinatura Externa ({total} {palavra}):");
    let tabela = area
        .elementos("table")
        .find(|t| t.elementos("caption").any(|c| c.texto().trim() == legenda))
        .context("LiberacaoDeAssinaturaExternaIncerta")?;
    let mut ancoradas = tabela
        .elementos("tr")
        .filter(|tr| id_da_linha(*tr) == Some(id));
    let linha = ancoradas
        .next()
        .context("LiberacaoDeAssinaturaExternaIncerta")?;
    let celulas: Vec<_> = linha
        .elementos("td")
        .map(|td| td.texto().trim().to_owned())
        .collect();
    ensure!(
        ancoradas.next().is_none()
            && celulas.len() == 9
            && celulas[1].eq_ignore_ascii_case(usuario)
            && !celulas[3].is_empty()
            && !celulas[4].is_empty()
            && celulas[7].is_empty(),
        "LiberacaoDeAssinaturaExternaIncerta"
    );
    Ok(())
}

fn ler_para_liberar(
    instalacao: &Instalacao,
    html: &HtmlServido,
    identidade: (&str, &str),
    oferta_guardada: Option<&str>,
) -> anyhow::Result<Lista<Vec<String>>> {
    let itens = ancoras_anteriores(instalacao, html, identidade)?;
    let dom = arvore(html);
    let form = localizar_formulario(&dom, FORMULARIO)?;
    let action = form
        .atributo("action")
        .context("AcaoDeAssinaturasExternasAusente")?;
    if let Some(url) = oferta_guardada {
        let liberacao = destino(instalacao, &dom, identidade)?;
        ensure!(
            super::cancelamento::mesmo_escopo(url, &liberacao),
            "EscopoDaLiberacaoDeAssinaturaExternaDivergente"
        );
    }
    Ok(Lista {
        itens,
        unidade: id_da_url(action, "infra_unidade_atual")
            .ok()
            .map(str::to_owned),
        sistema: id_da_url(action, "infra_sistema").ok().map(str::to_owned),
    })
}

pub(crate) fn tentar_liberar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::LiberarAssinaturaExterna {
                numero,
                usuario,
                dias,
                de,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let usuario = usuario.trim();
        ensure!(
            email_valido(usuario),
            "Informe o e-mail cadastrado do usuário externo"
        );
        if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let lista = consultar_com(sessao, &pedido, indice, &mut rede, true, ler_para_liberar)?;
        let identidade = (lista.id_documento.as_str(), lista.id_processo.as_str());
        let tela = TelaServida {
            url: &lista.url,
            html: &lista.html,
            codificacao: codificacao_da_tela(&lista.mime)
                .context("CharsetDeAssinaturaExternaInesperado")?,
        };
        let action = destino(&instalacao, &arvore(&lista.html), identidade)?;
        let de = remetente(&tela, de.as_deref())?;
        conferir_escopo_do_formulario(&tela)?;
        let (id_usuario, rotulo) =
            resolver_usuario(&instalacao, &tela, &mut rede, &lista.cookie, usuario)?;
        let mut id_liberacao = None;
        if *confirmar {
            let credenciais = crate::documento_assinar_cli::credenciais(sessao.origem)?;
            let campos = [
                ("selEmailUnidade", de.as_str()),
                ("txtUsuario", rotulo.as_str()),
                ("hdnIdUsuario", id_usuario.as_str()),
                ("txtDias", &dias.to_string()),
                ("pwdSenha", credenciais.senha()),
            ];
            let post = derivar_submissao_com_action(
                &OPERACAO,
                &instalacao,
                &tela,
                lista.sigla.as_deref(),
                &campos,
                Some(&action),
            )?;
            let resposta =
                enviar_submissao_via(post, sessao.cookie, |post, cookie| rede.post(post, cookie))
                    .context("LiberacaoDeAssinaturaExternaIncerta")?;
            let RespostaDoEnvio::Redirecionamento(redir) = resposta else {
                anyhow::bail!("LiberacaoDeAssinaturaExternaIncerta");
            };
            let id = id_do_redirecionamento(&redir, identidade)
                .context("LiberacaoDeAssinaturaExternaIncerta")?;
            ensure!(
                !lista.itens.contains(&id),
                "LiberacaoDeAssinaturaExternaIncerta"
            );
            let (depois, _) = obter_tela(&mut rede, &lista.cookie, &lista.url)
                .context("LiberacaoDeAssinaturaExternaIncerta")?;
            if lista.oferta_guardada {
                let dom = arvore(&depois);
                let form = localizar_formulario(&dom, FORMULARIO)?;
                ensure!(
                    form.atributo("action").is_some_and(|action| {
                        super::cancelamento::mesmo_escopo(&lista.url, action)
                    }),
                    "LiberacaoDeAssinaturaExternaIncerta"
                );
            }
            conferir_releitura(&instalacao, &depois, identidade, &id, usuario)?;
            id_liberacao = Some(id);
        }
        let estado = if id_liberacao.is_some() {
            EstadoLiberacao::Liberado
        } else {
            EstadoLiberacao::Previa
        };
        if cli.json {
            let mut valor = serde_json::to_value(ReciboLiberacao {
                numero: numero.as_str(),
                processo: &lista.nup,
                estado,
                usuario,
                dias: *dias,
                id_liberacao: id_liberacao.as_deref(),
                requisicoes: rede.feitas(),
            })?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "Assinatura externa do documento {} para {usuario} por {dias} dia(s). Estado {}.",
                numero.as_str(),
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
    numero: &'a str,
    processo: &'a str,
    estado: EstadoLiberacao,
    usuario: &'a str,
    dias: u16,
    id_liberacao: Option<&'a str>,
    requisicoes: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_liberacao_assinatura_externa_preserva_json_legado() {
        for (estado, texto, id) in [
            (EstadoLiberacao::Previa, "previa", None),
            (EstadoLiberacao::Liberado, "liberado", Some("55")),
        ] {
            let novo = serde_json::to_value(ReciboLiberacao {
                numero: "0001234",
                processo: "00001.000001/2026-01",
                estado,
                usuario: "pessoa@exemplo.br",
                dias: 5,
                id_liberacao: id,
                requisicoes: 3,
            })
            .unwrap();
            let legado = serde_json::json!({
                "numero": "0001234",
                "processo": "00001.000001/2026-01",
                "estado": texto,
                "usuario": "pessoa@exemplo.br",
                "dias": 5,
                "id_liberacao": id,
                "requisicoes": 3,
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}
