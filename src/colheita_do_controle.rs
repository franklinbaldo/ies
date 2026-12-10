//! Colheita do Controle no índice local
//! ([ADR 0003](../docs/arquitetura/0003-indice-local.md)): cada página do
//! Controle de Processos que um comando **já** leu alimenta o índice com o
//! que ela mostra, sem nenhuma requisição. Por linha válida, NUP ↔ id e o
//! `href` assinado de `procedimento_trabalhar`; da página, o link do menu
//! `protocolo_pesquisar` e o `action` de `frmProtocoloPesquisaRapida`.
//!
//! As linhas vêm dos leitores da caixa (R: `caixa::linhas_com_link`; D:
//! `caixa_detalhada::linhas_com_link`); não há segundo leitor de linhas.
//! Nada aqui falha o comando: linha, página ou banco ruins só não gravam.
use crate::acao_do_sei::AcaoDoSei;
use crate::caixa::LinhaDoControle;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::controle_contexto::contexto_da_pagina;
use crate::controle_reconhecido::publica_visao_detalhada;
use crate::formulario_web::{TelaServida, decodificar_atributo, derivar_submissao};
use crate::indice_local::{ChaveDoLink, IndiceLocal, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::pesquisa_web::link_da_pesquisa::link_da_pesquisa;
use crate::pesquisa_web::redirecionamento::{OrigemDoTrabalho, conferir_trabalho};
use crate::processo_obter::{CAMPO_DA_PESQUISA_RAPIDA, PESQUISA_RAPIDA};
use crate::transporte::FalhaTransporte;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use std::collections::HashMap;

#[cfg(test)]
#[path = "colheita_do_controle/tests.rs"]
pub(crate) mod tests;
#[cfg(test)]
#[path = "colheita_do_controle/tests_avisos.rs"]
mod tests_avisos;
#[cfg(test)]
#[path = "colheita_do_controle/tests_listas.rs"]
mod tests_listas;

#[path = "colheita_do_controle/contexto_menu.rs"]
mod contexto_menu;
pub(crate) use contexto_menu::compativel_com_unidade;
mod processo_conferido;

/// Para onde e com que chave colher: índice, instalação, geração da sessão
/// (SHA-256 do cookie) e a URL privada do Controle, de onde vêm a unidade
/// da chave e a base dos `href` relativos. Sem `Debug`: geração e URL
/// derivam da sessão.
pub(crate) struct Colheita<'i> {
    alvo: Option<Alvo<'i>>,
}

struct Alvo<'i> {
    indice: &'i IndiceLocal,
    instalacao: Instalacao,
    geracao: String,
    url_do_controle: String,
}

impl<'i> Colheita<'i> {
    /// Nada é colhido.
    pub(crate) fn nenhuma() -> Self {
        Self { alvo: None }
    }

    /// A geração já calculada (a mesma de `ies processo NUP`).
    pub(crate) fn com_geracao(
        indice: &'i IndiceLocal,
        instalacao: &Instalacao,
        geracao: &str,
        url_do_controle: &str,
    ) -> Self {
        if !indice.ligado() {
            return Self::nenhuma();
        }
        Self {
            alvo: Some(Alvo {
                indice,
                instalacao: instalacao.clone(),
                geracao: geracao.to_owned(),
                url_do_controle: url_do_controle.to_owned(),
            }),
        }
    }

    /// A geração do cookie em uso (`geracao_da_sessao`).
    pub(crate) fn do_cookie(
        indice: &'i IndiceLocal,
        instalacao: &Instalacao,
        cookie: &str,
        url_do_controle: &str,
    ) -> Self {
        let geracao = crate::sessao_login::geracao_da_sessao(cookie);
        Self::com_geracao(indice, instalacao, &geracao, url_do_controle)
    }

    /// A colheita do retrato coerente da sessão (#222) que o comando usa
    /// nas requisições: a chave é a geração do cookie que obtém a página,
    /// nunca a de arquivos relidos depois.
    pub(crate) fn das_referencias(
        indice: &'i IndiceLocal,
        sessao: &crate::transporte::sessao::ReferenciasDaSessao,
    ) -> Self {
        if !indice.ligado() {
            return Self::nenhuma();
        }
        let Some(instalacao) = Instalacao::interpretar(sessao.origem()) else {
            return Self::nenhuma();
        };
        let Ok(cookie) = sessao.cookie().valor() else {
            return Self::nenhuma();
        };
        Self::do_cookie(indice, &instalacao, cookie, sessao.url_do_controle())
    }

