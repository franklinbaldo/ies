//! Prévia e inclusão confirmada de Acompanhamento Especial (#254).
//! GET da barra e cadastro, POST único somente com --confirmar,
//! seguido por GET explícito de verificação; nenhum redirect seguido.
use super::reuso::{formulario_do_gerenciador_confere, gerenciador_guardado};
use super::{
    Acompanhamento, ErroAcompanhar, acompanhamentos_da_lista, alvo_para_deixar, conferir_inclusao,
    escolher_grupo, grupos_do_cadastro,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    CampoDeTexto, FalhaNaTentativa, RespostaDoEnvio, SubmissaoDerivada, tentar_submissao_via,
};
use crate::indice_local::{ChaveDoLink, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, leitura};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso, abrir_para_escrever};
use crate::transporte::decodificar_resposta;
use crate::visao_do_controle::EnvioDoControle as _;

pub(crate) struct Pedido<'a> {
    pub(crate) nup: &'a NumeroProcesso,
    pub(crate) unidade: Option<&'a str>,
    pub(crate) grupo: Option<&'a str>,
    pub(crate) observacao: Option<&'a str>,
    pub(crate) alterar: bool,
    pub(crate) id: Option<&'a str>,
    pub(crate) deixar: bool,
    pub(crate) confirmar: bool,
}

#[derive(Debug)]
pub(crate) struct Previa {
    pub(crate) numero: String,
    pub(crate) unidade: String,
    pub(crate) operacao: &'static str,
    pub(crate) grupo: String,
    pub(crate) observacao: String,
    pub(crate) id_de_remocao: Option<String>,
    pub(crate) estado: EstadoDoAcompanhamento,
    pub(crate) requisicoes: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EstadoDoAcompanhamento {
    Previa { ja_estava: bool },
    ConfirmadoSemMudanca,
    Incluido,
    Alterado,
    Removido,
}

impl EstadoDoAcompanhamento {
    pub(crate) fn ja_estava(self) -> bool {
        matches!(
            self,
            Self::Previa { ja_estava: true } | Self::ConfirmadoSemMudanca
        )
    }

    pub(crate) fn confirmado(self) -> bool {
        matches!(
            self,
            Self::ConfirmadoSemMudanca | Self::Incluido | Self::Alterado | Self::Removido
        )
    }

    pub(crate) fn alterado(self) -> bool {
        matches!(self, Self::Incluido | Self::Alterado | Self::Removido)
    }
}

fn url_do_cadastro(
    instalacao: &Instalacao,
    ref_url: &str,
    id: &str,
) -> Result<String, ErroAcompanhar> {
    use crate::arvore_processo::conferir_endereco_relativo;
    conferir_endereco_relativo(instalacao, ref_url, AcaoDoSei::AcompanhamentoCadastrar, id)
        .map_err(ErroAcompanhar::EnderecoDoCadastroRecusado)
}

fn redirecionamento_do_gerenciar(
    instalacao: &Instalacao,
    loc: Option<&str>,
    origem: &str,
    id: &str,
) -> Result<String, ErroAcompanhar> {
    let consulta = loc
        .and_then(|v| crate::formulario_web::consulta_do_controlador(v, origem))
        .ok_or(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado)?;
    url_do_cadastro(instalacao, &format!("controlador.php?{consulta}"), id)
}

/// Apenas `btnAdicionar` da lista pode abrir um cadastro adicional.
fn adicionar_da_lista(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    id: &str,
    unidade_id: Option<&str>,
) -> Result<String, ErroAcompanhar> {
    let dom = crate::tela_html::arvore(html);
    let mut urls = Vec::new();
    for no in dom.elementos("button") {
        let identificador = no.atributo("id");
        if identificador != Some("btnAdicionar") {
            continue;
        }
        let onclick = no
            .atributo("onclick")
            .map(str::to_owned)
            .ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
        let url = onclick
            .strip_prefix("location.href='")
            .and_then(|v| v.strip_suffix("';").or_else(|| v.strip_suffix("'")))
            .ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
        let url = url_do_cadastro(instalacao, url, id)?;
        if unidade_id.is_some_and(|esperada| {
            crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual").ok()
                != Some(esperada)
        }) {
            return Err(ErroAcompanhar::TelaDeAcompanhamentoInesperada);
        }
        urls.push(url);
    }
    match urls.as_slice() {
        [url] => Ok(url.to_owned()),
        _ => Err(ErroAcompanhar::TelaDeAcompanhamentoInesperada),
    }
}

/// O HTML deve ser 200 sem tela de login e sem redirect automático.
fn html_da_tela<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    url: &str,
) -> Result<(crate::tela_html::HtmlServido, String), ErroAcompanhar> {
    let resposta = rede.get_sem_seguir(url, cookie)?;
    if resposta.resposta.status_code == 302 {
        return Err(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado);
    }
    let mime = resposta.resposta.mime.clone();
    let html = decodificar_resposta(resposta.resposta)?;
    Ok((html, mime))
}

