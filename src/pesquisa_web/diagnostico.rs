//! Ensaio privado da oferta de paginação. Captura o primeiro POST em RAM,
//! faz a página 2, pesquisa outro critério e repete o POST com a oferta velha.
//! O binário deste módulo é só para diagnóstico e não deve ser integrado.
use super::alvo::{AlvoDaPesquisa, EmProcessos};
use super::documentos::{EmDocumentos, RespostaDeDocumentos};
use super::filtros::FiltrosDaPesquisa;
use super::fluxo::{BuscaRealizada, PedidoDeBusca, SessaoDaBusca, buscar_colhendo_filtrado};
use super::formulario_pesquisa::derivar_pagina_em_filtrada;
use super::paginacao::{conferir_contagem, conferir_protocolo_servido, planejar_pagina_por};
use super::resposta::{FaixaDaPesquisa, RespostaDaPesquisa};
use crate::colheita_do_controle::Colheita;
use crate::configuracao;
use crate::controle_reconhecido::unidade_do_controle;
use crate::formulario_web::{
    RespostaDoEnvio, RespostaDoPost, SubmissaoDerivada, TelaServida, enviar_submissao_via,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::transporte::{FalhaTransporte, RespostaWeb, ler_limitado};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use std::io::{Cursor, Read};

struct Captura {
    url: String,
    mime: String,
    corpo: Vec<u8>,
}

/// Leitor real com cópia em RAM do primeiro e do último POST, sem persistir
/// nem imprimir URL, corpo, critérios ou linhas.
struct EnvioDeDiagnostico {
    real: EnvioHttps,
    primeiro_post: Option<Captura>,
    ultimo_post: Option<Captura>,
    gets: u8,
    posts: u8,
}

impl EnvioDeDiagnostico {
    fn novo() -> Self {
        Self {
            real: EnvioHttps,
            primeiro_post: None,
            ultimo_post: None,
            gets: 0,
            posts: 0,
        }
    }

    fn capturar<R: Read>(
        resposta: RespostaWeb<R>,
    ) -> Result<(RespostaWeb<Cursor<Vec<u8>>>, Vec<u8>), FalhaTransporte> {
        let corpo = if (300..400).contains(&resposta.status_code) {
            Vec::new()
        } else {
            ler_limitado(resposta.corpo, crate::MAX_HTML_BYTES)?
        };
        let copia = corpo.clone();
        Ok((
            RespostaWeb {
                status_code: resposta.status_code,
                mime: resposta.mime,
                content_length: resposta.content_length,
                localizacao: resposta.localizacao,
                corpo: Cursor::new(corpo),
            },
            copia,
        ))
    }
}

impl EnvioDoControle for EnvioDeDiagnostico {
    type Corpo = Cursor<Vec<u8>>;

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        self.posts = self.posts.saturating_add(1);
        let url = submissao.url().to_owned();
        let resposta = self.real.post(submissao, cookie)?;
        let localizacao = resposta.localizacao;
        let (resposta, corpo) = Self::capturar(resposta.resposta)?;
        if resposta.status_code == 200 {
            let captura = Captura {
                url,
                mime: resposta.mime.clone(),
                corpo,
            };
            if self.primeiro_post.is_none() {
                self.primeiro_post = Some(Captura {
                    url: captura.url.clone(),
                    mime: captura.mime.clone(),
                    corpo: captura.corpo.clone(),
                });
            }
            self.ultimo_post = Some(captura);
        }
        Ok(RespostaDoPost {
            resposta,
            localizacao,
        })
    }

    fn get(
        &mut self,
        url: &str,
        cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        self.gets = self.gets.saturating_add(1);
        let resposta = self.real.get(url, cookie)?;
        Self::capturar(resposta).map(|(resposta, _)| resposta)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct PaginaComparavel {
    faixa: FaixaDaPesquisa,
    total: u64,
    linhas: Vec<Vec<String>>,
}

trait LinhasDaPesquisa: AlvoDaPesquisa {
    fn pagina(resposta: &Self::Resposta) -> Option<PaginaComparavel>;
}

impl LinhasDaPesquisa for EmProcessos {
    fn pagina(resposta: &Self::Resposta) -> Option<PaginaComparavel> {
        let RespostaDaPesquisa::Lista(lista) = resposta else {
            return None;
        };
        Some(PaginaComparavel {
            faixa: lista.faixa,
            total: lista.total_declarado,
            linhas: lista
                .processos
                .iter()
                .map(|linha| vec![linha.numero.as_str().to_owned()])
                .collect(),
        })
    }
}

impl LinhasDaPesquisa for EmDocumentos {
    fn pagina(resposta: &Self::Resposta) -> Option<PaginaComparavel> {
        let RespostaDeDocumentos::Lista(lista) = resposta else {
            return None;
        };
        Some(PaginaComparavel {
            faixa: lista.faixa,
            total: lista.total_declarado,
            linhas: lista
                .documentos
                .iter()
                .map(|linha| {
                    let data = match &linha.data {
                        super::documentos::DataObservada::Inclusao(data) => {
                            format!("I:{data}")
                        }
                        super::documentos::DataObservada::Data(data) => {
                            format!("D:{data}")
                        }
                    };
                    vec![
                        linha.numero_sei.clone(),
                        linha.rotulo.clone(),
                        linha.processo.as_str().to_owned(),
                        linha.unidade.clone(),
                        data,
                        linha.anexo.to_string(),
                    ]
                })
                .collect(),
        })
    }
}

fn eco_do_texto(html: &crate::tela_html::HtmlServido, texto: &str) -> bool {
    let dom = crate::tela_html::arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmPesquisaProtocolo") else {
        return false;
    };
    let encontrados: Vec<_> = form
        .descendentes()
        .filter(|no| no.atributo("name") == Some("q"))
        .collect();
    match encontrados.as_slice() {
        [campo] if campo.nome().eq_ignore_ascii_case("textarea") => campo.texto().trim() == texto,
        [campo] => campo.atributo("value") == Some(texto),
        _ => false,
    }
}

fn pagina_direta<A: LinhasDaPesquisa>(
    busca_p1: &BuscaRealizada<A::Resposta>,
    captura_p1: &Captura,
    sessao: &SessaoDaBusca<'_>,
    instalacao: &Instalacao,
    texto: &str,
    envio: &mut EnvioDeDiagnostico,
) -> Result<A::Resposta, &'static str> {
    let html_p1 = crate::tela_html::HtmlServido::do_corpo(&captura_p1.corpo, &captura_p1.mime)
        .map_err(|_| "html_p1_invalido")?;
    if !eco_do_texto(&html_p1, texto) {
        return Err("criterio_p1_nao_ecoado");
    }
    let interpretado = A::interpretar(RespostaDoEnvio::Html(html_p1), instalacao)
        .map_err(|_| "resposta_p1_nao_reconhecida")?;
    let html = interpretado.html.ok_or("html_p1_ausente")?;
    let Some(pagina) = planejar_pagina_por(A::contagem(&interpretado.resposta), Some(&html), 2)
        .map_err(|_| "p1_sem_pagina2")?
    else {
        return Err("p1_sem_pagina2");
    };
    conferir_protocolo_servido(&html, "").map_err(|_| "protocolo_p1_divergente")?;
    let codificacao = codificacao_da_tela(&captura_p1.mime).ok_or("charset_p1_nao_suportado")?;
    let tela = TelaServida {
        url: &captura_p1.url,
        html: &html,
        codificacao,
    };
    let filtros = FiltrosDaPesquisa {
        texto: Some(texto),
        ..Default::default()
    };
    let submissao = derivar_pagina_em_filtrada(
        A::EM,
        instalacao,
        &tela,
        (&busca_p1.unidade, ""),
        pagina.inicio,
        filtros,
    )
    .map_err(|_| "post_de_pagina_nao_derivado")?;
    let enviada = enviar_submissao_via(submissao, sessao.cookie, |submissao, cookie| {
        envio.post(submissao, cookie)
    })
    .map_err(|_| "post_de_pagina_recusado")?;
    let RespostaDoEnvio::Html(html_p2) = enviada else {
        return Err("post_de_pagina_redirecionou");
    };
    if !unidade_do_controle(&html_p2).is_ok_and(|unidade| unidade == busca_p1.unidade) {
        return Err("unidade_p2_divergente");
    }
    if !eco_do_texto(&html_p2, texto) {
        return Err("criterio_p2_nao_ecoado");
    }
    super::selecoes::conferir_eco(&html_p2, filtros).map_err(|_| "eco_p2_divergente")?;
    let resposta = A::ler_pagina(&html_p2, (pagina.esperada, pagina.numero))
        .map_err(|_| "resposta_p2_nao_reconhecida")?;
    conferir_contagem(&pagina, A::contagem(&resposta))
        .map_err(|_| "faixa_ou_total_p2_divergente")?;
    Ok(resposta)
}