    /// Reusa a URL publicada para a mesma sessão, unidade, ação e objeto.
    pub(crate) fn link(&self, acao: AcaoDoSei, objeto: &str) -> Option<String> {
        let alvo = self.alvo.as_ref()?;
        let unidade = unidade_dos_links(&alvo.url_do_controle).ok()?;
        alvo.indice
            .link(&alvo.instalacao, alvo.chave(&unidade, acao, objeto))
            .map(|link| link.url().to_owned())
    }

    pub(crate) fn esquecer_link(&self, acao: AcaoDoSei, objeto: &str) {
        if let Some(alvo) = &self.alvo
            && let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle)
        {
            alvo.indice
                .esquecer_link(&alvo.instalacao, alvo.chave(&unidade, acao, objeto));
        }
    }

    /// Guarda a oferta da linha validada de uma pesquisa em processos.
    /// A abertura posterior ainda confere o NUP na árvore.
    pub(crate) fn colher_trabalho_da_pesquisa(
        &self,
        url_da_pesquisa: &str,
        linha: &crate::pesquisa_web::ResultadoPesquisa,
    ) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let Ok(sistema) = id_decimal(&alvo.url_do_controle, "infra_sistema") else {
            return;
        };
        if id_decimal(url_da_pesquisa, "infra_unidade_atual") != Ok(unidade.as_str())
            || id_decimal(url_da_pesquisa, "infra_sistema") != Ok(sistema)
        {
            return;
        }
        let href = linha.href();
        let Some(consulta) = href.strip_prefix("controlador.php?") else {
            return;
        };
        let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
            return;
        };
        // Uma ocorrência em documento pode abrir esse documento no SEI.
        // Só a oferta do próprio processo substitui a pesquisa rápida por NUP.
        if !matches!(
            consulta
                .valores("id_documento")
                .collect::<Vec<_>>()
                .as_slice(),
            [] | [""]
        ) {
            return;
        }
        let Ok(conferido) = conferir_trabalho(
            Some(href),
            url_da_pesquisa,
            &alvo.instalacao,
            OrigemDoTrabalho::Pesquisa,
        ) else {
            return;
        };
        let id = conferido.id.as_str();
        if registrar(
            alvo,
            &unidade,
            AcaoDoSei::ProcedimentoTrabalhar,
            id,
            conferido.trabalho.as_str(),
        ) {
            alvo.indice
                .registrar_processo(&alvo.instalacao, linha.numero.as_str(), id);
        }
    }

    /// Guarda a URL publicada na linha documental, em namespace separado do
    /// `id_procedimento`; a árvore será conferida pelo consumidor.
    pub(crate) fn colher_trabalho_documental(
        &self,
        url_da_pesquisa: &str,
        numero: &str,
        id_documento: &str,
        href: &str,
    ) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        if crate::indice_local::conferir_numero_sei(numero).is_err() {
            return;
        }
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let Ok(sistema) = id_decimal(&alvo.url_do_controle, "infra_sistema") else {
            return;
        };
        if id_decimal(url_da_pesquisa, "infra_unidade_atual") != Ok(unidade.as_str())
            || id_decimal(url_da_pesquisa, "infra_sistema") != Ok(sistema)
        {
            return;
        }
        let Ok(conferido) = conferir_trabalho(
            Some(href),
            url_da_pesquisa,
            &alvo.instalacao,
            OrigemDoTrabalho::Pesquisa,
        ) else {
            return;
        };
        if crate::pesquisa_web::redirecionamento::documento_do_trabalho(&conferido.trabalho)
            .as_deref()
            != Ok(id_documento)
        {
            return;
        }
        let chave = crate::pesquisa_web::documentos::alvo_do_trabalho_documental(numero);
        registrar(
            alvo,
            &unidade,
            AcaoDoSei::ProcedimentoTrabalhar,
            &chave,
            conferido.trabalho.as_str(),
        );
    }

    /// A sigla observada também faz parte da chave do menu. Um controle
    /// lido para outra unidade da sessão pode atualizar a sigla observada.
    pub(crate) fn link_da_unidade(
        &self,
        acao: AcaoDoSei,
        esperada: Option<&str>,
    ) -> Option<(String, String)> {
        let alvo = self.alvo.as_ref()?;
        let nome = alvo
            .indice
            .unidade_observada(&alvo.instalacao, &alvo.geracao)?;
        if esperada.is_some_and(|esperada| esperada != nome) {
            return None;
        }
        Some((self.link(acao, &nome)?, nome))
    }

    /// Guarda um menu publicado por uma tela que já confirmou a unidade.
    pub(crate) fn guardar_menu_contextual(&self, acao: AcaoDoSei, url: &str, nome: &str) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let Ok(sistema) = id_decimal(&alvo.url_do_controle, "infra_sistema") else {
            return;
        };
        if id_decimal(url, "infra_sistema") == Ok(sistema)
            && id_decimal(url, "infra_unidade_atual") == Ok(unidade.as_str())
        {
            let _ =
                alvo.indice
                    .registrar_link(&alvo.instalacao, alvo.chave(&unidade, acao, nome), url);
        }
    }

    /// Um GET da oferta anterior, seguido da prova de unidade na tela nova.
    pub(crate) fn tentar_lista<S, T>(
        &self,
        acao: AcaoDoSei,
        esperada: Option<&str>,
        consultar: impl FnOnce(&str) -> Result<S, FalhaTransporte>,
        ler: impl FnOnce(S, &str) -> Option<T>,
    ) -> Result<Option<(String, T)>, FalhaTransporte> {
        let Some((url, unidade)) = self.link_da_unidade(acao, esperada) else {
            return Ok(None);
        };
        match consultar(&url) {
            Ok(tela) => {
                if let Some(lista) = ler(tela, &unidade) {
                    return Ok(Some((unidade, lista)));
                }
            }
            Err(erro) => {
                let status = erro.status_http().map(|recusa| recusa.status);
                if !matches!(status, Some(404 | 410)) {
                    if erro.sessao_encerrada() || status == Some(302) {
                        self.esquecer_link(acao, &unidade);
                    }
                    return Err(erro);
                }
            }
        }
        self.esquecer_link(acao, &unidade);
        Ok(None)
    }

    /// Colhe uma página do Controle já lida. `mime` é o `Content-Type` da
    /// resposta (o charset do `action` da pesquisa rápida); sem ele, a
    /// pesquisa rápida não é colhida.
    pub(crate) fn colher(&self, html: &crate::tela_html::HtmlServido, mime: Option<&str>) {
        let Some(alvo) = &self.alvo else {
            return;
        };
        // Colheita é melhor esforço: sem unidade legível, não colhe.
        let Ok(unidade) = unidade_dos_links(&alvo.url_do_controle) else {
            return;
        };
        let (indice, instalacao) = (alvo.indice, &alvo.instalacao);
        // Só publica o fato após o leitor REAL validar o Controle R/D.
        // O índice armazena a geração derivada do cookie, nunca o cookie.
        if let Ok(nome) = crate::controle_reconhecido::unidade_do_controle(html)
            && let Some(observada) = iesei::observacao::UnidadeExibida::nova(&nome)
        {
            let visao = if publica_visao_detalhada(html) {
                iesei::observacao::VisaoDoControle::Detalhada
            } else {
                iesei::observacao::VisaoDoControle::Resumida
            };
            indice.registrar_unidade_observada(instalacao, &alvo.geracao, &observada, visao);
            let controle = &alvo.url_do_controle;
            let menus = [
                (
                    AcaoDoSei::InfraTrocarUnidade,
                    crate::unidade_trocar::link_da_troca(instalacao, controle, html).ok(),
                ),
                (
                    AcaoDoSei::GerarEstatisticasDesempenho,
                    crate::unidade_desempenho::link_do_menu(instalacao, html).ok(),
                ),
                (
                    AcaoDoSei::GerarEstatisticasUnidade,
                    crate::unidade_acervo::link_para_indice(instalacao, html),
                ),
                (
                    AcaoDoSei::TextoPadraoInternoListar,
                    crate::unidade_textos_padrao::link(instalacao, html, &unidade).ok(),
                ),
                (
                    AcaoDoSei::GrupoContatoListar,
                    crate::unidade_grupos_contatos::link_para_indice(instalacao, controle, html),
                ),
                (
                    AcaoDoSei::GrupoEmailListar,
                    crate::unidade_lupa::destino(
                        html,
                        controle,
                        &instalacao.url_base(),
                        AcaoDoSei::GrupoEmailListar,
                    )
                    .ok(),
                ),
                (
                    AcaoDoSei::PainelControleVisualizar,
                    crate::unidade_painel::link(instalacao, controle, html).ok(),
                ),
                (
                    AcaoDoSei::GrupoUnidadeListar,
                    crate::unidade_lupa::destino(
                        html,
                        controle,
                        &instalacao.url_base(),
                        AcaoDoSei::GrupoUnidadeListar,
                    )
                    .ok(),
                ),
                (
                    AcaoDoSei::LixeiraListar,
                    crate::unidade_lixeira::link(instalacao, html, &unidade).ok(),
                ),
                (
                    AcaoDoSei::ProcedimentoSobrestadoListar,
                    crate::unidade_sobrestados::link_para_indice(instalacao, controle, html),
                ),
                (
                    AcaoDoSei::AcompanhamentoListar,
                    crate::cli_unidade_aux::link_para_acompanhamentos(instalacao, controle, html),
                ),
                (
                    AcaoDoSei::MarcadorListar,
                    crate::marcadores_unidade_cli::link_para_indice(html, controle, instalacao),
                ),
                (
                    AcaoDoSei::ControlePrazoListar,
                    crate::processo_prazo_cli::link_da_lista(html, &instalacao.url_base()).ok(),
                ),
                (
                    AcaoDoSei::ProcedimentoEscolherTipo,
                    crate::processo_criar_menu::link_de_iniciar(instalacao, controle, html).ok(),
                ),
            ];
            if let Ok(sistema) = id_decimal(controle, "infra_sistema") {
                let blocos = crate::bloco::TipoBloco::TODOS.map(|tipo| {
                    (
                        tipo.acao(),
                        crate::bloco::link_do_menu(instalacao, controle, html, tipo).ok(),
                    )
                });
                for (acao, url) in menus.into_iter().chain(blocos) {
                    if let Some(url) = url
                        && contexto_menu::serve_a_unidade(&url, sistema, &unidade, acao)
                    {
                        // Uma sigla fora dos limites da chave só impede o atalho.
                        let _ = indice.registrar_link(
                            instalacao,
                            alvo.chave(&unidade, acao, &nome),
                            &url,
                        );
                    }
                }
            }
        }
        for (linha, url) in linhas_conferidas(alvo, html) {
            let gravado = registrar(
                alvo,
                &unidade,
                AcaoDoSei::ProcedimentoTrabalhar,
                &linha.id,
                &url,
            );
            if gravado {
                indice.registrar_processo(instalacao, &linha.numero, &linha.id);
            }
        }
        if let Ok(url) = link_da_pesquisa(instalacao, &alvo.url_do_controle, html) {
            registrar(alvo, &unidade, AcaoDoSei::ProtocoloPesquisar, "", &url);
        }
        if let Some(url) = mime.and_then(|mime| action_da_pesquisa_rapida(alvo, html, mime)) {
            registrar(alvo, &unidade, PESQUISA_RAPIDA.acao, "", &url);
        }
    }
}

