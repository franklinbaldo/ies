//! Lista de Favoritos (`protocolo_modelo_listar`) publicada pelo SEI para a unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::paginacao_controle::controles_de_paginacao;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use crate::url_observada::UrlHttps;
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Favorito {
    pub(crate) id: String,
    pub(crate) protocolo: String,
    pub(crate) tipo: String,
    pub(crate) usuario: String,
    pub(crate) data: String,
    pub(crate) descricao: String,
    pub(crate) grupo: String,
    #[serde(skip)]
    pub(crate) alterar: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Lista {
    pub(crate) unidade: String,
    pub(crate) requisicoes: usize,
    pub(crate) total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pagina_atual: Option<usize>,
    pub(crate) itens: Vec<Favorito>,
}

pub(crate) const LISTAR: AcaoDoSei = AcaoDoSei::ProtocoloModeloListar;
pub(crate) const FORMULARIO: &str = "frmProtocoloModeloLista";
pub(crate) const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: LISTAR,
    formulario: FORMULARIO,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn link_da_lista(html: &HtmlServido, origem: &str) -> anyhow::Result<String> {
    let dom = arvore(html);
    let instalacao = Instalacao::interpretar(origem).context("Origem inválida para favoritos")?;
    let mut encontrados = Vec::new();
    for ancora in dom.elementos("a") {
        let Some(href) = ancora.atributo("href") else {
            continue;
        };
        if !menciona_acao(href, LISTAR) {
            continue;
        }
        ensure!(
            !href.starts_with('/') && !href.contains("://") && !href.contains(".."),
            "Link de favoritos fora da forma esperada"
        );
        let url = format!("{origem}/{href}");
        let alvo = UrlHttps::interpretar(&url).context("URL do link de favoritos inválida")?;
        ensure!(
            instalacao.autoriza_controlador(alvo.host, alvo.caminho),
            "Host não autorizado para favoritos"
        );
        let consulta =
            ConsultaDoControlador::ler(alvo.consulta.context("Link de favoritos sem consulta")?)?;
        ensure!(
            consulta.acao() == Ok(LISTAR.como_na_url()),
            "Ação do link de favoritos inesperada"
        );
        let hash = consulta.unico("infra_hash")?;
        ensure!(
            hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
            "infra_hash inválido no link de favoritos"
        );
        encontrados.push(url);
    }
    match encontrados.as_slice() {
        [] => anyhow::bail!("Link protocolo_modelo_listar não publicado no Controle"),
        [unico] => Ok(unico.clone()),
        [_, ..] => anyhow::bail!("Link protocolo_modelo_listar repetido no Controle"),
    }
}

fn campo_oculto<'a>(form: Elemento<'a>, nome: &str) -> anyhow::Result<&'a str> {
    let mut campos = form.descendentes().filter(|e| {
        e.nome() == "input"
            && e.atributo("type") == Some("hidden")
            && e.atributo("name") == Some(nome)
    });
    let campo = campos
        .next()
        .with_context(|| format!("Campo oculto ausente na lista de favoritos: {nome}"))?;
    ensure!(
        campos.next().is_none(),
        "Campo oculto repetido na lista de favoritos: {nome}"
    );
    campo
        .atributo("value")
        .with_context(|| format!("Campo oculto sem value na lista de favoritos: {nome}"))
}

fn tabela_vazia_valida(form: Elemento<'_>, html: &HtmlServido) -> anyhow::Result<bool> {
    let mut areas = form.com_id("divInfraAreaTabela");
    let Some(area) = areas.next().filter(|n| n.nome() == "div") else {
        return Ok(false);
    };
    if areas.next().is_some() || form.elementos("table").next().is_some() {
        return Ok(false);
    }
    let mut filhos = area.filhos();
    let area_vazia = match (filhos.next(), filhos.next()) {
        (None, None) => texto(area).is_empty(),
        (Some(rotulo), None) => {
            rotulo.nome() == "label"
                && (!rotulo.presente("class")
                    || rotulo.tem_classe("infraLabelTabelaNenhumRegistro"))
                && texto(rotulo) == "Nenhum registro encontrado."
                && texto(area) == "Nenhum registro encontrado."
        }
        _ => false,
    };
    if !area_vazia || controles_de_paginacao(html) {
        return Ok(false);
    }
    Ok(campo_oculto(form, "hdnInfraNroItens")? == "0")
}

