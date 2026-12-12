//! Cadastro de comentário na relação documental e confirmação por releitura.
use super::{RELACAO, conferir_url, consultar, ler, ler_cadastro_vazio, link, url_do_cadastro};
use crate::acao_do_sei::AcaoDoSei;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso, FalhaNaTentativa,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, derivar_submissao, tentar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_comentar::conferir_efeito;
use crate::processo_comentar_web::endereco_do_cadastro;
use crate::processo_comentarios::ComentariosLidos;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoAnexo, PedidoDoDocumento, SessaoDoProcesso, abrir_documento_na_arvore,
};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
use serde_json::json;

const CADASTRAR: AcaoDoSei = AcaoDoSei::ComentarioCadastrar;
const INCERTO: &str =
    "ComentarioDocumentalNaoConfirmado: consulte a lista antes de repetir a confirmação";
const OBSERVADO_SEM_ACEITE: &str = "ComentarioDocumentalObservadoSemAceite: a lista mostra um comentário novo, mas sem o aceite esperado não é possível atribuí-lo a esta tentativa; confira a lista antes de repetir";
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CADASTRAR,
    formulario: "frmComentarioCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarComentario"),
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::ComentarioNoDocumento,
    },
};

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    (processo, relacao): (&str, &str),
    texto: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    ler_cadastro_vazio(instalacao, tela.html, processo, relacao)?;
    Ok(derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        None,
        &[("txaDescricao", texto)],
    )?)
}

fn id_do_aceite<'a>(
    instalacao: &Instalacao,
    localizacao: Option<&'a str>,
    url_post: &str,
    (processo, relacao): (&str, &str),
) -> anyhow::Result<&'a str> {
    let (localizacao, ancora) = localizacao
        .and_then(|local| local.split_once('#'))
        .context(INCERTO)?;
    let consulta = consulta_do_controlador(localizacao, url_post).context(INCERTO)?;
    crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &format!("controlador.php?{consulta}"),
        AcaoDoSei::ComentarioListar,
        processo,
    )
    .context(INCERTO)?;
    let consulta = ConsultaDoControlador::ler(consulta).context(INCERTO)?;
    let mut relacoes = consulta.valores(RELACAO);
    let relacao_confere = relacoes.next() == Some(relacao)
        && relacoes.next().is_none_or(|valor| valor == relacao)
        && relacoes.next().is_none();
    let id = consulta.unico("id_comentario").context(INCERTO)?;
    ensure!(
        consulta.sem_chaves_repetidas_exceto(Some(RELACAO))
            && relacao_confere
            && consulta.acao_de_origem() == Ok(CADASTRAR.como_na_url())
            && consulta.unico("resultado") == Ok("1")
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && ancora.strip_prefix("ID-") == Some(id),
        INCERTO
    );
    Ok(id)
}

fn conferir_comentarios(
    antes: &ComentariosLidos,
    depois: &ComentariosLidos,
    id: &str,
    texto: &str,
) -> anyhow::Result<()> {
    ensure!(
        antes.total_declarado.checked_add(1) == Some(depois.total_declarado)
            && depois
                .itens
                .iter()
                .filter(|item| item.id != id)
                .eq(&antes.itens),
        INCERTO
    );
    conferir_efeito(depois, id, texto).context(INCERTO)
}

fn comentario_novo_sem_atribuicao<'a>(
    antes: &ComentariosLidos,
    depois: &'a ComentariosLidos,
) -> Option<&'a str> {
    if antes.visao != depois.visao
        || antes.total_declarado != antes.itens.len()
        || antes.total_declarado.checked_add(1) != Some(depois.total_declarado)
        || depois.total_declarado != depois.itens.len()
    {
        return None;
    }
    let mut novos = depois
        .itens
        .iter()
        .filter(|item| !antes.itens.iter().any(|anterior| anterior.id == item.id));
    let novo = novos.next()?;
    if novos.next().is_some() {
        return None;
    }
    (depois
        .itens
        .iter()
        .filter(|item| item.id != novo.id)
        .eq(antes.itens.iter()))
    .then_some(novo.id.as_str())
}