fn selecionar_previa(
    numero: &str,
    unidade: &str,
    antes: &[Acompanhamento],
    grupos: Option<&[super::GrupoOferecido]>,
    pedido: &Pedido<'_>,
    requisicoes: u8,
) -> Result<Previa, ErroAcompanhar> {
    if pedido.deixar {
        if pedido.observacao.is_some() {
            return Err(ErroAcompanhar::PedidoDeAcompanhamentoInvalido);
        }
        let alvo = if antes.is_empty()
            || pedido
                .grupo
                .is_some_and(|grupo| !antes.iter().any(|a| a.grupo == grupo))
        {
            None
        } else {
            Some(alvo_para_deixar(antes, pedido.grupo)?)
        };
        return Ok(Previa {
            numero: numero.to_owned(),
            unidade: unidade.to_owned(),
            operacao: "deixar",
            grupo: alvo
                .map_or(pedido.grupo.unwrap_or(super::SEM_GRUPO), |a| {
                    a.grupo.as_str()
                })
                .to_owned(),
            observacao: alvo.map_or("", |a| a.observacao.as_str()).to_owned(),
            id_de_remocao: alvo.map(|a| a.id.clone()),
            estado: EstadoDoAcompanhamento::Previa {
                ja_estava: alvo.is_none(),
            },
            requisicoes,
        });
    }
    let grupos = grupos.ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
    let selecionado = escolher_grupo(grupos, pedido.grupo)?;
    Ok(Previa {
        numero: numero.to_owned(),
        unidade: unidade.to_owned(),
        operacao: "acompanhar",
        grupo: selecionado.nome.clone(),
        observacao: CampoDeTexto::de(pedido.observacao).enviado().to_owned(),
        id_de_remocao: None,
        estado: EstadoDoAcompanhamento::Previa {
            ja_estava: super::conferir_novo_grupo(antes, &selecionado.nome).is_err(),
        },
        requisicoes,
    })
}

/// Fotografia e submissão opcional, sempre derivada da mesma tela.
struct LeituraDoGerenciador {
    antes: Vec<Acompanhamento>,
    url_cadastro: Option<String>,
    exclusao: Option<SubmissaoDerivada>,
    alteracao: Option<(Acompanhamento, String)>,
}

struct EscopoDoGerenciador<'a> {
    instalacao: &'a Instalacao,
    link: &'a str,
    cookie: &'a str,
    id: &'a str,
    unidade: &'a str,
    unidade_id: Option<&'a str>,
}

/// Lê uma única fotografia e prepara exclusão ou alteração só da linha solicitada.
fn ler_estado_gerenciador<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    escopo: &EscopoDoGerenciador<'_>,
    pedido: &Pedido<'_>,
) -> Result<LeituraDoGerenciador, ErroAcompanhar> {
    let res = rede.get_sem_seguir(escopo.link, escopo.cookie)?;
    let mut exclusao = None;
    let mut alteracao = None;
    let (antes, url_cadastro) = if res.resposta.status_code == 302 {
        if pedido.alterar {
            return Err(ErroAcompanhar::NenhumAcompanhamento);
        }
        let url = redirecionamento_do_gerenciar(
            escopo.instalacao,
            res.localizacao.as_deref(),
            escopo.link,
            escopo.id,
        )?;
        if escopo.unidade_id.is_some_and(|esperada| {
            crate::consulta_do_controlador::id_decimal(&url, "infra_unidade_atual").ok()
                != Some(esperada)
        }) {
            return Err(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado);
        }
        (Vec::new(), Some(url))
    } else {
        let mime = res.resposta.mime.clone();
        let html = decodificar_resposta(res.resposta)?;
        if let Some(unidade_id) = escopo.unidade_id
            && !formulario_do_gerenciador_confere(&html, escopo.id, unidade_id)
        {
            return Err(ErroAcompanhar::TelaDeAcompanhamentoInesperada);
        }
        let antes = acompanhamentos_da_lista(&html)?;
        if pedido.deixar && pedido.confirmar {
            let alvo = antes
                .iter()
                .any(|linha| pedido.grupo.is_none_or(|grupo| linha.grupo == grupo));
            if alvo {
                let alvo = alvo_para_deixar(&antes, pedido.grupo)?;
                let destino = super::exclusao::destino_oferecido(
                    escopo.instalacao,
                    &html,
                    escopo.id,
                    &alvo.id,
                )?;
                let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
                    .ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
                let tela = crate::formulario_web::TelaServida {
                    url: escopo.link,
                    html: &html,
                    codificacao,
                };
                exclusao = Some(super::submissao::derivar_exclusao(
                    escopo.instalacao,
                    &tela,
                    escopo.unidade,
                    &alvo.id,
                    &destino,
                )?);
            }
        } else if pedido.alterar {
            let alvo = alteracao::selecionar_alvo(&antes, pedido.id)?.clone();
            let url = alteracao::url_alteracao(
                escopo.instalacao,
                &html,
                escopo.id,
                &alvo.id,
                escopo.unidade_id,
            )?;
            alteracao = Some((alvo, url));
        }
        let url = if pedido.deixar || pedido.alterar {
            None
        } else {
            Some(adicionar_da_lista(
                escopo.instalacao,
                &html,
                escopo.id,
                escopo.unidade_id,
            )?)
        };
        (antes, url)
    };
    Ok(LeituraDoGerenciador {
        antes,
        url_cadastro,
        exclusao,
        alteracao,
    })
}