pub(crate) fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Favorito>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO)?;
    let mut tabelas = form.elementos("table");
    let Some(tabela) = tabelas.next() else {
        ensure!(
            tabela_vazia_valida(form, html)?,
            "Lista de favoritos sem indicação válida de zero"
        );
        return Ok((
            Legenda {
                total: 0,
                faixa: None,
            },
            Vec::new(),
        ));
    };
    ensure!(tabelas.next().is_none(), "Tabela de favoritos ambígua");
    let summary = tabela
        .atributo("summary")
        .context("Tabela de favoritos sem summary")?;
    ensure!(
        summary == "Tabela de Favoritos.",
        "Summary inesperado na tabela de favoritos: {summary}"
    );
    let mut captions = tabela.elementos("caption");
    let legenda = ler_legenda(&texto(
        captions.next().context("Legenda de favoritos ausente")?,
    ))?;
    ensure!(captions.next().is_none(), "Legenda de favoritos ambígua");
    let mut colunas = tabela
        .elementos("tr")
        .map(|linha| {
            linha
                .filhos()
                .filter(|n| n.nome() == "th")
                .map(texto)
                .collect::<Vec<_>>()
        })
        .filter(|nomes| !nomes.is_empty());
    let nomes = colunas.next().context("Cabeçalho de favoritos ausente")?;
    ensure!(colunas.next().is_none(), "Cabeçalho de favoritos ambíguo");
    let posicao = |esperado: &str| {
        let mut achados = nomes
            .iter()
            .enumerate()
            .filter(|(_, nome)| nome.as_str() == esperado);
        let (posicao, _) = achados
            .next()
            .with_context(|| format!("Coluna ausente na tabela de favoritos: {esperado}"))?;
        ensure!(
            achados.next().is_none(),
            "Coluna repetida na tabela de favoritos: {esperado}"
        );
        Ok(posicao)
    };
    let col_protocolo = posicao("Protocolo")?;
    let col_tipo = posicao("Tipo")?;
    let col_usuario = posicao("Usuário")?;
    let col_data = posicao("Data")?;
    let col_descricao = posicao("Descrição")?;
    let col_grupo = posicao("Grupo")?;
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|n| n.nome() == "td").collect();
        if celulas.is_empty() {
            continue;
        }
        ensure!(celulas.len() == nomes.len(), "Linha de favorito incompleta");
        let mut checks = linha
            .elementos("input")
            .filter(|no| no.atributo("type") == Some("checkbox"));
        let id = checks
            .next()
            .and_then(|c| c.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade do favorito ausente ou inválida")?;
        ensure!(checks.next().is_none(), "Checkbox de favorito repetido");
        ensure!(
            ids.insert(id.to_owned()),
            "Identidade de favorito duplicada"
        );
        let celula = |pos: usize| {
            celulas
                .get(pos)
                .map(|no| texto(*no))
                .context("Célula de favorito ausente")
        };
        let protocolo = celula(col_protocolo)?;
        ensure!(!protocolo.is_empty(), "Protocolo ausente no favorito");
        let mut alteracoes = linha
            .elementos("a")
            .filter_map(|a| a.atributo("href"))
            .filter(|href| menciona_acao(href, AcaoDoSei::ProtocoloModeloAlterar));
        let alterar = alteracoes.next().map(str::to_owned);
        ensure!(
            alteracoes.next().is_none(),
            "Link de alteração de favorito repetido"
        );
        itens.push(Favorito {
            id: id.to_owned(),
            protocolo,
            tipo: celula(col_tipo)?,
            usuario: celula(col_usuario)?,
            data: celula(col_data)?,
            descricao: celula(col_descricao)?,
            grupo: celula(col_grupo)?,
            alterar,
        });
    }
    let quantidade = match &legenda.faixa {
        Some(f) if f.inicio > 0 && f.fim >= f.inicio && f.fim <= legenda.total => {
            f.fim - f.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de favoritos inválida"),
        None => legenda.total,
    };
    ensure!(
        itens.len() == quantidade,
        "Contagem de favoritos divergente"
    );
    Ok((legenda, itens))
}