fn referencias_iguais(
    arquivos: &configuracao::ArquivosDeAcesso,
    cookie_inicial: &str,
    origem_inicial: &str,
    controle_inicial: &str,
) -> bool {
    let Ok(finais) =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
    else {
        return false;
    };
    finais.origem() == origem_inicial
        && finais.url_do_controle() == controle_inicial
        && finais
            .cookie()
            .valor()
            .is_ok_and(|cookie| crate::sessao_login::geracao_da_sessao(cookie) == cookie_inicial)
}

fn executar_alvo<A: LinhasDaPesquisa>(
    texto_a: &str,
    texto_b: &str,
    arquivos: &configuracao::ArquivosDeAcesso,
    referencias: &ReferenciasDaSessao,
    instalacao: &Instalacao,
) -> Result<(), &'static str> {
    if texto_a.trim().is_empty() || texto_b.trim().is_empty() || texto_a == texto_b {
        return Err("criterios_diagnosticos_invalidos");
    }
    let cookie_geracao = referencias
        .cookie()
        .valor()
        .map(crate::sessao_login::geracao_da_sessao)
        .map_err(|_| "cookie_indisponivel")?;
    let sessao = SessaoDaBusca {
        url_do_controle: referencias.url_do_controle(),
        origem: referencias.origem(),
        cookie: referencias.cookie(),
    };
    let colheita = Colheita::nenhuma();
    let filtros_a = FiltrosDaPesquisa {
        texto: Some(texto_a),
        ..Default::default()
    };
    let pedido_a = PedidoDeBusca {
        termo: "",
        pagina: Some(1),
        unidade: None,
    };
    let mut envio = EnvioDeDiagnostico::novo();
    let get_inicio = envio.gets;
    let post_inicio = envio.posts;
    let busca_a =
        buscar_colhendo_filtrado::<A, _>(&sessao, &pedido_a, filtros_a, &colheita, &mut envio)
            .map_err(|_| "busca_p1_recusada")?;
    let gets_a = envio.gets.saturating_sub(get_inicio);
    let posts_a = envio.posts.saturating_sub(post_inicio);
    if busca_a.proxima_pagina != Some(2) {
        return Err("p1_nao_ofereceu_pagina2");
    }
    let captura_p1 = envio
        .primeiro_post
        .as_ref()
        .ok_or("post_p1_nao_capturado")?;
    let captura_p1 = Captura {
        url: captura_p1.url.clone(),
        mime: captura_p1.mime.clone(),
        corpo: captura_p1.corpo.clone(),
    };
    let resposta_p1 = crate::tela_html::HtmlServido::do_corpo(&captura_p1.corpo, &captura_p1.mime)
        .map_err(|_| "html_p1_invalido")?;
    if !eco_do_texto(&resposta_p1, texto_a) {
        return Err("criterio_p1_nao_ecoado");
    }
    let antes = pagina_direta::<A>(
        &busca_a,
        &captura_p1,
        &sessao,
        instalacao,
        texto_a,
        &mut envio,
    )
    .map_err(|motivo| motivo)?;
    let estatisticas_antes = A::pagina(&antes).ok_or("pagina2_antes_sem_lista")?;

    let pedido_b = PedidoDeBusca {
        termo: "",
        pagina: Some(1),
        unidade: Some(&busca_a.unidade),
    };
    let filtros_b = FiltrosDaPesquisa {
        texto: Some(texto_b),
        ..Default::default()
    };
    let get_inicio_b = envio.gets;
    let post_inicio_b = envio.posts;
    let busca_b =
        buscar_colhendo_filtrado::<A, _>(&sessao, &pedido_b, filtros_b, &colheita, &mut envio)
            .map_err(|_| "busca_intercalada_recusada")?;
    let gets_b = envio.gets.saturating_sub(get_inicio_b);
    let posts_b = envio.posts.saturating_sub(post_inicio_b);
    if busca_b.unidade != busca_a.unidade || posts_b == 0 {
        return Err("busca_intercalada_nao_confirmada");
    }

    let depois = pagina_direta::<A>(
        &busca_a,
        &captura_p1,
        &sessao,
        instalacao,
        texto_a,
        &mut envio,
    )
    .map_err(|motivo| motivo)?;
    let estatisticas_depois = A::pagina(&depois).ok_or("pagina2_depois_sem_lista")?;
    let mesma_geracao = referencias_iguais(
        arquivos,
        &cookie_geracao,
        referencias.origem(),
        referencias.url_do_controle(),
    );
    if !mesma_geracao {
        return Err("geracao_da_sessao_mudou");
    }
    let total_e_faixa_iguais = estatisticas_antes.faixa == estatisticas_depois.faixa
        && estatisticas_antes.total == estatisticas_depois.total;
    let mesmas_linhas = estatisticas_antes.linhas == estatisticas_depois.linhas;
    let criterios_iguais = eco_do_texto(
        &crate::tela_html::HtmlServido::do_corpo(
            &envio
                .ultimo_post
                .as_ref()
                .ok_or("resposta_final_ausente")?
                .corpo,
            &envio
                .ultimo_post
                .as_ref()
                .ok_or("resposta_final_ausente")?
                .mime,
        )
        .map_err(|_| "html_final_invalido")?,
        texto_a,
    );
    let passou = total_e_faixa_iguais && mesmas_linhas && criterios_iguais;
    println!(
        "alvo={} GET_A={} POST_A={} GET_B={} POST_B={} POST_pagina2_antes=1 POST_pagina2_depois=1 total={} faixa={}-{} linhas={} criterios_iguais={} faixa_total_iguais={} resultado_igual={} geracao_igual={}",
        match A::EM {
            super::regras_formulario::PesquisarEm::Processos => "processos",
            super::regras_formulario::PesquisarEm::Documentos => "documentos",
        },
        gets_a,
        posts_a,
        gets_b,
        posts_b,
        estatisticas_depois.total,
        estatisticas_depois.faixa.inicio,
        estatisticas_depois.faixa.fim,
        estatisticas_depois.linhas.len(),
        criterios_iguais,
        total_e_faixa_iguais,
        mesmas_linhas,
        mesma_geracao,
    );
    if passou {
        Ok(())
    } else {
        Err("resultado_p2_nao_equivalente")
    }
}

pub(crate) fn executar() -> Result<(), &'static str> {
    let alvo = std::env::var("IES_DIAG_ALVO").map_err(|_| "alvo_ausente")?;
    let texto_a = std::env::var("IES_DIAG_TEXTO_A").map_err(|_| "criterio_a_ausente")?;
    let texto_b = std::env::var("IES_DIAG_TEXTO_B").map_err(|_| "criterio_b_ausente")?;
    let arquivos = configuracao::arquivos_de_acesso().map_err(|_| "configuracao_ausente")?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
            .map_err(|_| "sessao_indisponivel")?;
    crate::origem_de_treinamento::exigir_origem(referencias.origem())
        .map_err(|_| "origem_nao_e_treinamento")?;
    let instalacao =
        Instalacao::interpretar(referencias.origem()).ok_or("instalacao_nao_reconhecida")?;
    match alvo.as_str() {
        "processos" => {
            executar_alvo::<EmProcessos>(&texto_a, &texto_b, &arquivos, &referencias, &instalacao)
        }
        "documentos" => {
            executar_alvo::<EmDocumentos>(&texto_a, &texto_b, &arquivos, &referencias, &instalacao)
        }
        _ => Err("alvo_invalido"),
    }
}
