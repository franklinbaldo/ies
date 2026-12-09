//! Abertura das listas publicadas para a unidade da sessão.
use super::{EnvioDoControle, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, ListaComLinks, TipoBloco};
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::localizar_formulario;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get, ler_tela_via};

pub(super) struct ListaAberta {
    pub(super) tela: TelaDoControle,
    pub(super) lista: ListaComLinks,
    pub(super) guardada: bool,
}

pub(super) struct Abertura<'a, 'i, V> {
    pub(super) sessao: &'a ReferenciasDaSessao,
    pub(super) colheita: &'a Colheita<'i>,
    pub(super) envio: &'a mut V,
    pub(super) requisicoes: usize,
}

impl<V: EnvioDoControle> Abertura<'_, '_, V> {
    pub(super) fn lista(
        &mut self,
        tipo: TipoBloco,
        esperada: Option<&str>,
    ) -> Result<(String, ListaAberta), FalhaLeitura> {
        let esperada = esperada.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "));
        let esperada = esperada.as_deref();
        if let Some(guardada) = self.guardada(tipo, esperada)? {
            return Ok(guardada);
        }
        let (controle, unidade) = self.controle(esperada)?;
        let url = bloco::link_do_menu(&controle.instalacao, &controle.url, &controle.html, tipo)?;
        let lista = self.publicada(&controle.instalacao, &url, tipo, &unidade)?;
        Ok((unidade, lista))
    }

    pub(super) fn controle(
        &mut self,
        esperada: Option<&str>,
    ) -> Result<(TelaDoControle, String), FalhaLeitura> {
        let tela = ler_tela_via(
            self.sessao.url_do_controle(),
            self.sessao.cookie(),
            self.sessao.origem(),
            |url, cookie| {
                self.requisicoes += 1;
                self.envio.get(url, cookie)
            },
        )?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&tela.html)?;
        if esperada.is_some_and(|esperada| esperada != unidade) {
            return Err(FalhaLeitura::UnidadeInesperada);
        }
        self.colheita.colher(&tela.html, Some(&tela.mime));
        Ok((tela, unidade))
    }

    pub(super) fn guardada(
        &mut self,
        tipo: TipoBloco,
        esperada: Option<&str>,
    ) -> Result<Option<(String, ListaAberta)>, FalhaLeitura> {
        let Some(instalacao) = Instalacao::interpretar(self.sessao.origem()) else {
            return Ok(None);
        };
        let colheita = self.colheita;
        Ok(colheita.tentar_lista(
            tipo.acao(),
            esperada,
            |url| ler_tela(self, &instalacao, url),
            |tela, unidade| {
                conferir_escopo(&tela, &tela.html, tipo, unidade)?;
                let lista = bloco::ler_lista(&tela.html, tipo).ok()?;
                if tipo == TipoBloco::Assinatura {
                    crate::grupos_bloco_cli::colher_oferta_da_assinatura(colheita, &tela, unidade);
                }
                Some(ListaAberta {
                    lista,
                    tela,
                    guardada: true,
                })
            },
        )?)
    }

    pub(super) fn publicada(
        &mut self,
        instalacao: &Instalacao,
        url: &str,
        tipo: TipoBloco,
        unidade: &str,
    ) -> Result<ListaAberta, FalhaLeitura> {
        let tela = ler_tela(self, instalacao, url)?;
        let lista = bloco::ler_lista(&tela.html, tipo)?;
        if tipo == TipoBloco::Assinatura {
            crate::grupos_bloco_cli::colher_oferta_da_assinatura(self.colheita, &tela, unidade);
        }
        Ok(ListaAberta {
            lista,
            tela,
            guardada: false,
        })
    }

    pub(super) fn get(
        &mut self,
        instalacao: &Instalacao,
        url: &str,
    ) -> Result<(HtmlServido, String), FalhaTransporte> {
        let cookie = self.sessao.cookie().valor()?;
        self.requisicoes += 1;
        decodificar_tela_get(instalacao, url, self.envio.get(url, cookie)?)
    }
}

impl<'a, 'i, V> Abertura<'a, 'i, V> {
    pub(super) fn nova(
        sessao: &'a ReferenciasDaSessao,
        colheita: &'a Colheita<'i>,
        envio: &'a mut V,
    ) -> Self {
        Self {
            sessao,
            colheita,
            envio,
            requisicoes: 0,
        }
    }
}

fn ler_tela<V: EnvioDoControle>(
    abertura: &mut Abertura<'_, '_, V>,
    instalacao: &Instalacao,
    url: &str,
) -> Result<TelaDoControle, FalhaTransporte> {
    let (html, mime) = abertura.get(instalacao, url)?;
    Ok(TelaDoControle {
        url: url.to_owned(),
        html,
        mime,
        instalacao: instalacao.clone(),
    })
}

pub(super) fn conferir_escopo(
    tela: &TelaDoControle,
    html: &HtmlServido,
    tipo: TipoBloco,
    unidade: &str,
) -> Option<()> {
    conferir_escopo_da_lista(tela, html, "frmBlocoLista", tipo.acao(), unidade)
}

pub(crate) fn conferir_escopo_da_lista(
    tela: &TelaDoControle,
    html: &HtmlServido,
    formulario: &str,
    acao: AcaoDoSei,
    unidade: &str,
) -> Option<()> {
    let dom = arvore(html);
    if crate::controle_contexto::unidade_html(&dom).ok()?? != unidade {
        return None;
    }
    let formulario = localizar_formulario(&dom, formulario).ok()?;
    let action = formulario.atributo("action")?;
    let url = bloco::resolver_link(&tela.instalacao, &tela.url, action, acao, None).ok()?;
    for campo in ["infra_unidade_atual", "infra_sistema"] {
        if id_decimal(&tela.url, campo).ok()? != id_decimal(&url, campo).ok()? {
            return None;
        }
    }
    Some(())
}