pub(crate) fn ler_guardada(
    instalacao: &Instalacao,
    html: &HtmlServido,
    url: &str,
    esperada: &str,
) -> Option<(Legenda, Vec<Favorito>)> {
    let dom = arvore(html);
    if crate::controle_contexto::unidade_html(&dom).ok()?? != esperada {
        return None;
    }
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO).ok()?;
    let action = form.atributo("action")?;
    let unidade = id_decimal(url, "infra_unidade_atual").ok()?;
    let sistema = id_decimal(url, "infra_sistema").ok()?;
    let endereco =
        conferir_endereco_relativo_por(instalacao, action, LISTAR, "infra_unidade_atual", unidade)
            .ok()?;
    if id_decimal(&endereco, "infra_sistema") != Ok(sistema) {
        return None;
    }
    ler_pagina(html).ok()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ler_via_com_alcance<R: Read, P: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    alcance: AlcanceDaLista,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
    mut post: impl FnMut(
        crate::formulario_web::SubmissaoDerivada,
        &str,
    ) -> Result<crate::formulario_web::RespostaDoPost<P>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut get = |url: &str, cookie: &str| {
        requisicoes.registrar();
        get(url, cookie)
    };
    let guardada = colheita.tentar_lista(
        LISTAR,
        unidade_pedida,
        |url| {
            let (html, mime) = decodificar_tela_get(&instalacao, url, get(url, cookie.valor()?)?)?;
            Ok((url.to_owned(), mime, html))
        },
        |(url, mime, html), unidade| {
            ler_guardada(&instalacao, &html, &url, unidade)
                .map(|(legenda, itens)| (TelaPaginavel { url, mime, html }, legenda, itens))
        },
    )?;
    let (unidade, tela, legenda, itens) = if let Some((unidade, guardada)) = guardada {
        (unidade, guardada.0, guardada.1, guardada.2)
    } else {
        let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_pedida.is_none_or(|u| u == unidade),
            "Unidade inesperada"
        );
        colheita.colher(&controle.html, Some(&controle.mime));
        let url = link_da_lista(&controle.html, origem)?;
        let (html, mime) = decodificar_tela_get(&instalacao, &url, get(&url, cookie.valor()?)?)?;
        ensure!(
            crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), &unidade)?,
            "Unidade inesperada na lista de favoritos"
        );
        let (legenda, itens) = ler_pagina(&html)?;
        (unidade, TelaPaginavel { url, mime, html }, legenda, itens)
    };
    let resultado = coletar_alcance(
        &PAGINAR,
        &instalacao,
        cookie,
        &unidade,
        alcance,
        tela,
        legenda,
        itens,
        ler_pagina,
        |submissao, c| {
            requisicoes.registrar();
            post(submissao, c)
        },
        Some(|f: &Favorito| f.id.as_str()),
    )?;
    Ok(Lista {
        unidade,
        requisicoes: requisicoes.total(),
        total_declarado: resultado.total_declarado,
        faixa_observada: resultado.faixa_observada,
        pagina_atual: resultado.pagina_atual,
        itens: resultado.itens,
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let alcance = AlcanceDaLista::de_opcoes(pagina, todas);
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_via_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        alcance,
        &colheita,
        transporte::get_https,
        enviar_post,
    )?;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        if let Some(pagina_atual) = lista.pagina_atual {
            println!(
                "Favoritos em {} (página {pagina_atual}): {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        } else {
            println!(
                "Favoritos em {}: {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        }
        for item in lista.itens {
            println!(
                "{} | {} | {} | {} | {} | {} | {}",
                item.id,
                item.protocolo,
                item.tipo,
                item.usuario,
                item.data,
                item.descricao,
                item.grupo
            );
        }
    }
    Ok(())
}
