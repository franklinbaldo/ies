//! Leitura somente GET da lista de comentários com identidade do processo.
//! A fonte da URL é a barra da árvore validada, nunca um endereço sintetizado.
use crate::indice_local::IndiceLocal;
use crate::processo::NumeroProcesso;
use crate::processo_comentarios::{
    ComentarioLido, ErroComentarios, ErroLinkDosComentarios, TelaDosComentarios,
    VisaoDosComentarios,
};
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, ErroProcessoObter, SessaoDoProcesso,
    abrir_para_escrever_com_controle_do_relogin,
};
use crate::transporte::FalhaTransporte;

pub(crate) struct Resultado {
    pub(crate) numero: String,
    pub(crate) id_procedimento: String,
    pub(crate) visao: VisaoDosComentarios,
    pub(crate) itens: Vec<ComentarioLido>,
    pub(crate) total_declarado: usize,
    pub(crate) requisicoes: u8,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroProcessoComentarios {
    Abertura(#[from] ErroProcessoObter),
    Barra(#[from] ErroLinkDosComentarios),
    Transporte(#[from] FalhaTransporte),
    Leitura(#[from] ErroComentarios),
    ComentariosNaoOferecidos,
    RedirecionamentoNaoComprovado,
    SessaoEncerrada(#[source] crate::erro_publico::SessaoEncerrada),
}

impl ErroProcessoComentarios {
    pub(crate) fn sessao_encerrada(&self) -> bool {
        match self {
            Self::Abertura(erro) => erro.sessao_encerrada(),
            Self::Transporte(erro) => erro.sessao_encerrada(),
            Self::SessaoEncerrada(_) => true,
            Self::Barra(_)
            | Self::Leitura(_)
            | Self::ComentariosNaoOferecidos
            | Self::RedirecionamentoNaoComprovado => false,
        }
    }
}

pub(crate) fn endereco_do_cadastro_vazio(
    instalacao: &crate::instalacao::Instalacao,
    localizacao: Option<&str>,
    lista: &str,
    id: &str,
    unidade: Option<&str>,
) -> Result<String, ErroProcessoComentarios> {
    let consulta = localizacao
        .and_then(|loc| crate::formulario_web::consulta_do_controlador(loc, lista))
        .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    let url = crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &format!("controlador.php?{consulta}"),
        crate::acao_do_sei::AcaoDoSei::ComentarioCadastrar,
        id,
    )
    .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    if let Some(unidade) = unidade {
        conferir_unidade_da_consulta(&format!("controlador.php?{consulta}"), unidade)?;
    }
    Ok(url)
}

fn conferir_unidade_da_consulta(url: &str, unidade: &str) -> Result<(), ErroProcessoComentarios> {
    let consulta = url
        .split_once('?')
        .map(|(_, consulta)| consulta)
        .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    let consulta = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta)
        .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    if consulta.unico("infra_unidade_atual").ok() != Some(unidade)
        || unidade.is_empty()
        || !unidade.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
    }
    Ok(())
}

fn acao_do_formulario(html: &crate::tela_html::HtmlServido, formulario: &str) -> Option<String> {
    let dom = crate::tela_html::arvore(html);
    let forms = dom.com_id(formulario).collect::<Vec<_>>();
    let [form] = forms.as_slice() else {
        return None;
    };
    (form.nome() == "form")
        .then(|| form.atributo("action").map(str::to_owned))
        .flatten()
}

pub(crate) fn formulario_confirma_escopo(
    instalacao: &crate::instalacao::Instalacao,
    html: &crate::tela_html::HtmlServido,
    formulario: &str,
    acao: crate::acao_do_sei::AcaoDoSei,
    id: &str,
    unidade: &str,
) -> bool {
    let Some(action) = acao_do_formulario(html, formulario) else {
        return false;
    };
    crate::arvore_processo::conferir_endereco_relativo(instalacao, &action, acao, id).is_ok()
        && conferir_unidade_da_consulta(&action, unidade).is_ok()
}

/// Uma oferta literal de `comentario_listar`, já conferida contra a sessão,
/// unidade numérica, instalação e identidade NUP→processo do índice.
/// Não imprime URL, cookie nem hash em `Debug`.
pub(crate) struct LinkDaListaGuardado {
    pub(crate) id: String,
    pub(crate) unidade: String,
    pub(crate) url: String,
    pub(crate) cookie: String,
    geracao: String,
}

pub(crate) fn link_guardado(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    instalacao: &crate::instalacao::Instalacao,
) -> Result<Option<LinkDaListaGuardado>, FalhaTransporte> {
    if unidade.is_some() {
        return Ok(None);
    }
    let Ok(unidade_id) = crate::indice_local::unidade_dos_links(sessao.url_do_controle) else {
        return Ok(None);
    };
    let cookie = sessao.cookie.lido()?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let Some(id) = indice.id_por_nup(instalacao, nup.as_str()) else {
        return Ok(None);
    };
    let chave = crate::indice_local::ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: &unidade_id,
        acao: crate::acao_do_sei::AcaoDoSei::ComentarioListar,
        alvo: &id,
    };
    let Some(oferta) = indice.link(instalacao, chave) else {
        return Ok(None);
    };
    let url = oferta.url().to_owned();
    let prefixo = format!("{}/", instalacao.url_base());
    if url
        .strip_prefix(&prefixo)
        .and_then(|relativo| {
            crate::arvore_processo::conferir_endereco_relativo(
                instalacao,
                relativo,
                crate::acao_do_sei::AcaoDoSei::ComentarioListar,
                &id,
            )
            .ok()
        })
        .is_none()
        || conferir_unidade_da_consulta(&url, &unidade_id).is_err()
    {
        indice.esquecer_link_lido(instalacao, chave, &url);
        return Ok(None);
    }
    Ok(Some(LinkDaListaGuardado {
        id,
        unidade: unidade_id,
        url,
        cookie: cookie.to_string(),
        geracao,
    }))
}

pub(crate) fn esquecer_link_guardado(
    indice: &IndiceLocal,
    instalacao: &crate::instalacao::Instalacao,
    link: &LinkDaListaGuardado,
) {
    indice.esquecer_link_lido(
        instalacao,
        crate::indice_local::ChaveDoLink {
            geracao_sessao: &link.geracao,
            unidade: &link.unidade,
            acao: crate::acao_do_sei::AcaoDoSei::ComentarioListar,
            alvo: &link.id,
        },
        &link.url,
    );
}

fn tentar_link_direto<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    instalacao: &crate::instalacao::Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<Option<Resultado>, ErroProcessoComentarios> {
    let Some(link) = link_guardado(sessao, nup, unidade, indice, instalacao)? else {
        return Ok(None);
    };
    let url = link.url.as_str();
    let resposta = match rede.get_sem_seguir(url, &link.cookie) {
        Ok(resposta) => resposta,
        Err(FalhaTransporte::Status(status)) if matches!(status.status, 404 | 410) => {
            esquecer_link_guardado(indice, instalacao, &link);
            return Ok(None);
        }
        Err(falha) => return Err(falha.into()),
    };
    if resposta.resposta.status_code == 302 {
        if resposta.localizacao.as_deref().is_some_and(|location| {
            crate::sessao_login::entrada_do_login::aponta_para_o_login(instalacao, url, location)
        }) {
            return Err(ErroProcessoComentarios::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        let cadastro_url = match endereco_do_cadastro_vazio(
            instalacao,
            resposta.localizacao.as_deref(),
            url,
            &link.id,
            Some(&link.unidade),
        ) {
            Ok(url) => url,
            Err(_) => {
                esquecer_link_guardado(indice, instalacao, &link);
                return Ok(None);
            }
        };
        let (cadastro, _) =
            obter_tela(rede, &link.cookie, &cadastro_url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => ErroProcessoComentarios::Transporte(erro),
                FalhaDaTela::Redirecionada => {
                    ErroProcessoComentarios::RedirecionamentoNaoComprovado
                }
                FalhaDaTela::SessaoEncerrada(erro) => {
                    ErroProcessoComentarios::SessaoEncerrada(erro)
                }
            })?;
        if !formulario_confirma_escopo(
            instalacao,
            &cadastro,
            "frmComentarioCadastro",
            crate::acao_do_sei::AcaoDoSei::ComentarioCadastrar,
            &link.id,
            &link.unidade,
        ) {
            esquecer_link_guardado(indice, instalacao, &link);
            return Ok(None);
        }
        if !matches!(
            crate::processo_comentarios::ler_tela(&cadastro)?,
            TelaDosComentarios::CadastroSemComentarios
        ) {
            return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
        }
        return Ok(Some(Resultado {
            numero: nup.as_str().to_owned(),
            id_procedimento: link.id,
            visao: VisaoDosComentarios::Processo,
            itens: Vec::new(),
            total_declarado: 0,
            requisicoes: rede.feitas(),
        }));
    }
    let html = match crate::transporte::decodificar_resposta(resposta.resposta) {
        Ok(html) => html,
        Err(FalhaTransporte::PaginaDeLoginRecebidaNoControle) => {
            return Err(ErroProcessoComentarios::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        Err(falha) => return Err(falha.into()),
    };
    if !formulario_confirma_escopo(
        instalacao,
        &html,
        "frmComentarioLista",
        crate::acao_do_sei::AcaoDoSei::ComentarioListar,
        &link.id,
        &link.unidade,
    ) {
        esquecer_link_guardado(indice, instalacao, &link);
        return Ok(None);
    }
    let TelaDosComentarios::Lista(lista) = crate::processo_comentarios::ler_tela(&html)? else {
        return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
    };
    Ok(Some(Resultado {
        numero: nup.as_str().to_owned(),
        id_procedimento: link.id,
        visao: lista.visao,
        itens: lista.itens,
        total_declarado: lista.total_declarado,
        requisicoes: rede.feitas(),
    }))
}

/// Exige uma lista completa, sem supor lista vazia quando a URL está ausente.
///
/// # Errors
/// Recusa link não publicado, resposta diferente da lista completa e falhas da fonte.
pub(crate) fn ler<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
) -> Result<Resultado, ErroProcessoComentarios> {
    ler_com_controle_do_relogin(sessao, nup, unidade, indice, envio, None)
}

pub(crate) fn ler_com_controle_do_relogin<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    envio: &mut V,
    controle: Option<crate::transporte::envio_post::TelaDoControle>,
) -> Result<Resultado, ErroProcessoComentarios> {
    let instalacao = crate::instalacao::Instalacao::interpretar(sessao.origem).ok_or(
        ErroProcessoComentarios::Transporte(FalhaTransporte::OrigemNaoAutorizada),
    )?;
    let mut rede = Contador::novo(envio);
    if let Some(resultado) =
        tentar_link_direto(sessao, nup, unidade, indice, &instalacao, &mut rede)?
    {
        return Ok(resultado);
    }
    let (aberto, acoes) = abrir_para_escrever_com_controle_do_relogin(
        sessao,
        &leitura(nup, unidade, false),
        indice,
        &mut rede,
        controle,
    )?;
    let endereco = acoes
        .comentarios
        .as_ref()
        .map_err(|erro| ErroProcessoComentarios::Barra(erro.clone()))?
        .as_ref()
        .ok_or(ErroProcessoComentarios::ComentariosNaoOferecidos)?;
    let cookie = acoes.cookie.clone();
    let id = aberto.arvore.processo.id;
    let unidade_id = crate::indice_local::unidade_dos_links(sessao.url_do_controle).ok();
    if let (Some(unidade_id), Ok(Some(oferta))) = (&unidade_id, &acoes.comentarios) {
        let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
        indice.guardar_link(
            &instalacao,
            crate::indice_local::ChaveDoLink {
                geracao_sessao: &geracao,
                unidade: unidade_id,
                acao: crate::acao_do_sei::AcaoDoSei::ComentarioListar,
                alvo: &id,
            },
            oferta.as_str(),
        );
    }
    let resposta = rede.get_sem_seguir(endereco.as_str(), &cookie)?;
    if resposta.resposta.status_code == 302 {
        if resposta.localizacao.as_deref().is_some_and(|location| {
            crate::sessao_login::entrada_do_login::aponta_para_o_login(
                &instalacao,
                endereco.as_str(),
                location,
            )
        }) {
            return Err(ErroProcessoComentarios::SessaoEncerrada(
                crate::erro_publico::SessaoEncerrada,
            ));
        }
        let cadastro_url = endereco_do_cadastro_vazio(
            &instalacao,
            resposta.localizacao.as_deref(),
            endereco.as_str(),
            &id,
            unidade_id.as_deref(),
        )?;
        let (cadastro, _) =
            obter_tela(&mut rede, &cookie, &cadastro_url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => ErroProcessoComentarios::Transporte(erro),
                FalhaDaTela::Redirecionada => {
                    ErroProcessoComentarios::RedirecionamentoNaoComprovado
                }
                FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada) => {
                    ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
                }
            })?;
        let TelaDosComentarios::CadastroSemComentarios =
            crate::processo_comentarios::ler_tela(&cadastro)?
        else {
            return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
        };
        return Ok(Resultado {
            numero: nup.as_str().to_owned(),
            id_procedimento: id,
            visao: VisaoDosComentarios::Processo,
            itens: Vec::new(),
            total_declarado: 0,
            requisicoes: rede.feitas(),
        });
    }
    let html = crate::transporte::decodificar_resposta(resposta.resposta).map_err(|falha| {
        if matches!(falha, FalhaTransporte::PaginaDeLoginRecebidaNoControle) {
            ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        } else {
            ErroProcessoComentarios::Transporte(falha)
        }
    })?;
    let TelaDosComentarios::Lista(lista) = crate::processo_comentarios::ler_tela(&html)? else {
        return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
    };
    Ok(Resultado {
        numero: nup.as_str().to_owned(),
        id_procedimento: id,
        visao: lista.visao,
        itens: lista.itens,
        total_declarado: lista.total_declarado,
        requisicoes: rede.feitas(),
    })
}

#[cfg(test)]
mod tests {
    use super::{ErroProcessoComentarios, endereco_do_cadastro_vazio};
    use crate::instalacao::Instalacao;

