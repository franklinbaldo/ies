//! Reúso da oferta da janela, com um GET fresco do formulário.
use super::web::{self, ACAO, Email};
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::{SubmissaoDerivada, TelaServida};
use crate::indice_local::{ChaveDoLink, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::{DocumentoNaArvoreAberto, EnvioDoProcesso, SessaoDoProcesso};
use crate::tela_html::HtmlServido;
use anyhow::{Context, Result};

struct Escopo<'a> {
    sistema: &'a str,
    unidade: &'a str,
    geracao: String,
    objeto: String,
}

impl<'a> Escopo<'a> {
    fn da_abertura(
        sessao: &SessaoDoProcesso<'a>,
        aberto: &DocumentoNaArvoreAberto,
    ) -> Option<Self> {
        Some(Self {
            sistema: id_decimal(sessao.url_do_controle, "infra_sistema").ok()?,
            unidade: id_decimal(sessao.url_do_controle, "infra_unidade_atual").ok()?,
            geracao: crate::sessao_login::geracao_da_sessao(&aberto.cookie),
            objeto: format!("{}:{}", aberto.processo.id, aberto.id_documento),
        })
    }

    fn chave(&self) -> ChaveDoLink<'_> {
        ChaveDoLink {
            geracao_sessao: &self.geracao,
            unidade: self.unidade,
            acao: ACAO,
            alvo: &self.objeto,
        }
    }

    fn confere(&self, url: &str) -> bool {
        id_decimal(url, "infra_sistema") == Ok(self.sistema)
            && id_decimal(url, "infra_unidade_atual") == Ok(self.unidade)
    }
}

pub(super) fn preparar<V: EnvioDoProcesso>(
    instalacao: &Instalacao,
    sessao: &SessaoDoProcesso<'_>,
    indice: &IndiceLocal,
    aberto: &DocumentoNaArvoreAberto,
    rede: &mut Contador<'_, V>,
    email: &Email<'_>,
    cco: bool,
) -> Result<SubmissaoDerivada> {
    let alvo = (aberto.processo.id.as_str(), aberto.id_documento.as_str());
    let janela = web::janela(instalacao, &aberto.html, alvo)?;
    let escopo = indice
        .ligado()
        .then(|| Escopo::da_abertura(sessao, aberto))
        .flatten();
    let derivar = |url: &str, html: &HtmlServido, mime: &str| {
        web::derivar_com_opcoes(
            instalacao,
            &TelaServida {
                url,
                html,
                codificacao: codificacao_da_tela(mime)
                    .context("Charset da tela de envio não reconhecido")?,
            },
            alvo,
            aberto.unidade.as_deref(),
            email,
            cco,
        )
    };

    if let Some(escopo) = &escopo
        && let Some(link) = indice.link(instalacao, escopo.chave())
    {
        let url = link.url();
        let prefixo = format!("{}/", instalacao.url_base());
        if escopo.confere(url)
            && let Some(relativa) = url.strip_prefix(&prefixo)
            && web::conferir_endereco(instalacao, relativa, alvo).is_ok()
        {
            match obter_tela(rede, &aberto.cookie, url) {
                Ok((html, mime)) => {
                    if let Ok(post) = derivar(url, &html, &mime)
                        && escopo.confere(post.url())
                    {
                        return Ok(post);
                    }
                }
                Err(FalhaDaTela::Transporte(erro))
                    if erro
                        .status_http()
                        .is_some_and(|r| matches!(r.status, 404 | 410)) => {}
                Err(erro) => return Err(erro.into()),
            }
        }
        indice.esquecer_link_lido(instalacao, escopo.chave(), url);
    }

    let (tela, _) = obter_tela(rede, &aberto.cookie, &janela)?;
    let url = web::link_do_formulario(instalacao, &tela, alvo)?;
    let (html, mime) = obter_tela(rede, &aberto.cookie, &url)?;
    let post = derivar(&url, &html, &mime)?;
    if let Some(escopo) = escopo
        && escopo.confere(&url)
        && escopo.confere(post.url())
    {
        indice.guardar_link(instalacao, escopo.chave(), &url);
    }
    Ok(post)
}
