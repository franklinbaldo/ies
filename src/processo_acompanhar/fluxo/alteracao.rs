//! Alteração de Acompanhamento Especial existente (`acompanhamento_alterar`).
use super::*;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::{id_decimal, menciona_acao};
use crate::tela_html::arvore;

pub(super) fn selecionar_alvo<'a>(
    antes: &'a [Acompanhamento],
    id: Option<&str>,
) -> Result<&'a Acompanhamento, ErroAcompanhar> {
    if let Some(id_alvo) = id {
        return antes
            .iter()
            .find(|a| a.id == id_alvo)
            .ok_or(ErroAcompanhar::NenhumAcompanhamento);
    }
    match antes {
        [] => Err(ErroAcompanhar::NenhumAcompanhamento),
        [unico] => Ok(unico),
        _ => Err(ErroAcompanhar::EscolhaDeAcompanhamentoAmbigua),
    }
}

pub(super) fn url_alteracao(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    id_procedimento: &str,
    id_acompanhamento: &str,
    unidade_id: Option<&str>,
) -> Result<String, ErroAcompanhar> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmGerenciarAcompanhamento")
        .map_err(ErroAcompanhar::Formulario)?;
    let mut urls = Vec::new();
    for a in form.elementos("a") {
        let Some(href) = a.atributo("href") else {
            continue;
        };
        if !menciona_acao(href, AcaoDoSei::AcompanhamentoAlterar) {
            continue;
        }
        let Ok(url) = conferir_endereco_relativo_por(
            instalacao,
            href,
            AcaoDoSei::AcompanhamentoAlterar,
            "id_acompanhamento",
            id_acompanhamento,
        ) else {
            continue;
        };
        if id_decimal(&url, "id_procedimento").ok() != Some(id_procedimento) {
            continue;
        }
        if unidade_id.is_some_and(|u| id_decimal(&url, "infra_unidade_atual").ok() != Some(u)) {
            return Err(ErroAcompanhar::TelaDeAcompanhamentoInesperada);
        }
        urls.push(url);
    }
    match urls.as_slice() {
        [url] => Ok(url.clone()),
        _ => Err(ErroAcompanhar::AlteracaoNaoOferecida),
    }
}

pub(super) fn executar<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    sessao: &SessaoDoProcesso<'_>,
    escopo: &EscopoDoGerenciador<'_>,
    antes: &[Acompanhamento],
    url_alterar: &str,
    alvo: &Acompanhamento,
    pedido: &Pedido<'_>,
) -> Result<Previa, ErroAcompanhar> {
    let (html, mime) = html_da_tela(rede, escopo.cookie, url_alterar)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
        .ok_or(ErroAcompanhar::TelaDeAcompanhamentoInesperada)?;
    let tela = crate::formulario_web::TelaServida {
        url: url_alterar,
        html: &html,
        codificacao,
    };
    let (grupos, obs_atual) = super::super::dados_do_cadastro_alterar(&html, escopo.id, &alvo.id)?;
    let grupo_pedido = pedido.grupo.unwrap_or(alvo.grupo.as_str());
    let selecionado = escolher_grupo(&grupos, Some(grupo_pedido))?;
    let obs_enviada = pedido.observacao.unwrap_or(obs_atual.as_str());
    let obs_normalizada: String = obs_enviada.split_whitespace().collect::<Vec<_>>().join(" ");
    let ja_estava = selecionado.nome == alvo.grupo && obs_normalizada == alvo.observacao;

    let submissao = super::super::submissao::derivar_alteracao(
        escopo.instalacao,
        &tela,
        escopo.id,
        &alvo.id,
        escopo.unidade,
        Some(selecionado.nome.as_str()),
        CampoDeTexto::de(Some(obs_enviada)),
    )?;

    let mut plano = Previa {
        numero: pedido.nup.as_str().to_owned(),
        unidade: escopo.unidade.to_owned(),
        operacao: "alterar",
        grupo: selecionado.nome.clone(),
        observacao: obs_normalizada.clone(),
        id_de_remocao: Some(alvo.id.clone()),
        estado: EstadoDoAcompanhamento::Previa { ja_estava },
        requisicoes: rede.feitas(),
    };
    if !pedido.confirmar {
        return Ok(plano);
    }
    if ja_estava {
        plano.estado = EstadoDoAcompanhamento::ConfirmadoSemMudanca;
        return Ok(plano);
    }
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
    let resposta = rede
        .get_sem_seguir(escopo.link, escopo.cookie)
        .map_err(ErroAcompanhar::ReleituraFalhou)?;
    if resposta.resposta.status_code == 302 {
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
    super::super::conferir_alteracao(
        antes,
        &depois,
        &alvo.id,
        &selecionado.nome,
        &obs_normalizada,
    )?;
    plano.estado = EstadoDoAcompanhamento::Alterado;
    plano.requisicoes = rede.feitas();
    Ok(plano)
}
