//! Prévia e confirmação de comentário por links servidos e POST único.
//! O 302 isolado não prova efeito; só releitura completa com id e texto.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::conferir_endereco_relativo;
use crate::arvore_processo::endereco::EnderecoRecusado;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::consulta_do_controlador::menciona_acao;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDoProcesso, OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida,
    consulta_do_controlador, derivar_submissao, enviar_submissao_via,
};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_comentar::{FalhaDaConferencia, conferir_efeito};
use crate::processo_comentarios::{
    ErroComentarios, ErroLinkDosComentarios, TelaDosComentarios, ler_tela,
};
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso, abrir_para_escrever,
};
use crate::visao_do_controle::EnvioDoControle as _;

const COMENTAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::ComentarioCadastrar,
    formulario: "frmComentarioCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmCadastrarComentario"),
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaDescricao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::ComentarioNoProcesso,
    },
};

/// `--texto` vazio, só com espaços ou com NUL.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) struct TextoDoComentarioInvalido;

/// `--texto`: o clap recusa o inválido (saída 2) antes da sessão.
pub(crate) fn texto_do_comentario(texto: &str) -> Result<String, TextoDoComentarioInvalido> {
    if texto.trim().is_empty() || texto.contains('\0') {
        Err(TextoDoComentarioInvalido)
    } else {
        Ok(texto.to_owned())
    }
}