impl Alvo<'_> {
    fn chave<'a>(&'a self, unidade: &'a str, acao: AcaoDoSei, objeto: &'a str) -> ChaveDoLink<'a> {
        ChaveDoLink {
            geracao_sessao: &self.geracao,
            unidade,
            acao,
            alvo: objeto,
        }
    }
}

/// Guarda o link sem editar; a recusa da conferência fica nos avisos do
/// índice. `true` se a entrada passou.
fn registrar(alvo: &Alvo<'_>, unidade: &str, acao: AcaoDoSei, id_alvo: &str, url: &str) -> bool {
    alvo.indice
        .guardar_link(&alvo.instalacao, alvo.chave(unidade, acao, id_alvo), url)
}

/// As linhas da página pelo leitor da visão que ela publica (D se houver
/// `tblProcessosDetalhado`, senão R); página recusada: nenhuma.
fn linhas_da_pagina(html: &crate::tela_html::HtmlServido) -> Vec<LinhaDoControle> {
    if publica_visao_detalhada(html) {
        crate::caixa_detalhada::linhas_com_link(html).unwrap_or_default()
    } else {
        crate::caixa::linhas_com_link(html).unwrap_or_default()
    }
}

/// Cada linha de NUP e id únicos na página cujo `href` relativo é o
/// `procedimento_trabalhar` do Controle para o id da linha, com a URL
/// absoluta conferida. As outras são puladas.
fn linhas_conferidas(
    alvo: &Alvo<'_>,
    html: &crate::tela_html::HtmlServido,
) -> Vec<(LinhaDoControle, String)> {
    let linhas = linhas_da_pagina(html);
    let mut nups: HashMap<&str, usize> = HashMap::new();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for linha in &linhas {
        *nups.entry(&linha.numero).or_default() += 1;
        *ids.entry(&linha.id).or_default() += 1;
    }
    let unicas: Vec<bool> = linhas
        .iter()
        .map(|l| nups.get(l.numero.as_str()) == Some(&1) && ids.get(l.id.as_str()) == Some(&1))
        .collect();
    linhas
        .into_iter()
        .zip(unicas)
        .filter(|(_, unica)| *unica)
        .filter_map(|(linha, _)| {
            let url = trabalho_da_linha(alvo, &linha)?;
            Some((linha, url))
        })
        .collect()
}

