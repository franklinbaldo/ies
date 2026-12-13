//! Consulta a lista pelo link publicado no Controle.
use super::{ACAO, ErroLista, Lista, ler, ler_pagina, paginar, unico};
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ErroSubmissaoFormulario, RespostaDoEnvio, TelaServida, enviar_submissao_via,
};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::sessao_login::{ControleDoRelogin, Relogado};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{
    FalhaTransporte,
    contagem::ContagemDeRequisicoes,
    envio_post::{TelaDoControle as TelaAtual, ler_tela_contada},
    sessao::ReferenciasDaSessao,
};
use crate::url_observada::UrlHttps;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{configuracao, controle_reconhecido, relogin_cli};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroLeitura {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] crate::erro_web::ErroCaixa),
    Lista(#[from] ErroLista),
    Submissao(#[from] ErroSubmissaoFormulario),
    CodificacaoNaoReconhecida,
    PaginacaoRedirecionada,
    UnidadeDiferenteDaSolicitada,
    LinkAusenteOuAmbiguo,
    LinkNaoReconhecido,
}

impl ErroLeitura {
    fn sessao_encerrada(&self) -> bool {
        matches!(self, Self::Transporte(erro) if erro.sessao_encerrada())
    }
}

fn link_do_menu(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
) -> Result<String, ErroLeitura> {
    let dom = arvore(controle);
    let link = unico(dom.elementos("a").filter(|a| {
        a.atributo("href")
            .is_some_and(|href| menciona_acao(href, ACAO))
    }))
    .ok_or(ErroLeitura::LinkAusenteOuAmbiguo)?;
    let consultar = || -> Option<String> {
        let alvo = link.atributo("href")?;
        let servido = UrlHttps::interpretar(url_controle)?;
        if !instalacao.autoriza_controlador(servido.host, servido.caminho) {
            return None;
        }
        let query = alvo.strip_prefix("controlador.php?")?;
        let consulta = ConsultaDoControlador::ler(query).ok()?;
        let hash = consulta.unico("infra_hash").ok()?;
        if !consulta.sem_chaves_repetidas()
            || consulta.acao().ok()? != ACAO.como_na_url()
            || consulta.valores("acao_ajax").next().is_some()
            || hash.len() != 64
            || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        let contexto = ConsultaDoControlador::da_url(servido.consulta).ok()?;
        for chave in ["infra_sistema", "infra_unidade_atual"] {
            let valor = consulta.unico(chave).ok()?;
            if valor.is_empty()
                || !valor.bytes().all(|b| b.is_ascii_digit())
                || contexto.unico(chave).ok()? != valor
            {
                return None;
            }
        }
        let url = format!("https://{}/{}?{query}", servido.host, servido.caminho);
        UrlHttps::interpretar(&url)?;
        Some(url)
    };
    consultar().ok_or(ErroLeitura::LinkNaoReconhecido)
}

pub(crate) fn link_para_indice(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
) -> Option<String> {
    link_do_menu(instalacao, url_controle, controle).ok()
}

#[cfg(test)]
pub(super) fn ler_com(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    esperada: Option<&str>,
    consultar: impl FnOnce(&str) -> Result<HtmlServido, FalhaTransporte>,
) -> Result<(String, Lista), ErroLeitura> {
    let unidade = controle_reconhecido::unidade_do_controle(controle)?;
    if esperada.is_some_and(|esperada| esperada != unidade) {
        return Err(ErroLeitura::UnidadeDiferenteDaSolicitada);
    }
    let url = link_do_menu(instalacao, url_controle, controle)?;
    let html = consultar(&url)?;
    let leitura = ler(&html, &unidade)?;
    Ok((unidade, leitura))
}

fn ler_com_tela(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    esperada: Option<&str>,
    consultar: impl FnOnce(&str) -> Result<TelaAtual, FalhaTransporte>,
) -> Result<(String, TelaAtual, Lista), ErroLeitura> {
    let unidade = controle_reconhecido::unidade_do_controle(controle)?;
    if esperada.is_some_and(|esperada| esperada != unidade) {
        return Err(ErroLeitura::UnidadeDiferenteDaSolicitada);
    }
    let url = link_do_menu(instalacao, url_controle, controle)?;
    let tela = consultar(&url)?;
    let leitura = ler(&tela.html, &unidade)?;
    Ok((unidade, tela, leitura))
}

struct LeituraWeb {
    unidade: String,
    lista: Lista,
    requisicoes: u8,
}

fn ler_web(
    arquivos: &configuracao::ArquivosDeAcesso,
    indice: &IndiceLocal,
    unidade: Option<&str>,
    pagina: u32,
    controle_login: Option<&ControleDoRelogin>,
) -> Result<LeituraWeb, ErroLeitura> {
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let colheita = Colheita::das_referencias(indice, &sessao);
    let mut contagem = ContagemDeRequisicoes::default();
    let guardada = colheita.tentar_lista(
        ACAO,
        unidade,
        |url| ler_tela_contada(&sessao, url, &mut contagem),
        |tela, nome| ler(&tela.html, nome).ok().map(|lista| (tela, lista)),
    )?;
    let (unidade, tela_inicial, lista_inicial) = match guardada {
        Some((unidade, (tela, lista))) => (unidade, tela, lista),
        None => {
            // Depois de uma oferta recusada, consulte o Controle fresco para
            // não repetir o link que a tela do login acabou de publicar.
            let controle_login = controle_login.filter(|_| contagem.total_u8() == 0);
            let controle = relogin_cli::tela_do_controle_via(&sessao, controle_login, || {
                ler_tela_contada(&sessao, sessao.url_do_controle(), &mut contagem)
            })?;
            let lida = ler_com_tela(
                &controle.instalacao,
                &controle.url,
                &controle.html,
                unidade,
                |url| ler_tela_contada(&sessao, url, &mut contagem),
            )?;
            colheita.colher(&controle.html, Some(&controle.mime));
            lida
        }
    };
    let lista = if pagina == 1 {
        lista_inicial
    } else {
        let pagina_destino = pagina as usize;
        let codificacao = codificacao_da_tela(&tela_inicial.mime)
            .ok_or(ErroLeitura::CodificacaoNaoReconhecida)?;
        let submissao = paginar(
            &instalacao,
            &TelaServida {
                url: &tela_inicial.url,
                html: &tela_inicial.html,
                codificacao,
            },
            &unidade,
            pagina_destino,
        )?;
        let resposta = enviar_submissao_via(submissao, sessao.cookie(), |post, cookie| {
            contagem.registrar();
            EnvioHttps.post(post, cookie)
        })?;
        let RespostaDoEnvio::Html(html_pagina) = resposta else {
            return Err(ErroLeitura::PaginacaoRedirecionada);
        };
        ler_pagina(&html_pagina, &unidade, pagina_destino)?
    };
    Ok(LeituraWeb {
        unidade,
        lista,
        requisicoes: contagem.total_u8(),
    })
}

pub(crate) fn listar(
    unidade: Option<&str>,
    json_mode: bool,
    pagina: Option<u32>,
) -> anyhow::Result<()> {
    let pagina = pagina.unwrap_or(1);
    let arquivos = configuracao::arquivos_de_acesso()?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let (leitura, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        unidade,
        ErroLeitura::sessao_encerrada,
        || ler_web(&arquivos, &indice, unidade, pagina, None),
        |relogado| match relogado {
            Relogado::LoginRealizado { controle, .. } => Some(ler_web(
                &arquivos,
                &indice,
                unidade,
                pagina,
                Some(&controle),
            )),
            Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    let LeituraWeb {
        unidade: atual,
        lista,
        requisicoes,
    } = leitura;
    let requisicoes = relogin_cli::somar(requisicoes, nota.as_ref());
    if json_mode {
        #[derive(serde::Serialize)]
        struct Saida<'a> {
            unidade: &'a str,
            origem: &'static str,
            requisicoes: u8,
            #[serde(flatten)]
            lista: &'a Lista,
        }
        let mut valor = serde_json::to_value(Saida {
            unidade: &atual,
            origem: "web",
            requisicoes,
            lista: &lista,
        })?;
        relogin_cli::anotar(&mut valor, nota.as_ref());
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        relogin_cli::avisar(false, nota.as_ref());
        indice_local::avisar_no_texto(&indice);
        if pagina > 1 {
            println!(
                "Processos sobrestados em {atual} (página {pagina}: {} de {})",
                lista.total_observado, lista.total_declarado
            );
        } else {
            println!(
                "Processos sobrestados em {atual} ({})",
                lista.total_observado
            );
        }
        for linha in lista.sobrestados {
            println!(
                "{} | {} | {} | {}",
                linha.processo.numero.as_str(),
                linha.usuario,
                linha.data_sobrestamento,
                linha.motivo
            );
            if let Some(vinculo) = linha.vinculacao {
                println!("  Vinculação com {}", vinculo.numero.as_str());
            }
        }
    }
    Ok(())
}
