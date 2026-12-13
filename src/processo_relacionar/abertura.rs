use super::{FalhaRelacionar, Pedido, Relacionamento, ler_linhas};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::conferir_endereco_relativo;
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::localizar_formulario;
use crate::indice_local::{ChaveDoLink, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_obter::{EnvioDoProcesso, SessaoDoProcesso, abrir_para_escrever};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::CookieLido;

pub(super) struct TelaInicial {
    pub(super) id: String,
    pub(super) url: String,
    pub(super) html: HtmlServido,
    pub(super) mime: String,
    pub(super) cookie: CookieLido,
    pub(super) relacionados: Vec<Relacionamento>,
}

struct Escopo<'a> {
    sistema: &'a str,
    unidade: &'a str,
    geracao: String,
}

impl<'a> Escopo<'a> {
    fn da_sessao(sessao: &'a SessaoDoProcesso<'_>, cookie: &str) -> Option<Self> {
        Some(Self {
            sistema: id_decimal(sessao.url_do_controle, "infra_sistema").ok()?,
            unidade: id_decimal(sessao.url_do_controle, "infra_unidade_atual").ok()?,
            geracao: crate::sessao_login::geracao_da_sessao(cookie),
        })
    }

    fn chave<'b>(&'b self, id: &'b str) -> ChaveDoLink<'b> {
        ChaveDoLink {
            geracao_sessao: &self.geracao,
            unidade: self.unidade,
            acao: AcaoDoSei::ProcedimentoRelacionar,
            alvo: id,
        }
    }

    fn confere(&self, instalacao: &Instalacao, url: &str, id: &str) -> bool {
        let prefixo = format!("{}/", instalacao.url_base());
        let relativa = url.strip_prefix(&prefixo).unwrap_or(url);
        conferir_endereco_relativo(instalacao, relativa, AcaoDoSei::ProcedimentoRelacionar, id)
            .is_ok()
            && id_decimal(relativa, "infra_sistema") == Ok(self.sistema)
            && id_decimal(relativa, "infra_unidade_atual") == Ok(self.unidade)
    }

    fn confere_formulario(&self, instalacao: &Instalacao, html: &HtmlServido, id: &str) -> bool {
        let dom = arvore(html);
        localizar_formulario(&dom, "frmProcedimentoListarRelacionamentos")
            .ok()
            .and_then(|form| form.atributo("action"))
            .is_some_and(|action| self.confere(instalacao, action, id))
    }
}

pub(super) fn abrir<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    pedido: &Pedido<'_>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<TelaInicial, FalhaRelacionar> {
    abrir_tela(sessao, pedido.nup, pedido.unidade, indice, instalacao, rede)
}

pub(super) fn abrir_tela<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &crate::processo::NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<TelaInicial, FalhaRelacionar> {
    if let Some(tela) = tentar_guardada(sessao, nup, unidade, indice, instalacao, rede)? {
        return Ok(tela);
    }
    let (aberto, acoes) = abrir_para_escrever(
        sessao,
        &leitura(nup, unidade, true),
        indice,
        rede,
    )
    .map_err(FalhaRelacionar::Abertura)?;
    let id = aberto.arvore.processo.id;
    let url = acoes
        .relacionar
        .map_err(FalhaRelacionar::Barra)?
        .ok_or(FalhaRelacionar::LinkNaoPublicado)?;
    let url = url.as_str().to_owned();
    let cookie = acoes.cookie;
    let (html, mime) = obter_tela(rede, &cookie, &url).map_err(erro_da_tela)?;
    let relacionados = ler_linhas(&html)?;
    if indice.ligado()
        && let Some(escopo) = Escopo::da_sessao(sessao, &cookie)
        && escopo.confere(instalacao, &url, &id)
        && escopo.confere_formulario(instalacao, &html, &id)
    {
        indice.guardar_link(instalacao, escopo.chave(&id), &url);
    }
    Ok(TelaInicial {
        id,
        url,
        cookie,
        html,
        mime,
        relacionados,
    })
}

fn tentar_guardada<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    nup: &crate::processo::NumeroProcesso,
    unidade: Option<&str>,
    indice: &IndiceLocal,
    instalacao: &Instalacao,
    rede: &mut Contador<'_, V>,
) -> Result<Option<TelaInicial>, FalhaRelacionar> {
    if !indice.ligado() {
        return Ok(None);
    }
    let (Some(id), Ok(cookie)) = (
        indice.id_por_nup(instalacao, nup.as_str()),
        sessao.cookie.lido(),
    ) else {
        return Ok(None);
    };
    let Some(escopo) = Escopo::da_sessao(sessao, &cookie) else {
        return Ok(None);
    };
    if unidade.is_some_and(|unidade| {
        indice
            .unidade_observada(instalacao, &escopo.geracao)
            .as_deref()
            != Some(unidade)
    }) {
        return Ok(None);
    }
    let chave = escopo.chave(&id);
    let Some(guardada) = indice.link(instalacao, chave) else {
        return Ok(None);
    };
    let url = guardada.url().to_owned();
    if escopo.confere(instalacao, &url, &id) {
        match obter_tela(rede, &cookie, &url) {
            Ok((html, mime)) => {
                if escopo.confere_formulario(instalacao, &html, &id)
                    && let Ok(relacionados) = ler_linhas(&html)
                {
                    return Ok(Some(TelaInicial {
                        id,
                        url,
                        cookie,
                        html,
                        mime,
                        relacionados,
                    }));
                }
            }
            Err(FalhaDaTela::Transporte(erro))
                if erro
                    .status_http()
                    .is_some_and(|recusa| matches!(recusa.status, 404 | 410)) => {}
            Err(erro) => return Err(erro_da_tela(erro)),
        }
    }
    indice.esquecer_link_lido(instalacao, chave, &url);
    Ok(None)
}

fn erro_da_tela(erro: FalhaDaTela) -> FalhaRelacionar {
    match erro {
        FalhaDaTela::Transporte(falha) => FalhaRelacionar::Tela(falha),
        FalhaDaTela::Redirecionada => FalhaRelacionar::TelaRedirecionada,
        FalhaDaTela::SessaoEncerrada(_) => FalhaRelacionar::SessaoEncerrada,
    }
}