fn trabalho_da_linha(alvo: &Alvo<'_>, linha: &LinhaDoControle) -> Option<String> {
    let href = decodificar_atributo(linha.href.as_deref()?);
    if !href.starts_with("controlador.php?") {
        return None;
    }
    let origem = OrigemDoTrabalho::Controle { id: &linha.id };
    conferir_trabalho(Some(&href), &alvo.url_do_controle, &alvo.instalacao, origem)
        .ok()
        .map(|conferido| conferido.trabalho.as_str().to_owned())
}

/// O `action` assinado de `frmProtocoloPesquisaRapida`, pela mesma
/// derivação do envio de `ies processo NUP`.
fn action_da_pesquisa_rapida(
    alvo: &Alvo<'_>,
    html: &crate::tela_html::HtmlServido,
    mime: &str,
) -> Option<String> {
    let codificacao = codificacao_da_tela(mime)?;
    // Cache local é melhor esforço: registro fora da forma é ignorado.
    let unidade = contexto_da_pagina(html).ok()?.unidade?;
    let tela = TelaServida {
        url: &alvo.url_do_controle,
        html,
        codificacao,
    };
    derivar_submissao(
        &PESQUISA_RAPIDA,
        &alvo.instalacao,
        &tela,
        Some(unidade.as_str()),
        &[(CAMPO_DA_PESQUISA_RAPIDA, "")],
    )
    .ok()
    .map(|submissao| submissao.url().to_owned())
}

/// O envio HTTPS real que colhe cada tela do Controle que os fluxos de
/// visão e página recebem (`EnvioDoControle::colher_controle`).
pub(crate) struct EnvioColhendo<'c, 'i> {
    pub(crate) colheita: &'c Colheita<'i>,
}

impl EnvioDoControle for EnvioColhendo<'_, '_> {
    type Corpo = <EnvioHttps as EnvioDoControle>::Corpo;
    fn post(
        &mut self,
        submissao: crate::formulario_web::SubmissaoDerivada,
        cookie: &str,
    ) -> Result<
        crate::formulario_web::RespostaDoPost<Self::Corpo>,
        crate::transporte::FalhaTransporte,
    > {
        EnvioHttps.post(submissao, cookie)
    }
    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<crate::transporte::RespostaWeb<Self::Corpo>, crate::transporte::FalhaTransporte>
    {
        EnvioHttps.get(url, cookie)
    }
    fn colher_controle(&mut self, html: &crate::tela_html::HtmlServido, mime: Option<&str>) {
        self.colheita.colher(html, mime);
    }
}
