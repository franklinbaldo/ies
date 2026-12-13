//! O cadastro continua fresco quando a oferta da prévia já está no índice.
use super::{
    PropriedadesLidas, cadastro_do_documento, eh_acao_alterar, ler_formulario, ler_link,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::id_decimal;
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoDocumento, SessaoDoProcesso, abrir_documento_com_unidade,
};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{FalhaTransporte, envio_post::decodificar_tela_get, sessao::CookieLido};
use anyhow::Context;

pub(super) struct CadastroAberto {
    pub(super) acao: AcaoDoSei,
    pub(super) processo: String,
    pub(super) documento: String,
    pub(super) unidade: Option<String>,
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) mime: String,
    pub(super) cookie: CookieLido,
    pub(super) propriedades: PropriedadesLidas,
    pub(super) unidade_da_oferta: Option<String>,
}

fn unidade_do_formulario(
    instalacao: &Instalacao,
    acao: AcaoDoSei,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
    unidade: &str,
    sistema: Option<&str>,
) -> bool {
    let dom = arvore(html);
    cadastro_do_documento(&dom, documento, processo)
        .ok()
        .and_then(|form| form.atributo("action"))
        .is_some_and(|action| {
            id_decimal(action, "infra_unidade_atual") == Ok(unidade)
                && sistema.is_none_or(|sistema| id_decimal(action, "infra_sistema") == Ok(sistema))
                && conferir_endereco_relativo_por(
                    instalacao,
                    action,
                    acao,
                    "id_procedimento",
                    processo,
                )
                .is_ok()
        })
}

fn sigla_do_formulario_confere(html: &HtmlServido, sigla: Option<&str>) -> bool {
    crate::controle_contexto::unidade_html(&arvore(html)).is_ok_and(|publicada| {
        publicada
            .as_deref()
            .is_none_or(|publicada| Some(publicada) == sigla)
    })
}

impl CadastroAberto {
    pub(super) fn releitura_confere_unidade(
        &self,
        instalacao: &Instalacao,
        html: &HtmlServido,
    ) -> bool {
        self.unidade_da_oferta.as_ref().is_none_or(|unidade| {
            let sistema = self
                .unidade
                .as_ref()
                .and_then(|_| id_decimal(&self.url, "infra_sistema").ok());
            unidade_do_formulario(
                instalacao,
                self.acao,
                html,
                &self.processo,
                &self.documento,
                unidade,
                sistema,
            ) && self
                .unidade
                .as_ref()
                .is_none_or(|sigla| sigla_do_formulario_confere(html, Some(sigla)))
        })
    }
}