/// Um erro por passo, com a causa; nada foi gravado, salvo em `NaoConfirmado`.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroComentar {
    OrigemNaoAutorizada,
    Abertura(#[from] ErroProcessoObter),
    Barra(#[from] ErroLinkDosComentarios),
    LinkDaListaNaoPublicado,
    TelaDaLista(#[source] FalhaDaTela),
    ListaIlegivel(#[source] ErroComentarios),
    ListaForaDaForma,
    /// Zero ou mais de um link `comentario_cadastrar` na lista.
    LinkDoCadastroNaoUnico,
    LinkDoCadastroRecusado(EnderecoRecusado),
    TelaDoCadastro(#[source] FalhaDaTela),
    CadastroIlegivel(#[source] ErroComentarios),
    CadastroForaDaForma,
    CharsetDoCadastroNaoSuportado,
    Formulario(#[source] ErroSubmissaoFormulario),
    EnderecoDoFormularioRecusado,
    EnderecoDoFormularioRecusadoPelaPolitica(EnderecoRecusado),
    /// O POST saiu e a releitura não comprovou o comentário: não repita
    /// `--confirmar` sem conferir a lista.
    NaoConfirmado {
        requisicoes: u8,
        #[source]
        causa: IncertezaDoComentario,
    },
}

/// Por que o POST enviado não foi comprovado.
#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum IncertezaDoComentario {
    Envio(#[source] ErroSubmissaoFormulario),
    RespostaSemRedirecionamento,
    AceiteSemIdentidade,
    Releitura(#[source] FalhaDaTela),
    ListaRelidaIlegivel(#[source] ErroComentarios),
    ListaRelidaForaDaForma,
    Conferencia(#[source] FalhaDaConferencia),
}

pub(crate) struct Previa {
    pub(crate) numero: String,
    pub(crate) id_procedimento: String,
    pub(crate) texto: String,
    pub(crate) requisicoes: u8,
    pub(crate) confirmado: bool,
}

/// Verdadeiro se a URL é a ação `comentario_cadastrar` (campo exato da consulta).
fn e_link_do_cadastro(url: &str) -> bool {
    menciona_acao(url, AcaoDoSei::ComentarioCadastrar)
}

/// O `onclick` que o SEI publica no botão Novo: exatamente `location.href='<url>'`.
fn url_do_botao_de_cadastro(onclick: &str) -> Option<&str> {
    let url = onclick
        .strip_prefix("location.href='")?
        .strip_suffix('\'')?;
    e_link_do_cadastro(url).then_some(url)
}

/// Encontra exatamente um link de Novo Comentário publicado no HTML da lista,
/// seja `<a href>` seja `<button onclick="location.href='…'">`.
/// A URL é conferida pela política canônica do controlador e pela identidade.
pub(crate) fn endereco_do_cadastro(
    html: &crate::tela_html::HtmlServido,
) -> Result<String, ErroComentar> {
    let dom = crate::tela_html::arvore(html);
    let mut links = Vec::new();
    for no in dom.elementos("a") {
        let href = no.atributo("href");
        if let Some(href) = href {
            let href = href.to_owned();
            if e_link_do_cadastro(&href) {
                links.push(href);
            }
        }
    }
    for no in dom.elementos("button") {
        let onclick = no.atributo("onclick");
        if let Some(onclick) = onclick {
            let onclick = onclick.to_owned();
            if let Some(url) = url_do_botao_de_cadastro(&onclick) {
                links.push(url.to_owned());
            }
        }
    }
    let [unico] = links.as_slice() else {
        return Err(ErroComentar::LinkDoCadastroNaoUnico);
    };
    Ok(unico.to_owned())
}

struct ContextoDaLista {
    id: String,
    unidade: Option<String>,
    cookie: String,
    link_lista: String,
    url_cadastro: String,
    cadastro: Option<(crate::tela_html::HtmlServido, String)>,
}

fn unidade_publicada(html: &crate::tela_html::HtmlServido) -> Result<Option<String>, ErroComentar> {
    crate::controle_contexto::unidade_html(&crate::tela_html::arvore(html))
        .map_err(|_| ErroComentar::CadastroForaDaForma)
}

fn obter_lista_guardada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<Option<ContextoDaLista>, ErroComentar> {
    let Some(link) =
        crate::processo_comentarios_web::link_guardado(sessao, nup, unidade, indice, instalacao)
            .map_err(|falha| ErroComentar::TelaDaLista(FalhaDaTela::Transporte(falha)))?
    else {
        return Ok(None);
    };
    let resposta = match rede.get_sem_seguir(&link.url, &link.cookie) {
        Ok(resposta) => resposta,
        Err(crate::transporte::FalhaTransporte::Status(status))
            if matches!(status.status, 404 | 410) =>
        {
            crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
            return Ok(None);
        }
        Err(falha) => return Err(ErroComentar::TelaDaLista(FalhaDaTela::Transporte(falha))),
    };
    if resposta.resposta.status_code == 302 {
        if resposta.localizacao.as_deref().is_some_and(|location| {
            crate::sessao_login::entrada_do_login::aponta_para_o_login(
                instalacao, &link.url, location,
            )
        }) {
            return Err(ErroComentar::TelaDaLista(FalhaDaTela::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            )));
        }
        let url_cadastro = match crate::processo_comentarios_web::endereco_do_cadastro_vazio(
            instalacao,
            resposta.localizacao.as_deref(),
            &link.url,
            &link.id,
            Some(&link.unidade),
        ) {
            Ok(url) => url,
            Err(_) => {
                crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
                return Ok(None);
            }
        };
        let cadastro =
            obter_tela(rede, &link.cookie, &url_cadastro).map_err(ErroComentar::TelaDoCadastro)?;
        if !crate::processo_comentarios_web::formulario_confirma_escopo(
            instalacao,
            &cadastro.0,
            "frmComentarioCadastro",
            AcaoDoSei::ComentarioCadastrar,
            &link.id,
            &link.unidade,
        ) {
            crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
            return Ok(None);
        }
        if !matches!(
            ler_tela(&cadastro.0).map_err(ErroComentar::CadastroIlegivel)?,
            TelaDosComentarios::CadastroSemComentarios
        ) {
            return Err(ErroComentar::CadastroForaDaForma);
        }
        return Ok(Some(ContextoDaLista {
            id: link.id,
            unidade: unidade_publicada(&cadastro.0)?,
            cookie: link.cookie,
            link_lista: link.url,
            url_cadastro,
            cadastro: Some(cadastro),
        }));
    }
    let html = match crate::transporte::decodificar_resposta(resposta.resposta) {
        Ok(html) => html,
        Err(crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle) => {
            return Err(ErroComentar::TelaDaLista(FalhaDaTela::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            )));
        }
        Err(falha) => return Err(ErroComentar::TelaDaLista(FalhaDaTela::Transporte(falha))),
    };
    if !crate::processo_comentarios_web::formulario_confirma_escopo(
        instalacao,
        &html,
        "frmComentarioLista",
        AcaoDoSei::ComentarioListar,
        &link.id,
        &link.unidade,
    ) {
        crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
        return Ok(None);
    }
    let TelaDosComentarios::Lista(lista) = ler_tela(&html).map_err(ErroComentar::ListaIlegivel)?
    else {
        return Err(ErroComentar::ListaForaDaForma);
    };
    if lista.visao != crate::processo_comentarios::VisaoDosComentarios::Processo {
        crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
        return Ok(None);
    }
    let url_cadastro = match link_do_cadastro(instalacao, &html, &link.id) {
        Ok(url) => url,
        Err(_) => {
            crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
            return Ok(None);
        }
    };
    let cadastro =
        obter_tela(rede, &link.cookie, &url_cadastro).map_err(ErroComentar::TelaDoCadastro)?;
    if !crate::processo_comentarios_web::formulario_confirma_escopo(
        instalacao,
        &cadastro.0,
        "frmComentarioCadastro",
        AcaoDoSei::ComentarioCadastrar,
        &link.id,
        &link.unidade,
    ) {
        crate::processo_comentarios_web::esquecer_link_guardado(indice, instalacao, &link);
        return Ok(None);
    }
    if !matches!(
        ler_tela(&cadastro.0).map_err(ErroComentar::CadastroIlegivel)?,
        TelaDosComentarios::CadastroSemComentarios
    ) {
        return Err(ErroComentar::CadastroForaDaForma);
    }
    Ok(Some(ContextoDaLista {
        id: link.id,
        unidade: unidade_publicada(&cadastro.0)?,
        cookie: link.cookie,
        link_lista: link.url,
        url_cadastro,
        cadastro: Some(cadastro),
    }))
}

fn link_do_cadastro(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    id: &str,
) -> Result<String, ErroComentar> {
    let href = endereco_do_cadastro(html)?;
    conferir_endereco_relativo(instalacao, &href, AcaoDoSei::ComentarioCadastrar, id)
        .map_err(ErroComentar::LinkDoCadastroRecusado)
}

/// Confere a identidade do aceite sem seguir o redirecionamento.
pub(crate) fn id_do_aceite<'a>(
    local: &'a str,
    url_post: &str,
    id_processo: &str,
) -> Option<&'a str> {
    let Ok(consulta) = ConsultaDoControlador::ler(consulta_do_controlador(local, url_post)?) else {
        return None;
    };
    // `id_procedimento` é opcional, mas repetido nunca casa.
    let processo_confere = match consulta
        .valores("id_procedimento")
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => true,
        [processo] => *processo == id_processo,
        _ => false,
    };
    let Ok(id) = consulta.unico("id_comentario") else {
        return None;
    };
    (consulta.acao() == Ok(AcaoDoSei::ComentarioListar.como_na_url()) && processo_confere)
        .then_some(id)
        .filter(|valor| !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit()))
}

/// Uma tentativa de POST e uma releitura da lista; jamais reenvia a escrita.
fn confirmar<V: EnvioDoProcesso>(
    submissao: crate::formulario_web::SubmissaoDerivada,
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    cookie: &str,
    link_lista: &str,
    id_processo: &str,
    texto: &str,
) -> Result<(), ErroComentar> {
    let mut enviou = false;
    let retorno = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
        enviou = true;
        rede.post(post, cookie)
    });
    let incerto = |rede: &Contador<'_, V>, causa| ErroComentar::NaoConfirmado {
        requisicoes: rede.feitas(),
        causa,
    };
    let retorno = match retorno {
        Ok(retorno) => retorno,
        Err(erro) if enviou => return Err(incerto(rede, IncertezaDoComentario::Envio(erro))),
        Err(erro) => return Err(ErroComentar::Formulario(erro)),
    };
    let RespostaDoEnvio::Redirecionamento(redir) = retorno else {
        return Err(incerto(
            rede,
            IncertezaDoComentario::RespostaSemRedirecionamento,
        ));
    };
    let Some(id_aceito) = redir
        .localizacao()
        .and_then(|local| id_do_aceite(local, redir.url_do_envio(), id_processo))
    else {
        return Err(incerto(rede, IncertezaDoComentario::AceiteSemIdentidade));
    };
    let html = match obter_tela(rede, cookie, link_lista) {
        Ok((html, _)) => html,
        Err(falha) => return Err(incerto(rede, IncertezaDoComentario::Releitura(falha))),
    };
    let relidos = match ler_tela(&html) {
        Ok(TelaDosComentarios::Lista(relidos)) => relidos,
        Ok(_) => return Err(incerto(rede, IncertezaDoComentario::ListaRelidaForaDaForma)),
        Err(erro) => {
            return Err(incerto(
                rede,
                IncertezaDoComentario::ListaRelidaIlegivel(erro),
            ));
        }
    };
    conferir_efeito(&relidos, id_aceito, texto)
        .map_err(|f| incerto(rede, IncertezaDoComentario::Conferencia(f)))
}