/// Prévia completa sem escrita, no máximo um GET da lista, mais um do cadastro.
pub(crate) fn previa<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &Pedido<'_>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Previa, ErroAcompanhar> {
    if (pedido.deixar && (pedido.observacao.is_some() || pedido.alterar || pedido.id.is_some()))
        || (pedido.alterar && pedido.grupo.is_none() && pedido.observacao.is_none())
    {
        return Err(ErroAcompanhar::PedidoDeAcompanhamentoInvalido);
    }
    let instalacao =
        Instalacao::interpretar(sessao.origem).ok_or(ErroAcompanhar::OrigemNaoAutorizada)?;
    let mut rede = Contador::novo(envio);
    let guardado = gerenciador_guardado(sessao, pedido, indice, &instalacao);
    let estado_guardado = if let Some(guardado) = &guardado {
        let escopo = EscopoDoGerenciador {
            instalacao: &instalacao,
            link: guardado.link.url(),
            cookie: &guardado.cookie,
            id: &guardado.id,
            unidade: &guardado.unidade,
            unidade_id: Some(&guardado.unidade_id),
        };
        match ler_estado_gerenciador(&mut rede, &escopo, pedido) {
            Ok(estado) => Some(estado),
            Err(ErroAcompanhar::TelaDeAcompanhamentoInesperada) => {
                indice.esquecer_link_lido(
                    &instalacao,
                    ChaveDoLink {
                        geracao_sessao: &crate::sessao_login::geracao_da_sessao(&guardado.cookie),
                        unidade: &guardado.unidade_id,
                        acao: AcaoDoSei::AcompanhamentoGerenciar,
                        alvo: &guardado.id,
                    },
                    guardado.link.url(),
                );
                None
            }
            Err(ErroAcompanhar::Transporte(ref falha))
                if falha
                    .status_http()
                    .is_some_and(|status| matches!(status.status, 404 | 410)) =>
            {
                indice.esquecer_link_lido(
                    &instalacao,
                    ChaveDoLink {
                        geracao_sessao: &crate::sessao_login::geracao_da_sessao(&guardado.cookie),
                        unidade: &guardado.unidade_id,
                        acao: AcaoDoSei::AcompanhamentoGerenciar,
                        alvo: &guardado.id,
                    },
                    guardado.link.url(),
                );
                None
            }
            Err(erro) => return Err(erro),
        }
    } else {
        None
    };
    let (
        id,
        unidade,
        link,
        cookie,
        unidade_id,
        LeituraDoGerenciador {
            antes,
            url_cadastro,
            exclusao,
            alteracao,
        },
    ) = if let (Some(guardado), Some(estado)) = (guardado, estado_guardado) {
        (
            guardado.id,
            guardado.unidade,
            guardado.link.url().to_owned(),
            guardado.cookie,
            Some(guardado.unidade_id),
            estado,
        )
    } else {
        let (aberto, acoes) = abrir_para_escrever(
            sessao,
            &leitura(pedido.nup, pedido.unidade, true),
            indice,
            &mut rede,
        )?;
        let unidade = aberto.unidade.ok_or(ErroAcompanhar::UnidadeNaoPublicada)?;
        let id = aberto.arvore.processo.id;
        let link = acoes.acompanhar?.ok_or(ErroAcompanhar::LinkNaoPublicado)?;
        let cookie = acoes.cookie.to_string();
        let escopo = EscopoDoGerenciador {
            instalacao: &instalacao,
            link: link.as_str(),
            cookie: &cookie,
            id: &id,
            unidade: &unidade,
            unidade_id: None,
        };
        let estado = ler_estado_gerenciador(&mut rede, &escopo, pedido)?;
        (id, unidade, link.as_str().to_owned(), cookie, None, estado)
    };
    if let Some((alvo, url_alterar)) = alteracao {
        let escopo = EscopoDoGerenciador {
            instalacao: &instalacao,
            link: &link,
            cookie: &cookie,
            id: &id,
            unidade: &unidade,
            unidade_id: unidade_id.as_deref(),
        };
        return alteracao::executar(
            &mut rede,
            sessao,
            &escopo,
            &antes,
            &url_alterar,
            &alvo,
            pedido,
        );
    }
    let mut submissao: Option<SubmissaoDerivada> = None;
    let grupos = if pedido.deixar {
        None
    } else {
        let url = url_cadastro.ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
        let (html, mime) = html_da_tela(&mut rede, &cookie, &url)?;
        let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
            .ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
        // A prévia só é considerada válida se a submissão exata também
        // puder ser derivada, sem escrever e sem construir URL artificial.
        let tela = crate::formulario_web::TelaServida {
            url: &url,
            html: &html,
            codificacao,
        };
        let derivada = super::submissao::derivar_inclusao(
            &instalacao,
            &tela,
            &id,
            &unidade,
            pedido.grupo,
            CampoDeTexto::de(pedido.observacao),
        )?;
        if pedido.confirmar {
            submissao = Some(derivada);
        }
        Some(grupos_do_cadastro(&html, &id)?)
    };
    let mut plano = selecionar_previa(
        pedido.nup.as_str(),
        &unidade,
        &antes,
        grupos.as_deref(),
        pedido,
        rede.feitas(),
    )?;
    if !pedido.confirmar {
        return Ok(plano);
    }
    if plano.estado.ja_estava() {
        plano.estado = EstadoDoAcompanhamento::ConfirmadoSemMudanca;
        return Ok(plano);
    }
    if pedido.deixar {
        let submissao = exclusao.ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
        return confirmar_remocao(
            &mut rede,
            sessao,
            &instalacao,
            &id,
            &link,
            &cookie,
            &antes,
            plano,
            submissao,
            unidade_id.as_deref(),
        );
    }
    let submissao = submissao.ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
    let escopo = EscopoDoGerenciador {
        instalacao: &instalacao,
        link: &link,
        cookie: &cookie,
        id: &id,
        unidade: &unidade,
        unidade_id: unidade_id.as_deref(),
    };
    confirmar_inclusao(&mut rede, sessao, &escopo, &antes, plano, submissao)
}