fn pelo_indice<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<Option<CadastroAberto>> {
    let Some(documento) = indice.documento_por_numero(instalacao, pedido.numero.as_str()) else {
        return Ok(None);
    };
    if let Some(nup) = pedido.processo
        && indice.id_por_nup(instalacao, nup.as_str()).as_ref() != Some(&documento.id_procedimento)
    {
        return Ok(None);
    }
    let Ok(unidade) = unidade_dos_links(sessao.url_do_controle) else {
        return Ok(None);
    };
    let cookie = sessao.cookie.lido()?;
    let geracao = crate::sessao_login::geracao_da_sessao(&cookie);
    let (sigla, sistema) = if let Some(pedida) = pedido.unidade {
        let Some(sigla) = indice
            .unidade_observada(instalacao, &geracao)
            .filter(|sigla| pedida.split_whitespace().eq(sigla.split_whitespace()))
        else {
            return Ok(None);
        };
        let Ok(sistema) = id_decimal(sessao.url_do_controle, "infra_sistema") else {
            return Ok(None);
        };
        (Some(sigla), Some(sistema))
    } else {
        (None, None)
    };
    for acao in [
        AcaoDoSei::DocumentoAlterar,
        AcaoDoSei::DocumentoAlterarRecebido,
    ] {
        let chave = ChaveDoLink {
            geracao_sessao: &geracao,
            unidade: &unidade,
            acao,
            alvo: &documento.id_documento,
        };
        let Some(oferta) = indice.link(instalacao, chave) else {
            continue;
        };
        let url = oferta.url();
        let base = format!("{}/", instalacao.url_base());
        let href = url.strip_prefix(&base);
        if unidade_dos_links(url).as_ref() != Ok(&unidade)
            || sistema.is_some_and(|sistema| id_decimal(url, "infra_sistema") != Ok(sistema))
            || !href.is_some_and(|href| {
                conferir_endereco_relativo_por(
                    instalacao,
                    href,
                    acao,
                    "id_procedimento",
                    &documento.id_procedimento,
                )
                .is_ok()
                    && conferir_endereco_relativo_por(
                        instalacao,
                        href,
                        acao,
                        "id_documento",
                        &documento.id_documento,
                    )
                    .is_ok()
            })
        {
            indice.esquecer_link_lido(instalacao, chave, url);
            continue;
        }
        let resposta = rede.get_sem_seguir(url, &cookie)?;
        match decodificar_tela_get(instalacao, url, resposta.resposta) {
            Ok((html, mime)) => {
                let processo = &documento.id_procedimento;
                let alvo = &documento.id_documento;
                if unidade_do_formulario(instalacao, acao, &html, processo, alvo, &unidade, sistema)
                    && sigla_do_formulario_confere(&html, sigla.as_deref())
                    && let Ok(mut propriedades) = ler_formulario(&html, alvo, processo)
                {
                    propriedades.fonte = acao;
                    return Ok(Some(CadastroAberto {
                        acao,
                        processo: documento.id_procedimento,
                        documento: documento.id_documento,
                        unidade: sigla,
                        url: url.to_owned(),
                        html,
                        mime,
                        cookie,
                        propriedades,
                        unidade_da_oferta: Some(unidade),
                    }));
                }
            }
            Err(FalhaTransporte::Status(falha)) if matches!(falha.status, 302 | 404) => {}
            Err(
                FalhaTransporte::ControleRedirecionadoParaOLogin(_)
                | FalhaTransporte::PaginaDeLoginRecebidaNoControle,
            ) => {
                return Err(FalhaDaTela::SessaoEncerrada(crate::erro_publico::SessaoEncerrada).into());
            }
            Err(erro) => return Err(erro.into()),
        }
        indice.esquecer_link_lido(instalacao, chave, url);
    }
    Ok(None)
}

pub(super) fn abrir<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &PedidoDoDocumento<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<CadastroAberto> {
    if let Some(cadastro) = pelo_indice(sessao, pedido, indice, instalacao, rede)? {
        return Ok(cadastro);
    }
    let aberto = abrir_documento_com_unidade(sessao, pedido, indice, rede)?;
    let processo = aberto.processo.id;
    let documento = aberto.id_documento;
    let link = ler_link(instalacao, &aberto.html, &documento, &processo)?
        .filter(|link| eh_acao_alterar(link.fonte))
        .context("AlteracaoDeDocumentoNaoOferecida")?;
    let acao = link.fonte;
    let (html, mime) = obter_tela(rede, &aberto.cookie, &link.url)?;
    let mut propriedades = ler_formulario(&html, &documento, &processo)?;
    propriedades.fonte = acao;
    guardar_oferta(
        instalacao,
        indice,
        sessao.url_do_controle,
        &aberto.cookie,
        (&processo, &documento),
        &link,
        Some(&html),
    );
    Ok(CadastroAberto {
        acao,
        processo,
        documento,
        unidade: aberto.unidade,
        url: link.url,
        html,
        mime,
        cookie: aberto.cookie,
        propriedades,
        unidade_da_oferta: None,
    })
}

pub(crate) fn guardar_oferta(
    instalacao: &Instalacao,
    indice: &IndiceLocal,
    url_do_controle: &str,
    cookie: &CookieLido,
    (processo, documento): (&str, &str),
    link: &crate::propriedades_documento::LinkDoCadastro,
    cadastro: Option<&HtmlServido>,
) {
    if eh_acao_alterar(link.fonte)
        && let Ok(unidade) = unidade_dos_links(url_do_controle)
        && unidade_dos_links(&link.url).as_ref() == Ok(&unidade)
        && cadastro.is_none_or(|html| {
            unidade_do_formulario(
                instalacao,
                link.fonte,
                html,
                processo,
                documento,
                &unidade,
                None,
            )
        })
    {
        let geracao = crate::sessao_login::geracao_da_sessao(cookie);
        indice.guardar_link(
            instalacao,
            ChaveDoLink {
                geracao_sessao: &geracao,
                unidade: &unidade,
                acao: link.fonte,
                alvo: documento,
            },
            &link.url,
        );
    }
}
