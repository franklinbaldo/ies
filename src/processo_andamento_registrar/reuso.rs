//! Reuso das ofertas validadas por uma prévia de `processo andamento`.
use super::*;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::historico_processo::ler_andamentos;
use crate::transporte::{FalhaTransporte, decodificar_resposta};

pub(super) struct Abertura {
    pub(super) id: String,
    pub(super) antes: AndamentosLidos,
    pub(super) historico: EnderecoDoHistorico,
    pub(super) cookie: crate::transporte::sessao::CookieLido,
    pub(super) submissao: crate::formulario_web::SubmissaoDerivada,
}

pub(super) struct OfertasDaPrevia<'a> {
    pub(super) id: &'a str,
    pub(super) trabalho: Option<&'a str>,
    pub(super) arvore: Option<&'a str>,
    pub(super) historico: Option<&'a EnderecoDoHistorico>,
    pub(super) acao: Option<&'a str>,
    pub(super) action_do_formulario: Option<&'a str>,
}

/// Só colhe a ação depois da prévia atual conferir árvore, histórico, unidade
/// e formulário. A chave acrescenta instalação, geração, unidade e processo.
pub(super) fn guardar_apos_previa(
    sessao: &SessaoDoProcesso<'_>,
    instalacao: &Instalacao,
    indice: &IndiceLocal,
    oferta: OfertasDaPrevia<'_>,
) {
    let (Some(trabalho), Some(arvore), Some(historico), Some(acao), Some(action_do_formulario)) = (
        oferta.trabalho,
        oferta.arvore,
        oferta.historico,
        oferta.acao,
        oferta.action_do_formulario,
    ) else {
        diagnosticar("oferta ausente");
        return;
    };
    let (Ok(sistema_id), Ok(unidade_id)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        diagnosticar("controle sem sistema/unidade numéricos");
        return;
    };
    let (trabalho_ok, arvore_ok, historico_ok, acao_ok, formulario_ok) = (
        escopo(
            trabalho,
            AcaoDoSei::ProcedimentoTrabalhar,
            oferta.id,
            sistema_id,
            unidade_id,
        ),
        escopo_da_arvore(arvore, oferta.id, sistema_id, unidade_id),
        escopo(
            historico.as_str(),
            AcaoDoSei::ProcedimentoConsultarHistorico,
            oferta.id,
            sistema_id,
            unidade_id,
        ),
        escopo(
            acao,
            AcaoDoSei::ProcedimentoAtualizarAndamento,
            oferta.id,
            sistema_id,
            unidade_id,
        ),
        escopo(
            action_do_formulario,
            AcaoDoSei::ProcedimentoAtualizarAndamento,
            oferta.id,
            sistema_id,
            unidade_id,
        ),
    );
    if !trabalho_ok || !arvore_ok || !historico_ok || !acao_ok || !formulario_ok {
        let falha = [
            (trabalho_ok, "trabalho"),
            (arvore_ok, "árvore"),
            (historico_ok, "histórico"),
            (acao_ok, "ação GET"),
            (formulario_ok, "action do formulário"),
        ]
        .into_iter()
        .find_map(|(ok, nome)| (!ok).then_some(nome))
        .unwrap_or("desconhecida");
        diagnosticar(falha);
        return;
    }
    let Ok(cookie) = sessao.cookie.valor() else {
        diagnosticar("cookie indisponível");
        return;
    };
    let geracao = crate::sessao_login::geracao_da_sessao(cookie);
    let chave = ChaveDoLink {
        geracao_sessao: &geracao,
        unidade: unidade_id,
        acao: AcaoDoSei::ProcedimentoAtualizarAndamento,
        alvo: oferta.id,
    };
    if !indice.guardar_link(instalacao, chave, acao) {
        diagnosticar("índice recusou ação");
    }
}

fn diagnosticar(motivo: &str) {
    if std::env::var_os("IES_TEST_ANDAMENTO_CACHE_DIAGNOSTICO").is_some() {
        eprintln!("diagnóstico local de cache: {motivo}");
    }
}