/// Consome uma única submissão e verifica o resultado por leitura nova.
/// Mesmo um erro de transporte no POST pode ter produzido efeito.
fn confirmar_inclusao<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    escopo: &EscopoDoGerenciador<'_>,
    antes: &[Acompanhamento],
    mut plano: Previa,
    submissao: SubmissaoDerivada,
) -> Result<Previa, ErroAcompanhar> {
    match tentar_submissao_via(submissao, sessao.cookie, |formulario, cookie| {
        rede.post(formulario, cookie)
    }) {
        Ok(_) | Err(FalhaNaTentativa::AposChamarTransporte(_)) => {}
        Err(FalhaNaTentativa::AntesDoTransporte(erro)) => {
            return Err(ErroAcompanhar::Formulario(erro));
        }
        Err(FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)) => {
            return Err(ErroAcompanhar::Formulario(
                crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
            ));
        }
    }
    // A resposta do POST não prova efeito; só a lista relida prova.
    let resposta = rede
        .get_sem_seguir(escopo.link, escopo.cookie)
        .map_err(ErroAcompanhar::ReleituraFalhou)?;
    if resposta.resposta.status_code == 302 {
        // Depois de incluir, a lista não pode estar vazia; 302 não comprova a linha.
        return Err(ErroAcompanhar::RedirecionamentoDeAcompanhamentoInesperado);
    }
    let html = decodificar_resposta(resposta.resposta).map_err(ErroAcompanhar::ReleituraFalhou)?;
    if escopo
        .unidade_id
        .is_some_and(|unidade| !formulario_do_gerenciador_confere(&html, escopo.id, unidade))
    {
        return Err(ErroAcompanhar::AcompanhamentoNaoConfirmado);
    }
    let depois = acompanhamentos_da_lista(&html)?;
    conferir_inclusao(antes, &depois, &plano.grupo, &plano.observacao)?;
    // Somente depois da prova exata podemos publicar o ID observado.
    let novo = depois
        .iter()
        .find(|linha| {
            !antes.iter().any(|anterior| anterior.id == linha.id)
                && linha.grupo == plano.grupo
                && linha.observacao == plano.observacao
        })
        .ok_or(ErroAcompanhar::AcompanhamentoNaoConfirmado)?;
    plano.id_de_remocao = Some(novo.id.clone());
    plano.estado = EstadoDoAcompanhamento::Incluido;
    plano.requisicoes = rede.feitas();
    Ok(plano)
}

#[cfg(test)]
#[path = "tests_fluxo.rs"]
mod tests;

#[path = "fluxo/retirada.rs"]
mod retirada;
use retirada::confirmar_remocao;

#[path = "fluxo/alteracao.rs"]
mod alteracao;