enum SituacaoDoPost {
    AntesDoTransporte(anyhow::Error),
    RecusadoPeloSei(anyhow::Error),
    SemAceite(anyhow::Error),
    Aceito(String),
}

/// Só um aceite 302 válido e a releitura com o ID correspondente produzem
/// recibo. Uma leitura após resposta incerta pode relatar observação, nunca
/// atribuí-la ao POST.
fn confirmar_com_releitura(
    situacao: SituacaoDoPost,
    antes: &ComentariosLidos,
    texto: &str,
    releitura: impl FnOnce() -> anyhow::Result<ComentariosLidos>,
) -> anyhow::Result<String> {
    let aceite = match situacao {
        SituacaoDoPost::AntesDoTransporte(erro) => return Err(erro),
        SituacaoDoPost::Aceito(id) => Ok(id),
        SituacaoDoPost::RecusadoPeloSei(erro) | SituacaoDoPost::SemAceite(erro) => Err(erro),
    };
    let depois = match releitura() {
        Ok(depois) => depois,
        Err(falha_da_leitura) => {
            if let Err(falha) = aceite {
                return Err(falha.context(format!(
                    "{INCERTO}; a releitura também falhou: {falha_da_leitura}"
                )));
            }
            return Err(falha_da_leitura.context(INCERTO));
        }
    };
    match aceite {
        Ok(id) => {
            conferir_comentarios(antes, &depois, &id, texto)?;
            Ok(id)
        }
        Err(falha) => {
            if let Some(id) = comentario_novo_sem_atribuicao(antes, &depois) {
                return Err(falha.context(format!("{OBSERVADO_SEM_ACEITE} (id {id})")));
            }
            Err(falha.context(INCERTO))
        }
    }
}

struct PreparacaoDoComentario {
    numero: String,
    id_documento: String,
    id_procedimento: String,
    url_lista: String,
    relacao: String,
    cookie: String,
    cadastro: String,
    html: crate::tela_html::HtmlServido,
    mime: String,
    antes: ComentariosLidos,
}

fn preparar_por_oferta<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &crate::indice_local::IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<Option<PreparacaoDoComentario>> {
    let Some(leitura) = super::reuso::tentar(sessao, pedido, indice, instalacao, rede)
        .map_err(anyhow::Error::new)?
    else {
        return Ok(None);
    };
    let Some(cadastro) = leitura.cadastro else {
        return Ok(None);
    };
    let cookie = sessao.cookie.lido()?.to_string();
    let (html, mime) = match (cadastro.html, cadastro.mime) {
        (Some(html), Some(mime)) => (html, mime),
        _ => obter_tela(rede, &cookie, &cadastro.url)?,
    };
    Ok(Some(PreparacaoDoComentario {
        numero: leitura.numero,
        id_documento: leitura.id_documento,
        id_procedimento: leitura.id_procedimento,
        url_lista: leitura.url_lista,
        relacao: leitura.relacao,
        cookie,
        cadastro: cadastro.url,
        html,
        mime,
        antes: leitura.lista,
    }))
}