/// Usa trabalho, árvore, histórico e ação publicados após a mesma prévia.
/// O trabalho e o histórico são lidos novamente; o formulário também é GET
/// fresco. A árvore só é dispensada quando o iframe fresco confirma a URL
/// literal já associada ao NUP e ao ID.
pub(super) fn abrir<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    numero: &NumeroProcesso,
    texto: &str,
    unidade_pedida: Option<&str>,
    instalacao: &Instalacao,
    indice: &IndiceLocal,
    rede: &mut Contador<'_, V>,
) -> Result<Option<Abertura>, ErroRegistrarAndamento> {
    let Some(id) = indice.id_por_nup(instalacao, numero.as_str()) else {
        return Ok(None);
    };
    let (Ok(sistema), Ok(unidade)) = (
        id_decimal(sessao.url_do_controle, "infra_sistema"),
        id_decimal(sessao.url_do_controle, "infra_unidade_atual"),
    ) else {
        return Ok(None);
    };
    let cookie = sessao
        .cookie
        .lido()
        .map_err(|erro| ErroRegistrarAndamento::Abertura(ErroProcessoObter::Transporte(erro)))?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let obter = |acao| {
        let chave = ChaveDoLink {
            geracao_sessao: &geracao,
            unidade,
            acao,
            alvo: &id,
        };
        indice.link(instalacao, chave)
    };
    let (Some(trabalho), Some(arvore), Some(historico), Some(acao)) = (
        obter(AcaoDoSei::ProcedimentoTrabalhar),
        obter(AcaoDoSei::ProcedimentoVisualizar),
        obter(AcaoDoSei::ProcedimentoConsultarHistorico),
        obter(AcaoDoSei::ProcedimentoAtualizarAndamento),
    ) else {
        return Ok(None);
    };
    if !escopo(
        trabalho.url(),
        AcaoDoSei::ProcedimentoTrabalhar,
        &id,
        sistema,
        unidade,
    ) || !escopo_da_arvore(arvore.url(), &id, sistema, unidade)
        || !escopo(
            historico.url(),
            AcaoDoSei::ProcedimentoConsultarHistorico,
            &id,
            sistema,
            unidade,
        )
        || !escopo(
            acao.url(),
            AcaoDoSei::ProcedimentoAtualizarAndamento,
            &id,
            sistema,
            unidade,
        )
    {
        return Ok(None);
    }

    let (html_trabalho, _) = get_html(rede, &cookie, trabalho.url())?;
    let tela = match crate::arvore_processo::ler_tela_do_processo(
        instalacao,
        &html_trabalho,
        &id,
        unidade_pedida,
    ) {
        Ok(tela) => tela,
        Err(
            erro @ crate::arvore_processo::ErroTelaDoProcesso::UnidadeDaTelaDiferenteDaSolicitada,
        ) => {
            return Err(ErroRegistrarAndamento::Abertura(ErroProcessoObter::Tela(
                erro,
            )));
        }
        _ => {
            esquecer(
                indice,
                instalacao,
                &geracao,
                unidade,
                &id,
                AcaoDoSei::ProcedimentoTrabalhar,
                trabalho.url(),
            );
            return Ok(None);
        }
    };
    if tela.arvore.as_str() != arvore.url() {
        esquecer(
            indice,
            instalacao,
            &geracao,
            unidade,
            &id,
            AcaoDoSei::ProcedimentoTrabalhar,
            trabalho.url(),
        );
        esquecer(
            indice,
            instalacao,
            &geracao,
            unidade,
            &id,
            AcaoDoSei::ProcedimentoAtualizarAndamento,
            acao.url(),
        );
        return Ok(None);
    }
    let (html_historico, _) = get_html(rede, &cookie, historico.url())?;
    let antes = match ler_andamentos(&html_historico, numero.as_str()) {
        Ok(antes) => antes,
        Err(erro) if erro.diverge_do_pedido() => {
            esquecer(
                indice,
                instalacao,
                &geracao,
                unidade,
                &id,
                AcaoDoSei::ProcedimentoConsultarHistorico,
                historico.url(),
            );
            return Ok(None);
        }
        Err(erro) => {
            return Err(ErroRegistrarAndamento::Abertura(
                ErroProcessoObter::Andamentos(erro),
            ));
        }
    };
    let (html, mime) = get_html(rede, &cookie, acao.url())?;
    conferir_formulario(&html, &id)?;
    let codificacao =
        codificacao_da_tela(&mime).ok_or(ErroRegistrarAndamento::CharsetNaoSuportado)?;
    let tela_servida = TelaServida {
        url: acao.url(),
        html: &html,
        codificacao,
    };
    let submissao = derivar_submissao(
        &REGISTRAR,
        instalacao,
        &tela_servida,
        Some(&tela.unidade),
        &[(TEXTO, texto)],
    )?;
    if !escopo(
        submissao.url(),
        AcaoDoSei::ProcedimentoAtualizarAndamento,
        &id,
        sistema,
        unidade,
    ) {
        return Ok(None);
    }
    // O trabalho foi lido fresco; a árvore servida na tela confirmou a oferta
    // literal indexada. Mime preservado para a leitura do formulário acima.
    let historico =
        crate::historico_processo::conferir_link_guardado(instalacao, historico.url(), &id)
            .map_err(|erro| {
                ErroRegistrarAndamento::Abertura(ErroProcessoObter::LinkDoHistorico(erro))
            })?;
    Ok(Some(Abertura {
        id,
        antes,
        historico,
        cookie,
        submissao,
    }))
}