/// Abre o formulário publicado pela lista do processo; grava só se confirmado.
///
/// # Errors
/// Recusa barra, lista, link ou formulário não comprovado.
pub(crate) fn prever<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    texto: &str,
    confirmar_escrita: bool,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroComentar> {
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroComentar::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let contexto = match obter_lista_guardada(sessao, nup, unidade, indice, &instalacao, &mut rede)?
    {
        Some(contexto) => contexto,
        None => {
            let (aberto, acoes) =
                abrir_para_escrever(sessao, &leitura(nup, unidade, false), indice, &mut rede)?;
            let link = acoes
                .comentarios?
                .ok_or(ErroComentar::LinkDaListaNaoPublicado)?;
            let id = &aberto.arvore.processo.id;
            let cookie = acoes.cookie.clone();
            let resposta_lista = rede
                .get_sem_seguir(link.as_str(), &cookie)
                .map_err(|t| ErroComentar::TelaDaLista(FalhaDaTela::Transporte(t)))?;
            let url_cadastro = if resposta_lista.resposta.status_code == 302 {
                let consulta = resposta_lista
                    .localizacao
                    .as_deref()
                    .and_then(|loc| consulta_do_controlador(loc, link.as_str()))
                    .ok_or(ErroComentar::TelaDaLista(FalhaDaTela::Redirecionada))?;
                conferir_endereco_relativo(
                    &instalacao,
                    &format!("controlador.php?{consulta}"),
                    AcaoDoSei::ComentarioCadastrar,
                    id,
                )
                .map_err(ErroComentar::LinkDoCadastroRecusado)?
            } else {
                let html = match crate::transporte::decodificar_resposta(resposta_lista.resposta) {
                    Ok(html) => html,
                    Err(crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle) => {
                        return Err(ErroComentar::TelaDaLista(FalhaDaTela::SessaoEncerrada(
                            crate::erro_publico::SessaoEncerrada,
                        )));
                    }
                    Err(falha) => {
                        return Err(ErroComentar::TelaDaLista(FalhaDaTela::Transporte(falha)));
                    }
                };
                let TelaDosComentarios::Lista(_) =
                    ler_tela(&html).map_err(ErroComentar::ListaIlegivel)?
                else {
                    return Err(ErroComentar::ListaForaDaForma);
                };
                link_do_cadastro(&instalacao, &html, id)?
            };
            ContextoDaLista {
                id: id.to_owned(),
                unidade: aberto.unidade,
                cookie: cookie.to_string(),
                link_lista: link.as_str().to_owned(),
                url_cadastro,
                cadastro: None,
            }
        }
    };
    let id = contexto.id.as_str();
    let (cadastro, mime) = match contexto.cadastro {
        Some(cadastro) => cadastro,
        None => obter_tela(&mut rede, &contexto.cookie, &contexto.url_cadastro)
            .map_err(ErroComentar::TelaDoCadastro)?,
    };
    let TelaDosComentarios::CadastroSemComentarios =
        ler_tela(&cadastro).map_err(ErroComentar::CadastroIlegivel)?
    else {
        return Err(ErroComentar::CadastroForaDaForma);
    };
    let unidade = contexto.unidade.as_deref();
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
        .ok_or(ErroComentar::CharsetDoCadastroNaoSuportado)?;
    let tela = TelaServida {
        url: &contexto.url_cadastro,
        html: &cadastro,
        codificacao,
    };
    // Pré-derivação segura do POST, nunca enviada: método, identidade,
    // action assinada e controles precisam estar comprovados.
    let submissao = derivar_submissao(
        &COMENTAR,
        &instalacao,
        &tela,
        unidade,
        &[("txaDescricao", texto)],
    )
    .map_err(ErroComentar::Formulario)?;
    let endereco = submissao
        .url()
        .strip_prefix(&format!("{}/", instalacao.url_base()))
        .ok_or(ErroComentar::EnderecoDoFormularioRecusado)?;
    conferir_endereco_relativo(&instalacao, endereco, AcaoDoSei::ComentarioCadastrar, id)
        .map_err(ErroComentar::EnderecoDoFormularioRecusadoPelaPolitica)?;
    if confirmar_escrita {
        confirmar(
            submissao,
            sessao,
            &mut rede,
            &contexto.cookie,
            &contexto.link_lista,
            id,
            texto,
        )?;
    }
    Ok(Previa {
        numero: nup.as_str().to_owned(),
        id_procedimento: id.to_owned(),
        texto: texto.to_owned(),
        requisicoes: rede.feitas(),
        confirmado: confirmar_escrita,
    })
}

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod tests;