    #[test]
    fn somente_falhas_tipadas_de_sessao_disparam_relogin() {
        assert!(
            ErroProcessoComentarios::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
                .sessao_encerrada()
        );
        assert!(
            ErroProcessoComentarios::Transporte(
                crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle
            )
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(
                crate::transporte::FalhaTransporte::BloqueioDeSegurancaDaInstalacao(
                    crate::transporte::StatusHttpRecusado::sem_mensagem(403)
                )
            )
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(crate::transporte::FalhaTransporte::Status(
                crate::transporte::StatusHttpRecusado::sem_mensagem(403)
            ))
            .sessao_encerrada()
        );
        assert!(
            !ErroProcessoComentarios::Transporte(crate::transporte::FalhaTransporte::Status(
                crate::transporte::StatusHttpRecusado::sem_mensagem(401)
            ))
            .sessao_encerrada()
        );
    }

    #[test]
    fn cadastro_vazio_exige_mesma_origem_acao_e_identidade() {
        let origem = "https://sei.test/sei";
        let instalacao = Instalacao::interpretar(origem).unwrap();
        let lista = format!(
            "{origem}/controlador.php?acao=comentario_listar&id_procedimento=10&infra_unidade_atual=110000001"
        );
        let hash = "a".repeat(64);
        let valido = format!(
            "controlador.php?acao=comentario_cadastrar&id_procedimento=10&infra_unidade_atual=110000001&infra_hash={hash}"
        );
        assert_eq!(
            endereco_do_cadastro_vazio(
                &instalacao,
                Some(&valido),
                &lista,
                "10",
                Some("110000001"),
            )
                .unwrap(),
            format!("{origem}/{valido}")
        );
        let lista_sem_unidade =
            format!("{origem}/controlador.php?acao=comentario_listar&id_procedimento=10");
        let cadastro_sem_unidade = format!(
            "controlador.php?acao=comentario_cadastrar&id_procedimento=10&infra_hash={hash}"
        );
        assert_eq!(
            endereco_do_cadastro_vazio(
                &instalacao,
                Some(&cadastro_sem_unidade),
                &lista_sem_unidade,
                "10",
                None,
            )
            .unwrap(),
            format!("{origem}/{cadastro_sem_unidade}")
        );
        for invalido in [
            format!("https://outro.test/sei/{valido}"),
            valido.replace("comentario_cadastrar", "comentario_listar"),
            valido.replace("id_procedimento=10", "id_procedimento=11"),
        ] {
            assert!(
                endereco_do_cadastro_vazio(
                    &instalacao,
                    Some(&invalido),
                    &lista,
                    "10",
                    Some("110000001"),
                )
                .is_err()
            );
        }
        assert!(
            endereco_do_cadastro_vazio(&instalacao, None, &lista, "10", Some("110000001")).is_err()
        );
        assert!(
            endereco_do_cadastro_vazio(
                &instalacao,
                Some(&valido),
                &lista,
                "10",
                Some("110000002"),
            )
            .is_err()
        );
    }

    #[test]
    fn formulario_de_lista_exige_id_e_unidade_numerica_iguais() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let html = crate::tela_html::HtmlServido::de_teste(&format!(
            "<form id='frmComentarioLista' action='controlador.php?acao=comentario_listar&id_procedimento=10&infra_unidade_atual=110000001&infra_hash={}'></form>",
            "a".repeat(64)
        ));
        assert!(super::formulario_confirma_escopo(
            &instalacao,
            &html,
            "frmComentarioLista",
            crate::acao_do_sei::AcaoDoSei::ComentarioListar,
            "10",
            "110000001",
        ));
        assert!(!super::formulario_confirma_escopo(
            &instalacao,
            &html,
            "frmComentarioLista",
            crate::acao_do_sei::AcaoDoSei::ComentarioListar,
            "11",
            "110000001",
        ));
        assert!(!super::formulario_confirma_escopo(
            &instalacao,
            &html,
            "frmComentarioLista",
            crate::acao_do_sei::AcaoDoSei::ComentarioListar,
            "10",
            "110000002",
        ));
    }
}