fn get_html<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    url: &str,
) -> Result<(crate::tela_html::HtmlServido, String), ErroRegistrarAndamento> {
    let resposta = rede
        .get_sem_seguir(url, cookie)
        .map_err(|erro| ErroRegistrarAndamento::Abertura(ErroProcessoObter::Transporte(erro)))?;
    if resposta.resposta.status_code == 302 {
        let login = resposta
            .localizacao
            .as_deref()
            .and_then(|local| local.split('?').next())
            .and_then(|caminho| caminho.rsplit('/').next())
            .is_some_and(|arquivo| arquivo.eq_ignore_ascii_case("login.php"));
        return Err(ErroRegistrarAndamento::Abertura(if login {
            ErroProcessoObter::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
        } else {
            ErroProcessoObter::RedirecionamentoNaoReconhecido
        }));
    }
    let mime = resposta.resposta.mime.clone();
    let html = decodificar_resposta(resposta.resposta).map_err(|erro| {
        ErroRegistrarAndamento::Abertura(match erro {
            FalhaTransporte::PaginaDeLoginRecebidaNoControle => {
                ErroProcessoObter::SessaoEncerrada(crate::erro_publico::SessaoEncerrada)
            }
            erro => ErroProcessoObter::Transporte(erro),
        })
    })?;
    Ok((html, mime))
}

fn escopo(url: &str, acao: AcaoDoSei, id: &str, sistema: &str, unidade: &str) -> bool {
    let Some((_, query)) = url.split_once('?') else {
        return false;
    };
    let Ok(query) = ConsultaDoControlador::ler(query) else {
        return false;
    };
    query.acao() == Ok(acao.como_na_url())
        && query.unico("id_procedimento") == Ok(id)
        && id_decimal(url, "infra_sistema") == Ok(sistema)
        && id_decimal(url, "infra_unidade_atual") == Ok(unidade)
}

/// O iframe vincula a identidade e a ação; algumas telas não repetem o
/// contexto numérico, que é provado pela unidade da tela de trabalho e pela
/// chave do índice. Se publicado, o contexto precisa coincidir.
fn escopo_da_arvore(url: &str, id: &str, sistema: &str, unidade: &str) -> bool {
    let Some((_, query)) = url.split_once('?') else {
        return false;
    };
    let Ok(query) = ConsultaDoControlador::ler(query) else {
        return false;
    };
    let campo_compativel = |nome, esperado| {
        let mut valores = query.valores(nome);
        match valores.next() {
            None => true,
            Some(valor) => valor == esperado && valores.next().is_none(),
        }
    };
    query.acao() == Ok(AcaoDoSei::ProcedimentoVisualizar.como_na_url())
        && query.unico("id_procedimento") == Ok(id)
        && campo_compativel("infra_sistema", sistema)
        && campo_compativel("infra_unidade_atual", unidade)
}

fn esquecer(
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    geracao: &str,
    unidade: &str,
    id: &str,
    acao: AcaoDoSei,
    url: &str,
) {
    indice.esquecer_link_lido(
        instalacao,
        ChaveDoLink {
            geracao_sessao: geracao,
            unidade,
            acao,
            alvo: id,
        },
        url,
    );
}