fn preparar_pela_arvore<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &crate::indice_local::IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<PreparacaoDoComentario> {
    let aberto = abrir_documento_na_arvore(sessao, pedido, indice, rede)?;
    let processo = aberto.processo.id.as_str();
    let (url_lista, relacao) = link(instalacao, &aberto.html, &aberto.id_documento, processo)?;
    let resposta = rede.get_sem_seguir(&url_lista, &aberto.cookie)?;
    let (cadastro, antes) = if resposta.resposta.status_code == 302 {
        (
            url_do_cadastro(
                instalacao,
                resposta.localizacao.as_deref(),
                &url_lista,
                processo,
                &relacao,
            )?,
            None,
        )
    } else {
        let html = crate::transporte::decodificar_resposta(resposta.resposta)?;
        let antes = ler(instalacao, &html, processo, &relacao)?;
        let href = endereco_do_cadastro(&html)?;
        (
            conferir_url(instalacao, &href, CADASTRAR, processo, &relacao)?,
            Some(antes),
        )
    };
    let (html, mime) = obter_tela(rede, &aberto.cookie, &cadastro)?;
    let antes = match antes {
        Some(lista) => lista,
        None => ler_cadastro_vazio(instalacao, &html, processo, &relacao)?,
    };
    Ok(PreparacaoDoComentario {
        numero: aberto.numero,
        id_documento: aberto.id_documento,
        id_procedimento: aberto.processo.id,
        url_lista,
        relacao,
        cookie: aberto.cookie.to_string(),
        cadastro,
        html,
        mime,
        antes,
    })
}

pub(crate) fn tentar_comentar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::Comentar {
                numero,
                texto,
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
                crate::origem_de_treinamento::Escrita::DocumentoComentar,
                sessao.origem,
            )?;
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
        let preparacao = match preparar_por_oferta(sessao, &pedido, indice, &instalacao, &mut rede)?
        {
            Some(preparacao) => preparacao,
            None => preparar_pela_arvore(sessao, &pedido, indice, &instalacao, &mut rede)?,
        };
        let alvo = (
            preparacao.id_procedimento.as_str(),
            preparacao.relacao.as_str(),
        );
        let tela = TelaServida {
            url: &preparacao.cadastro,
            html: &preparacao.html,
            codificacao: codificacao_da_tela(&preparacao.mime)
                .context("CharsetDoComentarioNaoSuportado")?,
        };
        let post = derivar(&instalacao, &tela, alvo, texto)?;
        let mut id = None;
        if *confirmar {
            let resposta =
                tentar_submissao_via(post, sessao.cookie, |post, cookie| rede.post(post, cookie));
            let resultado = match resposta {
                Ok(RespostaDoEnvio::Redirecionamento(retorno)) => id_do_aceite(
                    &instalacao,
                    retorno.localizacao(),
                    retorno.url_do_envio(),
                    alvo,
                )
                .map_or_else(SituacaoDoPost::SemAceite, |id| {
                    SituacaoDoPost::Aceito(id.to_owned())
                }),
                Ok(RespostaDoEnvio::Html(_)) => {
                    SituacaoDoPost::SemAceite(anyhow::anyhow!("Resposta sem aceite 302"))
                }
                Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
                    SituacaoDoPost::RecusadoPeloSei(
                        crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
                            mensagem,
                        )
                        .into(),
                    )
                }
                Err(FalhaNaTentativa::AposChamarTransporte(erro)) => {
                    SituacaoDoPost::SemAceite(erro.into())
                }
                Err(FalhaNaTentativa::AntesDoTransporte(erro)) => {
                    SituacaoDoPost::AntesDoTransporte(erro.into())
                }
            };
            id = Some(confirmar_com_releitura(
                resultado,
                &preparacao.antes,
                texto,
                || {
                    consultar(
                        &mut rede,
                        &instalacao,
                        alvo,
                        &preparacao.url_lista,
                        &preparacao.cookie,
                    )
                    .map(|consulta| consulta.lista)
                },
            )?);
        }
        if cli.json {
            let mut valor = json!({
                "numero": preparacao.numero, "id_documento": preparacao.id_documento,
                "id_procedimento": preparacao.id_procedimento, "id_comentario": id, "texto": texto,
                "confirmado": *confirmar, "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(id) = id {
            println!(
                "Comentário {id} confirmado no documento {}.",
                preparacao.numero
            );
        } else {
            println!(
                "Prévia de comentário no documento {}: {texto:?}.",
                preparacao.numero
            );
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
#[path = "comentar/tests_confirmacao.rs"]
mod tests_confirmacao;
